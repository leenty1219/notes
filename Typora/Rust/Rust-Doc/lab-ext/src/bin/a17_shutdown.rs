//! # a17 · 优雅停机（graceful shutdown）：取消令牌 + JoinSet 排空 + 超时兜底
//!
//! 运行：`cargo run -p lab-ext --bin a17_shutdown`
//!
//! 服务端程序收到“该停了”的信号后，应当：
//! 1. 通知所有任务“请收尾”（广播一个取消信号）；
//! 2. 等它们把手头的活做完、清理资源（`JoinSet::join_next` 逐个收）；
//! 3. 给等待加一个**总期限**（`timeout`），超过期限的任务就强行 `abort`。
//!
//! 取消令牌这里用 `tokio::sync::watch<bool>` 手工做了一个最小版（社区里有现成的
//! `tokio_util::sync::CancellationToken`，本仓库没有依赖 tokio-util，所以只在文档里以 `ignore` 展示）。
//! 真实程序里“收到信号”通常来自 `tokio::signal::ctrl_c()`（需要 tokio 的 `signal` feature），
//! 这里用一个定时器任务模拟“用户按下了 Ctrl+C”。
//!
//! 观察什么：
//! - [1] 令牌的 API：`cancel()` / `is_cancelled()` / `cancelled().await`，可 clone；
//! - [2] 三个“听话的” worker 在收到信号后各自清理，按清理耗时依次退出；
//! - [3] 一个“不听话的” worker（忽略信号）被 `timeout` 兜底后 `abort_all()` 强制取消，
//!   它里面的 `Drop` 守卫仍然会运行；
//! - [4] 关闭顺序：先停止“接收新活”（关闭任务通道），再取消，再排空。
//!
//! 试着改改：
//! 1. 把 `DRAIN_TIMEOUT` 从 300ms 改成 2000ms，观察“不听话的 worker”要等很久（直到它自己睡醒）；
//! 2. 把 `stubborn` 的 `sleep(Duration::from_secs(5))` 换成 `loop { token.cancelled().await; break }`，观察它也变“听话”；
//! 3. 去掉 [4] 里 `drop(job_tx)`，观察 worker 的 `recv()` 永远等不到 None（只能靠取消令牌退出）；
//! 4. 在令牌的 `cancelled` 里把 `wait_for(|v| *v)` 换成 `changed().await`，思考：如果取消发生在订阅之前会怎样？
//!    （`changed` 只在“之后的变化”触发，`wait_for` 会先检查当前值——这是常见 bug 来源）。

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use tokio::sync::{mpsc, watch};
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep, timeout_at};

const DRAIN_TIMEOUT: Duration = Duration::from_millis(300);

/// 最小版取消令牌：基于 `watch<bool>`。克隆成本很低，每份都能等待、也都能触发取消。
#[derive(Clone)]
struct CancelToken {
    tx: Arc<watch::Sender<bool>>,
    rx: watch::Receiver<bool>,
}

impl CancelToken {
    fn new() -> Self {
        let (tx, rx) = watch::channel(false);
        Self {
            tx: Arc::new(tx),
            rx,
        }
    }

    fn cancel(&self) {
        // send_replace 不要求有接收者在线（普通 send 在没有接收者时会返回 Err）
        self.tx.send_replace(true);
    }

    fn is_cancelled(&self) -> bool {
        *self.rx.borrow()
    }

    /// 等到被取消为止。若已经取消过，立刻返回（这是 wait_for 的好处：先看当前值）。
    async fn cancelled(&self) {
        let mut rx = self.rx.clone();
        // wait_for 先检查当前值，满足条件就立刻返回；否则等到值变化再检查
        let _ = rx.wait_for(|cancelled| *cancelled).await;
    }
}

struct DropGuard(String);
impl Drop for DropGuard {
    fn drop(&mut self) {
        println!("    （{} 的守卫被释放）", self.0);
    }
}

#[tokio::main]
async fn main() {
    // ---------- [1] 令牌本身 ----------
    println!("[1] 取消令牌的基本行为");
    let token = CancelToken::new();
    let t2 = token.clone();
    println!("    取消前：is_cancelled = {}", token.is_cancelled());
    let waiter = tokio::spawn(async move {
        t2.cancelled().await;
        "等待者被唤醒"
    });
    sleep(Duration::from_millis(10)).await;
    token.cancel();
    println!("    {}", waiter.await.unwrap());
    // 取消之后才来等的人，也会立刻返回（电平触发，而不是边沿触发）
    token.cancelled().await;
    println!(
        "    取消后再 cancelled().await：立刻返回，is_cancelled = {}",
        token.is_cancelled()
    );

    // ---------- [2][3][4] 完整的停机流程 ----------
    println!("[2] 启动：一个任务分发器 + 3 个听话的 worker + 1 个不听话的 worker");
    let token = CancelToken::new();
    let (job_tx, job_rx) = mpsc::channel::<u32>(16);
    let job_rx = Arc::new(tokio::sync::Mutex::new(job_rx)); // 多个 worker 共享一个接收端
    let processed = Arc::new(AtomicU32::new(0));
    let mut workers = JoinSet::new();

    for id in 1..=3u64 {
        let (token, job_rx, processed) = (token.clone(), job_rx.clone(), processed.clone());
        workers.spawn(async move {
            loop {
                // 先看有没有取消，再看有没有活；biased 让“取消”优先
                let job = tokio::select! {
                    biased;
                    _ = token.cancelled() => break,
                    // 注意：持有 tokio Mutex 的 guard 去 await recv，这就是它存在的意义
                    job = async { job_rx.lock().await.recv().await } => job,
                };
                match job {
                    Some(_n) => {
                        sleep(Duration::from_millis(5)).await; // 处理一个任务
                        processed.fetch_add(1, Ordering::SeqCst);
                    }
                    None => break, // 通道关闭 = 不会再有新任务
                }
            }
            // 收尾工作：清理耗时和 id 成正比，这样退出顺序是确定的
            sleep(Duration::from_millis(id * 20)).await;
            format!("worker-{id}")
        });
    }
    // 不听话的 worker：忽略令牌，睡 5 秒（真实世界里就是“卡在某个没有取消点的操作上”）
    workers.spawn(async {
        let _g = DropGuard("stubborn worker".into());
        sleep(Duration::from_secs(5)).await;
        "stubborn".to_string()
    });

    // 往通道里放 12 个任务
    for n in 0..12 {
        job_tx.send(n).await.unwrap();
    }

    // 模拟 Ctrl+C：80ms 后触发取消
    let trigger = token.clone();
    tokio::spawn(async move {
        sleep(Duration::from_millis(80)).await;
        println!("[3] 收到“Ctrl+C”：开始停机");
        trigger.cancel();
    });

    // 阶段 1：等待信号
    token.cancelled().await;
    // 阶段 2：不再接受新任务（关闭发送端）。worker 看到 None 或取消令牌都会退出。
    drop(job_tx);
    println!("    阶段 1：已停止接收新任务");

    // 阶段 3：排空，带“总期限”。
    // 用 timeout_at(同一个 deadline, join_next()) 而不是每次 timeout(固定时长, ..)：
    // 否则每收一个任务就重新计时，总等待时间就没有上限了。join_next 是取消安全的，被超时打断不会丢结果。
    println!(
        "    阶段 2：等待 worker 收尾（最多 {}ms）……",
        DRAIN_TIMEOUT.as_millis()
    );
    let deadline = Instant::now() + DRAIN_TIMEOUT;
    let mut timed_out = false;
    loop {
        match timeout_at(deadline, workers.join_next()).await {
            Ok(Some(Ok(name))) => println!("    收尾完成：{name}"),
            Ok(Some(Err(e))) => println!("    某个任务异常：{e}"),
            Ok(None) => break, // JoinSet 已空：全部退出
            Err(_) => {
                timed_out = true;
                break;
            }
        }
    }
    if timed_out {
        println!(
            "[4] 期限已到：仍有 {} 个任务没退出，强制 abort_all",
            workers.len()
        );
        workers.abort_all();
        // abort 之后仍要 join_next 收尾，才能确认它们真的结束（Drop 守卫在这时运行）
        while let Some(res) = workers.join_next().await {
            if let Err(e) = res {
                println!("    被强制取消：is_cancelled = {}", e.is_cancelled());
            }
        }
    } else {
        println!("    全部在期限内退出");
    }
    // processed 与调度有关（只要有 worker 在取消前处理过任务就大于 0），这里只做布尔判断
    println!(
        "    已处理任务数 > 0：{}",
        processed.load(Ordering::SeqCst) > 0
    );
    println!("全部停机完成。");
}
