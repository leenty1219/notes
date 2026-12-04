//! # a17 · 旗舰程序：模拟并发抓取器（信号量限流 + 超时重试 + mpsc 汇总 + 优雅停机）
//!
//! 运行：`cargo run -p lab-ext --bin a17_p_crawler_sim`
//!
//! 没有任何网络访问：每个“URL”是一个本地的模拟函数 `fake_fetch`，用 sleep 代表网络延迟，
//! 用确定性的规则决定它成功、慢、出错或永远不返回。把本章学到的零件组装成一个像样的并发程序：
//!
//! ```text
//!            ┌───────────── 取消令牌 (watch) ─────────────┐
//!            ▼                                            │
//!  urls ──► 调度器 ──spawn──► [抓取任务 × N] ──mpsc──► 汇总任务 ──► 报告
//!                     ▲            │
//!                     └─ Semaphore(同时最多 4 个)   每次尝试 timeout(150ms)，最多重试 2 次
//! ```
//!
//! 涉及的知识点：`Semaphore`（限流）、`timeout`（每次尝试的期限）、重试 + 退避、
//! `mpsc`（任务 -> 汇总）、`JoinSet`（等全部任务）、`watch`（取消信号）、`select!`（取消 vs 工作）、
//! 以及“持有许可期间才占用并发额度”这种资源范围（RAII）的写法。
//!
//! 观察什么：
//! - [1] 全量抓取：成功 / 重试后成功 / 最终失败 / 超时 各有多少个，结果按 URL 顺序排序后输出，稳定；
//! - [2] 观测到的最大并发数永远 <= 4；
//! - [3] 在抓取途中触发取消：还没开始的任务直接放弃，正在进行的任务被打断，汇总任务仍然拿到已完成部分的结果
//!   （各类别的具体计数取决于取消那一刻的调度，每次会略有浮动；“没有丢记录”这一点是确定的）。
//!
//! 试着改改：
//! 1. 把 `MAX_CONCURRENCY` 改成 1 或 20，观察总耗时和“最大并发数”的变化；
//! 2. 把 `ATTEMPT_TIMEOUT` 从 150ms 改成 50ms，观察更多 URL 因超时而失败；
//! 3. 把 `MAX_RETRIES` 改成 0，观察“重试后成功”的数量变成 0；
//! 4. 把汇总用的 `mpsc::channel(8)` 的容量改成 1，并让汇总任务每条结果后 sleep 一下，观察背压让抓取任务排队；
//! 5. 把 [3] 里 `sleep(Duration::from_millis(120))` 改成 `sleep(Duration::from_secs(5))`（不取消），对比总耗时。

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::{Semaphore, mpsc, watch};
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

const MAX_CONCURRENCY: usize = 4;
const ATTEMPT_TIMEOUT: Duration = Duration::from_millis(150);
const MAX_RETRIES: u32 = 2;

/// 一次抓取的最终结局。
#[derive(Debug, Clone, PartialEq)]
enum Outcome {
    /// 第几次尝试成功，以及“页面标题”
    Ok { attempts: u32, title: String },
    /// 重试用完仍然失败（最后一次的原因）
    Failed { attempts: u32, reason: String },
    /// 被取消了（停机）
    Cancelled,
}

/// 模拟网络请求。规则（只依赖 url 编号和尝试次数，所以每次运行结果一致）：
/// - 编号 % 7 == 0：永远不返回（服务器挂起）-> 每次尝试都会超时
/// - 编号 % 5 == 0：第一次尝试返回 HTTP 500，之后成功（可通过重试恢复）
/// - 编号 % 4 == 0：第一次尝试很慢（300ms），超过 ATTEMPT_TIMEOUT，重试后变快
/// - 其余：20~60ms 成功
async fn fake_fetch(id: u32, attempt: u32) -> Result<String, String> {
    if id.is_multiple_of(7) {
        std::future::pending::<()>().await; // 永远 Pending：模拟挂死的连接
        unreachable!()
    }
    if id.is_multiple_of(5) && attempt == 1 {
        sleep(Duration::from_millis(15)).await;
        return Err("HTTP 500".to_string());
    }
    let latency = if id.is_multiple_of(4) && attempt == 1 {
        300
    } else {
        20 + (id as u64 % 5) * 10
    };
    sleep(Duration::from_millis(latency)).await;
    Ok(format!("页面 #{id} 的标题"))
}

/// 带超时 + 重试 + 退避的抓取。内部每次 await 都是取消点。
async fn fetch_with_retry(id: u32) -> Outcome {
    let mut last_reason = String::new();
    for attempt in 1..=(MAX_RETRIES + 1) {
        match timeout(ATTEMPT_TIMEOUT, fake_fetch(id, attempt)).await {
            Ok(Ok(title)) => {
                return Outcome::Ok {
                    attempts: attempt,
                    title,
                };
            }
            Ok(Err(e)) => last_reason = e,
            Err(_elapsed) => last_reason = format!("超过 {}ms 超时", ATTEMPT_TIMEOUT.as_millis()),
        }
        // 指数退避：10ms, 20ms, 40ms ...（真实程序里还应加随机抖动 jitter）
        sleep(Duration::from_millis(10 << (attempt - 1))).await;
    }
    Outcome::Failed {
        attempts: MAX_RETRIES + 1,
        reason: last_reason,
    }
}

/// 抓取阶段需要共享的东西。
#[derive(Clone)]
struct Shared {
    sem: Arc<Semaphore>,
    running: Arc<AtomicUsize>,
    max_running: Arc<AtomicUsize>,
    cancel: watch::Receiver<bool>,
}

/// 单个抓取任务：先拿许可，再抓取；任何一步都能被取消。
async fn crawl_one(id: u32, shared: Shared, tx: mpsc::Sender<(u32, Outcome)>) {
    let mut cancel = shared.cancel.clone();
    let outcome = tokio::select! {
        biased;
        _ = cancel.wait_for(|c| *c) => Outcome::Cancelled, // 取消优先
        o = async {
            // 许可只在“真正抓取”期间持有：_permit 离开作用域（含被取消 drop）就自动归还
            let _permit = shared.sem.acquire().await.expect("信号量不会被关闭");
            let now = shared.running.fetch_add(1, Ordering::SeqCst) + 1;
            shared.max_running.fetch_max(now, Ordering::SeqCst);
            let o = fetch_with_retry(id).await;
            shared.running.fetch_sub(1, Ordering::SeqCst);
            o
        } => o,
    };
    // 发送失败只可能是汇总任务已退出，忽略即可
    let _ = tx.send((id, outcome)).await;
}

/// 汇总任务：不断收结果，直到所有发送端都 drop（= 所有抓取任务结束）。
async fn collector(mut rx: mpsc::Receiver<(u32, Outcome)>) -> BTreeMap<u32, Outcome> {
    let mut results = BTreeMap::new(); // BTreeMap：按 url 编号有序，输出稳定
    while let Some((id, outcome)) = rx.recv().await {
        results.insert(id, outcome);
    }
    results
}

/// 跑一轮抓取。`cancel_after`：若有值，则这么久之后触发取消（模拟 Ctrl+C）。
async fn run_crawl(
    urls: Vec<u32>,
    cancel_after: Option<Duration>,
) -> (BTreeMap<u32, Outcome>, usize, Duration) {
    let (cancel_tx, cancel_rx) = watch::channel(false);
    let shared = Shared {
        sem: Arc::new(Semaphore::new(MAX_CONCURRENCY)),
        running: Arc::new(AtomicUsize::new(0)),
        max_running: Arc::new(AtomicUsize::new(0)),
        cancel: cancel_rx,
    };
    let (tx, rx) = mpsc::channel(8);
    let collector = tokio::spawn(collector(rx));

    let started = Instant::now();
    let mut tasks = JoinSet::new();
    for id in urls {
        tasks.spawn(crawl_one(id, shared.clone(), tx.clone()));
    }
    drop(tx); // 关键！不 drop 的话，调度器自己手里还有一个发送端，collector 永远等不到 None

    if let Some(d) = cancel_after {
        let _ = timeout(d, async { while tasks.join_next().await.is_some() {} }).await;
        println!(
            "    ——触发取消（此时仍有任务没完成：{}）——",
            !tasks.is_empty()
        );
        cancel_tx.send_replace(true);
    }
    while tasks.join_next().await.is_some() {} // 排空：等所有任务收尾

    let results = collector.await.expect("汇总任务 panic 了");
    (
        results,
        shared.max_running.load(Ordering::SeqCst),
        started.elapsed(),
    )
}

fn summarize(results: &BTreeMap<u32, Outcome>) {
    let (mut first_try, mut retried, mut failed, mut cancelled) = (0, 0, 0, 0);
    for o in results.values() {
        match o {
            Outcome::Ok { attempts: 1, .. } => first_try += 1,
            Outcome::Ok { .. } => retried += 1,
            Outcome::Failed { .. } => failed += 1,
            Outcome::Cancelled => cancelled += 1,
        }
    }
    println!(
        "    首次成功 {first_try}，重试后成功 {retried}，最终失败 {failed}，被取消 {cancelled}（共 {}）",
        results.len()
    );
}

#[tokio::main]
async fn main() {
    let urls: Vec<u32> = (1..=24).collect();

    // ---------- [1][2] 全量抓取 ----------
    println!(
        "[1] 抓取 {} 个 URL，并发上限 {MAX_CONCURRENCY}，每次尝试期限 {}ms，最多重试 {MAX_RETRIES} 次",
        urls.len(),
        ATTEMPT_TIMEOUT.as_millis()
    );
    let (results, max_running, elapsed) = run_crawl(urls.clone(), None).await;
    summarize(&results);
    for (id, o) in &results {
        match o {
            Outcome::Ok { attempts, title } if *attempts > 1 => {
                println!("    #{id}: 第 {attempts} 次才成功 -> {title}")
            }
            Outcome::Failed { attempts, reason } => {
                println!("    #{id}: 尝试 {attempts} 次后失败：{reason}")
            }
            _ => {}
        }
    }
    println!(
        "[2] 观测到的最大并发数 = {max_running}（上限 {MAX_CONCURRENCY}）；总耗时 >= 一个 150ms 超时：{}",
        elapsed >= ATTEMPT_TIMEOUT
    );

    // ---------- [3] 中途取消 ----------
    println!("[3] 抓取途中取消：120ms 后触发");
    let (results, _, elapsed) = run_crawl(urls, Some(Duration::from_millis(120))).await;
    summarize(&results);
    println!(
        "    所有 URL 都有记录（没有丢结果）：{}",
        results.len() == 24
    );
    println!(
        "    总耗时远小于完整运行（< 1s）：{}",
        elapsed < Duration::from_secs(1)
    );
    println!("完成。");
}
