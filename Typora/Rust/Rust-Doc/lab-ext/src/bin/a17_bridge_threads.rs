//! # a17 · 线程与 async 的桥接（对应官方 17.6）
//!
//! 运行：`cargo run -p lab-ext --bin a17_bridge_threads`
//!
//! 官方书的结论：不是“线程还是 async”，而是“线程和 async 一起用”。常见的桥接方式有：
//!
//! | 方向                      | 工具                                                         |
//! |---------------------------|--------------------------------------------------------------|
//! | 普通线程 -> async 任务    | `mpsc::UnboundedSender::send`（同步）或 `Sender::blocking_send` |
//! | async 任务 -> 普通线程    | `Receiver::blocking_recv`、`oneshot::Receiver::blocking_recv` |
//! | async 里调同步重活        | `spawn_blocking`（拿回结果）                                 |
//! | 同步代码里跑一个 future   | `Runtime::block_on`、`Handle::block_on`                      |
//! | 线程里想往运行时 spawn    | 先 `Handle::current()` 取句柄，再 `handle.spawn(..)`         |
//!
//! 观察什么：
//! - [1] 官方 17-25 的写法：线程里阻塞地发消息，async 里 `rx.recv().await`；
//! - [2] 有界通道 + `blocking_send`：线程会被背压挡住（通道满了就等）；
//! - [3] async 任务把计算交给专用线程，再用 oneshot 取回结果（等价于 `spawn_blocking`）；
//! - [4] 线程里拿 `Handle` 往运行时里 spawn 任务；
//! - [5] 反向：在 async 里调用 `blocking_recv` 会 panic，因为它会卡住运行时线程。
//!
//! 试着改改：
//! 1. 把 [2] 的通道容量改成 100，观察线程不再被背压阻塞；
//! 2. 把 [5] 的 `spawn_blocking` 去掉，直接在 async 块里 `rx.blocking_recv()`，观察 panic：
//!    `Cannot block the current thread from within a runtime`；
//! 3. 在 [4] 里把 `handle.spawn` 换成 `tokio::spawn`（线程里没有运行时上下文），观察 panic：
//!    `there is no reactor running, must be called from the context of a Tokio 1.x runtime`；
//! 4. 在 [3] 里把 oneshot 的 `blocking_recv` 的一端换成 `.await`，思考它们分别适用于哪一侧。

use std::thread;
use std::time::Duration;
use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot};
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    // ---------- [1] 线程 -> async（无界通道） ----------
    println!("[1] 普通线程里 send，async 里 recv().await（官方 17-25）");
    let (tx, mut rx) = mpsc::unbounded_channel::<u32>();
    thread::spawn(move || {
        for i in 1..=3 {
            tx.send(i).unwrap(); // 同步函数，不需要运行时
            thread::sleep(Duration::from_millis(10)); // 线程里可以放心阻塞
        }
    });
    while let Some(v) = rx.recv().await {
        println!("    async 侧收到 {v}");
    }

    // ---------- [2] 有界通道 + blocking_send ----------
    println!("[2] 有界通道：线程里 blocking_send 会被背压挡住");
    let (tx, mut rx) = mpsc::channel::<u32>(1);
    let producer = thread::spawn(move || {
        let mut waited = 0;
        for i in 1..=4 {
            // 通道满时，blocking_send 阻塞这个线程（线程阻塞是允许的）
            let t = std::time::Instant::now();
            tx.blocking_send(i).unwrap();
            if t.elapsed() > Duration::from_millis(20) {
                waited += 1;
            }
        }
        waited
    });
    sleep(Duration::from_millis(60)).await; // 故意晚点才开始消费
    let mut got = Vec::new();
    while let Some(v) = rx.recv().await {
        got.push(v);
        sleep(Duration::from_millis(30)).await; // 慢消费
    }
    println!("    消费者收到：{got:?}");
    println!("    生产线程被背压阻塞过：{}", producer.join().unwrap() > 0);

    // ---------- [3] async -> 专用线程 -> 结果回来 ----------
    println!("[3] async 把重活交给线程，用 oneshot 取结果");
    let (res_tx, res_rx) = oneshot::channel::<u64>();
    thread::spawn(move || {
        let sum: u64 = (1..=1_000_000u64).sum(); // 假装是很重的计算
        let _ = res_tx.send(sum);
    });
    println!(
        "    线程算出的结果（等待期间运行时线程是空闲的）：{}",
        res_rx.await.unwrap()
    );
    // 更省事的等价写法
    let sum = tokio::task::spawn_blocking(|| (1..=1_000_000u64).sum::<u64>())
        .await
        .unwrap();
    println!("    spawn_blocking 版：{sum}");

    // ---------- [4] 线程里往运行时 spawn ----------
    println!("[4] 线程里用 Handle 往运行时里 spawn 任务");
    let handle = Handle::current(); // 必须在运行时上下文里拿
    let t = thread::spawn(move || {
        // 这个线程不属于运行时，直接 tokio::spawn 会 panic；用 handle.spawn 就可以
        let jh = handle.spawn(async {
            sleep(Duration::from_millis(10)).await;
            "在运行时里跑完的任务"
        });
        // 线程里想等结果：handle.block_on（线程不是运行时 worker，允许阻塞）
        handle.block_on(jh).unwrap()
    });
    // 在 async 里 join 一个线程也会阻塞 worker：用 spawn_blocking 包起来
    let msg = tokio::task::spawn_blocking(move || t.join().unwrap())
        .await
        .unwrap();
    println!("    线程拿到：{msg}");

    // ---------- [5] async 里不能 blocking_recv ----------
    println!("[5] async 里直接 blocking_recv 会 panic；放进 spawn_blocking 才合法");
    let (tx, mut rx) = mpsc::channel::<&str>(1);
    tx.send("消息").await.unwrap();
    drop(tx);
    let got = tokio::task::spawn_blocking(move || rx.blocking_recv())
        .await
        .unwrap();
    println!("    spawn_blocking 里 blocking_recv：{got:?}");
    println!("完成。");
}
