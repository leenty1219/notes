//! # c16_pipeline：多级流水线（线程 + 有界通道 + 并行 stage + 乱序重排 + 级联关闭）
//!
//! 运行：`cargo run -p lab --bin c16_pipeline`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「综合：多级流水线」
//!
//! ```text
//!  generate ──▶ [sync_channel] ──▶ transform ×3 workers ──▶ [sync_channel] ──▶ tag ──▶ [sync_channel] ──▶ sink
//!  (1 线程)        有界队列        (共享一个 Receiver)          有界队列      (1 线程)      有界队列      (主线程，按序号重排)
//! ```
//!
//! ## 观察什么
//! - 每一级都是一个线程（或一组线程），级与级之间用 **有界** 通道连接：下游慢，上游自动被「背压」拖慢，内存不会无限涨。
//! - 并行 stage（3 个 worker 共享 `Arc<Mutex<Receiver<_>>>`）会把顺序打乱；条目带上序号 `seq`，
//!   终点用 `BTreeMap` 做「重排缓冲」把顺序还原。
//! - **关闭是级联的，靠所有权**：生成器发完 → 它的 `SyncSender` drop → worker 的 `recv` 返回 Err → worker 退出并 drop 下游发送端 → ……
//!   不需要「毒丸」（poison pill）消息，也不需要共享的停止标志。
//! - **取消也是级联的**：终点提前 drop 接收端 → 上一级 `send` 失败 → 逐级向上游传播，生成器只发出了很少几个条目就停了。
//!
//! ## 试着改改
//! 1. 把 `CAP` 改成 1 或 100，观察「生成器领先终点多少」（步骤 2 的「提前取消」里生成数量会变）。
//! 2. 把 worker 数 `WORKERS` 改成 1：输出依然有序（只是慢），去掉重排逻辑也正确；改回 3 并去掉重排 → 顺序乱。
//! 3. 在 worker 里 `panic!` 一次（比如 `if item.seq == 7`），观察级联：join 得到 Err，下游收到的数据不全，终点怎么处理（会一直等 seq 7）。
//! 4. 把 `sync_channel(CAP)` 换成无界的 `channel()`，生成器会瞬间把所有条目塞满内存。

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const CAP: usize = 4; // 每条通道的容量
const WORKERS: usize = 3; // 并行 stage 的线程数

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 在流水线里流动的条目：序号 + 载荷
struct Item<T> {
    seq: usize,
    payload: T,
}

struct Report {
    generated: usize,
    per_worker: Vec<usize>,
    tagged: usize,
    delivered: Vec<String>,
}

/// 跑一遍流水线。`total` 是计划生成的条目数；`take` 为 Some(n) 时，终点只取前 n 个就提前离场（取消）。
fn run_pipeline(total: usize, take: Option<usize>) -> Report {
    // ── 生成器：产出 (seq, 数字)
    let (gen_tx, gen_rx) = mpsc::sync_channel::<Item<u64>>(CAP);
    let generated = Arc::new(AtomicUsize::new(0));
    let generator: JoinHandle<()> = {
        let generated = Arc::clone(&generated);
        thread::Builder::new()
            .name("generate".into())
            .spawn(move || {
                for seq in 0..total {
                    if gen_tx
                        .send(Item {
                            seq,
                            payload: seq as u64 + 1,
                        })
                        .is_err()
                    {
                        return; // 下游已经不要了：取消信号
                    }
                    generated.fetch_add(1, Ordering::SeqCst);
                }
                // gen_tx 在这里 drop → 通知下游「没有更多了」
            })
            .unwrap()
    };

    // ── 并行 transform：多个 worker 共享一个 Receiver
    let (mid_tx, mid_rx) = mpsc::sync_channel::<Item<u64>>(CAP);
    let shared_rx = Arc::new(Mutex::new(gen_rx));
    let workers: Vec<JoinHandle<usize>> = (0..WORKERS)
        .map(|w| {
            let shared_rx = Arc::clone(&shared_rx);
            let mid_tx = mid_tx.clone();
            thread::Builder::new()
                .name(format!("transform-{w}"))
                .spawn(move || {
                    let mut done = 0;
                    loop {
                        // 先取任务（临时守卫在这条语句结束时释放），再去干活：别拿着锁处理！
                        let msg = shared_rx.lock().unwrap().recv();
                        let Ok(item) = msg else { break }; // 上游关闭 → 收工
                        // 「昂贵」的计算：耗时不均匀，才会让完成顺序被打乱
                        thread::sleep(Duration::from_micros(300 * (item.payload % 5)));
                        let out = Item {
                            seq: item.seq,
                            payload: item.payload * item.payload,
                        };
                        if mid_tx.send(out).is_err() {
                            break; // 下游取消 → 我也收工（并且之后 shared_rx 被 drop，继续向上游传播取消）
                        }
                        done += 1;
                    }
                    done
                })
                .unwrap()
        })
        .collect();
    drop(mid_tx); // 原始发送端必须 drop，否则下游永远等不到「结束」
    drop(shared_rx); // 主线程手里的这份 Arc 也要放掉，worker 们全退出后 Receiver 才会被真正销毁

    // ── tag：给每个条目贴标签（单线程 stage）
    let (tag_tx, tag_rx) = mpsc::sync_channel::<Item<String>>(CAP);
    let tagger: JoinHandle<usize> = thread::Builder::new()
        .name("tag".into())
        .spawn(move || {
            let mut n = 0;
            for item in mid_rx {
                let label = if item.payload % 2 == 0 { "偶" } else { "奇" };
                let out = Item {
                    seq: item.seq,
                    payload: format!(
                        "#{:03} {}² = {} ({label})",
                        item.seq,
                        item.seq + 1,
                        item.payload
                    ),
                };
                if tag_tx.send(out).is_err() {
                    break;
                }
                n += 1;
            }
            n
        })
        .unwrap();

    // ── 终点（当前线程）：用 BTreeMap 做重排缓冲，按 seq 顺序交付
    let mut delivered = Vec::new();
    let mut pending: BTreeMap<usize, String> = BTreeMap::new();
    let mut next_seq = 0;
    'outer: for item in tag_rx.iter() {
        pending.insert(item.seq, item.payload);
        // 只要「下一个该交付的序号」已经到了，就连续交付
        while let Some(s) = pending.remove(&next_seq) {
            delivered.push(s);
            next_seq += 1;
            if take.is_some_and(|n| delivered.len() >= n) {
                break 'outer; // 提前离场：下面 tag_rx 随函数结束被 drop
            }
        }
    }
    drop(tag_rx); // 取消信号从这里开始向上游逐级传播

    generator.join().unwrap();
    let per_worker: Vec<usize> = workers.into_iter().map(|w| w.join().unwrap()).collect();
    let tagged = tagger.join().unwrap();
    Report {
        generated: generated.load(Ordering::SeqCst),
        per_worker,
        tagged,
        delivered,
    }
}

fn main() {
    step(1, "完整跑一遍：200 个条目");
    let total = 200;
    let r = run_pipeline(total, None);
    println!(
        "  生成 {}，各 worker 处理数之和 = {}，tag 处理 {}，终点交付 {}",
        r.generated,
        r.per_worker.iter().sum::<usize>(),
        r.tagged,
        r.delivered.len()
    );
    println!(
        "  每个 worker 都分到了活（各自 > 0）? {}   （具体谁处理多少不固定）",
        r.per_worker.iter().all(|&n| n > 0)
    );
    println!("  前 3 条: {:?}", &r.delivered[..3]);
    println!("  后 2 条: {:?}", &r.delivered[total - 2..]);
    let in_order = r
        .delivered
        .iter()
        .enumerate()
        .all(|(i, s)| s.starts_with(&format!("#{i:03}")));
    println!("  交付顺序与生成顺序完全一致（重排缓冲生效）? {in_order}");

    step(2, "提前取消：终点只要前 10 个就走，上游逐级停下");
    let total = 100_000;
    let r = run_pipeline(total, Some(10));
    println!(
        "  终点取到 {} 条；计划生成 {total}，实际只生成了 < 1000 条? {}",
        r.delivered.len(),
        r.generated < 1000
    );
    println!("  （生成器领先终点的距离受通道容量限制：背压 + 取消，不会白白算完 10 万条）");
}
