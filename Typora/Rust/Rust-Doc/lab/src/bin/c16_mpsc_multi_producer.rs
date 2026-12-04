//! # c16_mpsc_multi_producer：多个生产者（tx.clone）与「忘了 drop 原始 tx」的坑
//!
//! 运行：`cargo run -p lab --bin c16_mpsc_multi_producer`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「创建多个生产者」
//!
//! ## 观察什么
//! - `tx.clone()` 得到一个指向同一通道的新发送端（和 `Arc::clone` 一个味道）。
//! - 不同线程的消息交错顺序不确定，**同一个线程发出的消息保持先后顺序**（步骤 2 验证）。
//! - 最常见的卡死：忘了 drop 主线程手里的原始 `tx`，`for x in rx` 永远等不到结束（步骤 3 用超时安全地演示）。
//! - 多个消费者要共享一个 `Receiver` 就得 `Arc<Mutex<Receiver<T>>>`（步骤 5，p02_worker_pool 里有完整版）。
//!
//! ## 试着改改
//! 1. 步骤 1：把 `drop(tx)` 删掉，`for` 循环将永远不结束（真的会卡死，Ctrl-C 退出）。
//! 2. 步骤 4：把 `for received in rx.try_iter()` 换成 `rx.iter()`，对比「取现有的」和「一直等」。
//! 3. 步骤 5：把 `let msg = rx.lock().unwrap().recv();` 换成 `while let Ok(msg) = rx.lock().unwrap().recv() {`，
//!    锁会在整个循环体期间被持有 → 其他 worker 全被挡住（并发退化为串行，注意耗时）。
//! 4. 想让每个线程有「自己的」接收端：给每个 worker 各建一个 channel（而不是共享 Receiver）。

use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

fn main() {
    step(1, "三个生产者，一个消费者");
    let (tx, rx) = mpsc::channel::<(usize, u32)>();
    let mut handles = Vec::new();
    for id in 0..3 {
        let tx = tx.clone(); // 每个线程拿自己的一份发送端
        handles.push(thread::spawn(move || {
            for seq in 0..3 {
                tx.send((id, seq)).unwrap();
                thread::sleep(Duration::from_millis(5));
            }
        })); // 线程结束时这份 tx 被 drop
    }
    drop(tx); // ★ 关键：主线程手里的原始 tx 也要 drop，否则通道永远「还有发送者」
    let mut all: Vec<(usize, u32)> = rx.iter().collect(); // 所有发送端都 drop 后迭代结束
    println!("  收到的原始顺序每次可能不同；共 {} 条", all.len());
    // 为了让输出稳定：先按到达顺序检查「每个线程内部有序」，再排序后打印
    let per_producer_in_order = (0..3).all(|id| {
        let seqs: Vec<u32> = all
            .iter()
            .filter(|(i, _)| *i == id)
            .map(|(_, s)| *s)
            .collect();
        seqs.windows(2).all(|w| w[0] < w[1])
    });
    all.sort();
    println!("  排序后: {all:?}");
    for h in handles {
        h.join().unwrap();
    }

    step(2, "同一发送者的消息保序，不同发送者之间不保证");
    println!("  每个生产者内部的 seq 严格递增 ? {per_producer_in_order}");

    step(3, "忘了 drop 原始 tx：接收端永远等不到「结束」");
    let (tx, rx) = mpsc::channel::<i32>();
    let tx_for_thread = tx.clone();
    thread::spawn(move || {
        tx_for_thread.send(1).unwrap();
        // tx_for_thread 在这里被 drop，但主线程还握着 tx
    });
    println!(
        "  第一次: {:?}",
        rx.recv_timeout(Duration::from_millis(200))
    );
    // 没有 drop(tx)：通道仍然「连着」，所以是 Timeout 而不是 Disconnected
    match rx.recv_timeout(Duration::from_millis(100)) {
        Err(RecvTimeoutError::Timeout) => {
            println!("  第二次: Timeout —— 还有发送端(tx)活着，可能还会来消息")
        }
        other => println!("  第二次: {other:?}"),
    }
    drop(tx);
    match rx.recv_timeout(Duration::from_millis(100)) {
        Err(RecvTimeoutError::Disconnected) => {
            println!("  drop(tx) 之后: Disconnected —— 再也不会有消息了")
        }
        other => println!("  drop(tx) 之后: {other:?}"),
    }

    step(4, "iter() 与 try_iter()：一直等 vs 只取现有的");
    let (tx, rx) = mpsc::channel();
    for i in 1..=3 {
        tx.send(i).unwrap();
    }
    // try_iter 不阻塞：取完当前队列里的就结束（哪怕 tx 还活着）
    let now: Vec<i32> = rx.try_iter().collect();
    println!("  try_iter 取到现有的: {now:?}");
    println!(
        "  再取一次: {:?}（队列空了，但不会阻塞）",
        rx.try_iter().collect::<Vec<i32>>()
    );
    drop(tx);

    step(5, "多个消费者：Arc<Mutex<Receiver<T>>> 共享一个接收端");
    let (tx, rx) = mpsc::channel::<u32>();
    let rx = Arc::new(Mutex::new(rx));
    let (done_tx, done_rx) = mpsc::channel::<(usize, u32)>();
    let mut workers = Vec::new();
    for id in 0..3 {
        let rx = Arc::clone(&rx);
        let done_tx = done_tx.clone();
        workers.push(thread::spawn(move || {
            loop {
                // 注意写法：先把「取任务」这一步做完、锁随即释放，再去处理任务
                let msg = rx.lock().unwrap().recv(); // 临时的 MutexGuard 在这条语句结束时就 drop 了
                match msg {
                    Ok(n) => done_tx.send((id, n * 10)).unwrap(),
                    Err(_) => break, // 通道关闭 → 收工
                }
            }
        }));
    }
    drop(done_tx);
    for n in 1..=6 {
        tx.send(n).unwrap();
    }
    drop(tx); // 关闭任务通道，worker 们才会退出
    let mut results: Vec<u32> = done_rx.iter().map(|(_, v)| v).collect();
    results.sort(); // 哪个 worker 处理哪个任务不固定，但结果集合固定
    println!("  结果集合: {results:?}");
    for w in workers {
        w.join().unwrap();
    }
}
