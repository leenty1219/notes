//! # c16_sync_channel：有界通道、背压（backpressure）、rendezvous
//!
//! 运行：`cargo run -p lab --bin c16_sync_channel`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「sync_channel：有界通道与背压」
//!
//! ## 观察什么
//! - `mpsc::channel()` 是**无界**的：生产者快、消费者慢时，队列会无限涨（内存涨）。
//! - `mpsc::sync_channel(n)` 是**有界**的：队列满了 `send` 就阻塞，这就是「背压」：慢消费者拖慢生产者。
//! - `try_send` 不阻塞，满了返回 `TrySendError::Full(值)`，值还给你。
//! - `sync_channel(0)` 是 rendezvous（会合）通道：没有缓冲，`send` 要等到对面 `recv` 才返回。
//!
//! ## 试着改改
//! 1. 步骤 2：把 `CAP` 改成 1 / 5 / 100，观察「最多积压数」和生产者耗时怎么变。
//! 2. 步骤 3：把主线程的 `sleep(80ms)` 改成 0，观察 `send` 耗时的变化。
//! 3. 步骤 1：把 `try_send(3)` 的返回值 `Err(TrySendError::Full(x))` 里的 `x` 用起来（值没有丢）。
//! 4. 用 `sync_channel` 当作「信号量」：容量=并发上限，每个任务开始前 send、结束后 recv。

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, TrySendError};
use std::thread;
use std::time::{Duration, Instant};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 返回 (生产者耗时, 最大积压数)。bounded=None → 无界 channel，Some(cap) → sync_channel(cap)
fn run(bounded: Option<usize>, items: usize, consumer_delay: Duration) -> (Duration, usize) {
    // 「积压数」= 已被生产者放进去、尚未被消费者取走的条目数
    let queued = Arc::new(AtomicUsize::new(0));
    let max_seen = Arc::new(AtomicUsize::new(0));

    // 两种发送端类型不同，用闭包统一成「send 一个 u32」
    let (send, rx): (Box<dyn Fn(u32) + Send>, mpsc::Receiver<u32>) = match bounded {
        None => {
            let (tx, rx) = mpsc::channel();
            (Box::new(move |v| tx.send(v).unwrap()), rx)
        }
        Some(cap) => {
            let (tx, rx) = mpsc::sync_channel(cap);
            (Box::new(move |v| tx.send(v).unwrap()), rx)
        }
    };

    let consumer = {
        let queued = Arc::clone(&queued);
        thread::spawn(move || {
            for _ in rx {
                queued.fetch_sub(1, Ordering::SeqCst);
                thread::sleep(consumer_delay); // 慢消费者
            }
        })
    };

    let start = Instant::now();
    {
        let (queued, max_seen) = (Arc::clone(&queued), Arc::clone(&max_seen));
        let producer = thread::spawn(move || {
            for i in 0..items as u32 {
                let now = queued.fetch_add(1, Ordering::SeqCst) + 1;
                max_seen.fetch_max(now, Ordering::SeqCst);
                send(i); // 有界且队列满时，在这里阻塞
            }
            // send 闭包（连同里面的 tx）在这里被 drop → 消费者的 for 循环才能结束
        });
        producer.join().unwrap();
    }
    let producer_time = start.elapsed();
    consumer.join().unwrap();
    (producer_time, max_seen.load(Ordering::SeqCst))
}

fn main() {
    step(1, "try_send：满了就报错，值还给你");
    let (tx, rx) = mpsc::sync_channel::<i32>(2);
    println!("  try_send(1) = {:?}", tx.try_send(1));
    println!("  try_send(2) = {:?}", tx.try_send(2));
    match tx.try_send(3) {
        Err(TrySendError::Full(v)) => println!("  try_send(3) = Full({v})：容量 2 已满，3 被退回"),
        other => println!("  意外: {other:?}"),
    }
    println!("  recv 取走一个: {:?}", rx.recv());
    println!("  现在 try_send(3) = {:?}", tx.try_send(3));

    step(2, "背压：同样的慢消费者，无界 vs 有界");
    const ITEMS: usize = 20;
    const CAP: usize = 2;
    let delay = Duration::from_millis(10);

    let (t_unb, max_unb) = run(None, ITEMS, delay);
    println!(
        "  无界: 生产者几乎瞬间发完（< 消费总时长的一半）? {}",
        t_unb < delay * (ITEMS as u32) / 2
    );
    println!(
        "  无界: 积压最多接近 {ITEMS} 条（> {} 条）? {}",
        CAP + 3,
        max_unb > CAP + 3
    );

    let (t_b, max_b) = run(Some(CAP), ITEMS, delay);
    println!(
        "  有界(cap={CAP}): 生产者被消费者拖慢（耗时 ≥ (ITEMS-CAP-2)×delay）? {}",
        t_b >= delay * (ITEMS - CAP - 2) as u32
    );
    // 积压 = 队列里 CAP 个 + 生产者手里正在等位置的 1 个（它已 fetch_add 但还没放进去）
    println!(
        "  有界(cap={CAP}): 积压不超过 cap+1 = {} ? {}",
        CAP + 1,
        max_b <= CAP + 1
    );

    step(3, "rendezvous：sync_channel(0)，send 要等到有人 recv");
    let (tx, rx) = mpsc::sync_channel::<&str>(0);
    println!("  没有人在 recv 时 try_send = {:?}", tx.try_send("x"));
    let sender = thread::spawn(move || {
        let t = Instant::now();
        tx.send("握手").unwrap(); // 阻塞，直到主线程 recv
        t.elapsed()
    });
    thread::sleep(Duration::from_millis(80)); // 故意晚点接收
    println!("  主线程终于 recv: {:?}", rx.recv().unwrap());
    let blocked_for = sender.join().unwrap();
    println!(
        "  发送方被阻塞了 ≥ 60ms ? {}",
        blocked_for >= Duration::from_millis(60)
    );

    step(4, "SyncSender 也能 clone；用法与 Sender 相同");
    let (tx, rx) = mpsc::sync_channel::<u8>(4);
    let handles: Vec<_> = (0..3u8)
        .map(|i| {
            let tx = tx.clone();
            thread::spawn(move || tx.send(i).unwrap())
        })
        .collect();
    drop(tx);
    for h in handles {
        h.join().unwrap();
    }
    let mut got: Vec<u8> = rx.iter().collect();
    got.sort();
    println!("  三个生产者的结果: {got:?}");
}
