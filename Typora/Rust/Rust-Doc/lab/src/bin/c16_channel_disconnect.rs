//! # c16_channel_disconnect：通道的「断开」语义与全部错误类型
//!
//! 运行：`cargo run -p lab --bin c16_channel_disconnect`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「通道的关闭与错误」
//!
//! ## 观察什么
//! - 所有 `Sender` 都 drop 了 → `recv()` 返回 `Err(RecvError)`，迭代器结束；但已入队的消息仍会先被取完。
//! - `Receiver` drop 了 → `send()` 返回 `Err(SendError(原值))`：值没有丢，还给你。
//! - `try_recv` 的两种错误：`Empty`（暂时没有）、`Disconnected`（永远没有了）。
//! - `recv_timeout` 的两种错误：`Timeout`、`Disconnected`。
//! - 「接收端 drop」是一个天然的取消信号：生产者发现 `send` 失败就该收工（步骤 7）。
//!
//! ## 试着改改
//! 1. 步骤 1：在 `drop(tx)` 前多 `send` 几条，确认它们在 Err 出现之前都能被取到。
//! 2. 步骤 2：打印 `SendError` 里的 `.0`，验证原值被还回来了。
//! 3. 步骤 7：把 `drop(rx)` 删掉，生产者会一直发到 1000 条才结束。
//! 4. 把 `rx.recv().unwrap()` 用在已断开的通道上 → 线程 panic：`called Result::unwrap() on an Err value: RecvError`。

use std::sync::mpsc::{self, RecvTimeoutError, TryRecvError, TrySendError};
use std::thread;
use std::time::Duration;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

fn main() {
    step(1, "所有 Sender 都 drop：先取完缓冲，再 Err");
    let (tx, rx) = mpsc::channel();
    tx.send("a").unwrap();
    tx.send("b").unwrap();
    drop(tx);
    println!("  recv: {:?}", rx.recv());
    println!("  recv: {:?}", rx.recv());
    let err = rx.recv().unwrap_err();
    println!("  recv: Err({err:?})   Display = {err:?} / “{err}”");

    step(2, "Receiver 被 drop：send 失败，值还给你");
    let (tx, rx) = mpsc::channel::<String>();
    drop(rx);
    let err = tx.send(String::from("没人收的信")).unwrap_err();
    println!("  Debug   = {err:?}");
    println!("  Display = {err}");
    println!("  取回的原值 = {:?}", err.0);

    step(3, "try_recv：Empty 与 Disconnected 的区别");
    let (tx, rx) = mpsc::channel::<i32>();
    println!("  tx 还活着、没消息: {:?}", rx.try_recv());
    assert_eq!(rx.try_recv(), Err(TryRecvError::Empty));
    drop(tx);
    println!("  tx 已 drop:       {:?}", rx.try_recv());
    assert_eq!(rx.try_recv(), Err(TryRecvError::Disconnected));
    println!(
        "  Display: Empty = “{}”, Disconnected = “{}”",
        TryRecvError::Empty,
        TryRecvError::Disconnected
    );

    step(4, "recv_timeout：Timeout 与 Disconnected");
    let (tx, rx) = mpsc::channel::<i32>();
    let r = rx.recv_timeout(Duration::from_millis(30));
    println!("  tx 活着，等 30ms: {r:?}");
    assert_eq!(r, Err(RecvTimeoutError::Timeout));
    drop(tx);
    let r = rx.recv_timeout(Duration::from_millis(30));
    println!("  tx 已 drop:       {r:?}（立刻返回，不会真的等 30ms）");
    println!(
        "  Display: Timeout = “{}”, Disconnected = “{}”",
        RecvTimeoutError::Timeout,
        RecvTimeoutError::Disconnected
    );

    step(5, "还剩一个 Sender 就还没断开");
    let (tx1, rx) = mpsc::channel::<i32>();
    let tx2 = tx1.clone();
    drop(tx1);
    println!("  drop(tx1) 后: {:?}（tx2 还在）", rx.try_recv());
    drop(tx2);
    println!("  drop(tx2) 后: {:?}", rx.try_recv());

    step(6, "有界通道的错误：TrySendError::{Full, Disconnected}");
    let (tx, rx) = mpsc::sync_channel::<i32>(1);
    println!("  try_send(1): {:?}", tx.try_send(1));
    println!("  try_send(2): {:?}", tx.try_send(2));
    drop(rx);
    let e = tx.try_send(3);
    println!("  rx drop 后 try_send(3): {e:?}");
    assert!(matches!(e, Err(TrySendError::Disconnected(3))));
    println!("  rx drop 后 send(4):     {:?}", tx.send(4));

    step(7, "接收端 drop = 取消信号：生产者发现 send 失败就退出");
    let (tx, rx) = mpsc::channel::<u32>();
    let producer = thread::spawn(move || {
        let mut sent = 0;
        for i in 0..1000 {
            if tx.send(i).is_err() {
                break; // 对面不要了，别再白忙活
            }
            sent += 1;
            thread::sleep(Duration::from_millis(2));
        }
        sent
    });
    for _ in 0..3 {
        println!("  消费者收到 {}", rx.recv().unwrap());
    }
    drop(rx); // 消费者「不想要了」
    let sent = producer.join().unwrap();
    println!(
        "  生产者发现断开后停下；发出过的条数 < 1000 ? {}",
        sent < 1000
    );
}
