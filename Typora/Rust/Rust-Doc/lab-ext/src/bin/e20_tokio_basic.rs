//! # e20 · tokio 速览：运行时、spawn、join!、select!、通道、超时、阻塞任务
//!
//! 运行：`cargo run -p lab-ext --bin e20_tokio_basic`
//!
//! 定位：这只是“社区生态篇”里的一页速览，让你知道 tokio 的核心零件长什么样。
//! 异步的原理、`Future`、`Pin`、取消安全等深入内容在第 17 章（`ch17-async.md`）及其配套演示里。
//!
//! 观察什么：
//! - `#[tokio::main]` 只是语法糖：构建一个运行时，把 async main 放进去 `block_on`；
//! - `tokio::spawn` 把 future 变成独立任务，返回 `JoinHandle`；任务里 panic 不会拖垮别的任务，
//!   `handle.await` 会得到 `Err(JoinError)`；
//! - `join!` 并发等待“全部”，`select!` 等待“第一个完成”并**取消**其余分支；
//! - `mpsc` 是异步多生产者单消费者通道；`oneshot` 是一次性回复通道（请求-响应模式）；
//! - `timeout` 给任意 future 加时限；`spawn_blocking` 把阻塞/CPU 密集代码丢到专用线程池，
//!   避免卡住运行时的工作线程。
//!
//! 为了输出稳定，本演示用毫秒级 sleep 控制先后顺序，并且不打印耗时的具体数值。
//!
//! 试着改改：
//! 1. 把第 2 步里 `sleep(30)` 和 `sleep(10)` 的数字对调，观察 select! 选中了哪个分支；
//! 2. 在 `spawn_blocking` 的地方换成直接在 async 函数里 `std::thread::sleep(500ms)`，
//!    并把运行时改成 `#[tokio::main(flavor = "current_thread")]`，观察同时运行的别的任务被卡住；
//! 3. 删掉第 5 步 `drop(tx)`，观察 `while let Some(..) = rx.recv().await` 永不结束（程序挂起）；
//! 4. 把 `JoinHandle` 不 await 就让 main 结束，观察被 spawn 的任务被直接丢弃、没机会运行完。

use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use tokio::time::{sleep, timeout};

fn step(title: &str) {
    println!("\n── {title} ──");
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

async fn fetch(name: &str, delay: u64) -> String {
    sleep(ms(delay)).await; // 注意：必须用 tokio::time::sleep，而不是 std::thread::sleep
    format!("{name}(耗时≈{delay}ms 档)")
}

#[tokio::main] // 默认多线程运行时（需要 rt-multi-thread 特性）
async fn main() {
    step("1. spawn + JoinHandle：独立任务，await 取结果");
    let h = tokio::spawn(async { 21 * 2 });
    println!("任务返回: {}", h.await.unwrap());

    step("2. join! 并发等全部 vs 顺序 await");
    // 顺序：总时间 ≈ 40 + 20；并发：≈ max(40, 20)
    let t0 = tokio::time::Instant::now();
    let (a, b) = tokio::join!(fetch("A", 40), fetch("B", 20));
    let concurrent = t0.elapsed();
    println!("join! 得到: {a} / {b}");
    let t0 = tokio::time::Instant::now();
    let _a = fetch("A", 40).await;
    let _b = fetch("B", 20).await;
    let sequential = t0.elapsed();
    println!("并发比顺序快? {}", concurrent < sequential);

    step("3. select!：谁先完成取谁，其余被取消");
    tokio::select! {
        r = fetch("慢", 60) => println!("选中: {r}"),
        r = fetch("快", 10) => println!("选中: {r}"),
    }
    println!("（“慢”分支的 future 被 drop 了，它没机会跑完）");

    step("4. timeout：给 future 加期限");
    match timeout(ms(20), fetch("太慢的请求", 200)).await {
        Ok(v) => println!("按时完成: {v}"),
        Err(e) => println!("超时: {e}"), // tokio::time::error::Elapsed
    }
    match timeout(ms(200), fetch("很快的请求", 5)).await {
        Ok(v) => println!("按时完成: {v}"),
        Err(e) => println!("超时: {e}"),
    }

    step("5. mpsc 通道：多个生产者，一个消费者");
    let (tx, mut rx) = mpsc::channel::<String>(8); // 容量 8：满了发送方会 await（背压）
    for id in 1..=3 {
        let tx = tx.clone();
        tokio::spawn(async move {
            // 每个生产者错开时间，让输出顺序稳定
            sleep(ms(id * 15)).await;
            tx.send(format!("生产者 {id} 的消息")).await.unwrap();
        });
    }
    drop(tx); // 重要！丢掉原始发送端，否则 rx 永远等不到“所有发送端都关闭”
    while let Some(msg) = rx.recv().await {
        println!("收到: {msg}");
    }
    println!("所有发送端都已关闭，recv 返回 None，循环结束");

    step("6. oneshot：请求-响应（“给我算一下，把结果送回来”）");
    let (reply_tx, reply_rx) = oneshot::channel::<u64>();
    tokio::spawn(async move {
        sleep(ms(10)).await;
        let _ = reply_tx.send((1..=10).product()); // 只能发一次
    });
    println!("10! = {}", reply_rx.await.unwrap());

    step("7. 任务 panic 不会拖垮整个程序，JoinError 告诉你发生了什么");
    // 静默默认的 panic 打印，避免 stderr 刷屏
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let bad = tokio::spawn(async {
        panic!("任务内部崩溃");
    });
    let res = bad.await;
    std::panic::set_hook(hook);
    match res {
        Ok(()) => println!("居然没 panic"),
        Err(e) => println!("is_panic = {}，程序继续运行", e.is_panic()),
    }

    step("8. abort：取消任务");
    let long = tokio::spawn(async {
        sleep(ms(10_000)).await;
        "不会到这里"
    });
    long.abort();
    match long.await {
        Ok(v) => println!("完成了: {v}"),
        Err(e) => println!("被取消: is_cancelled = {}", e.is_cancelled()),
    }

    step("9. spawn_blocking：把阻塞/CPU 密集工作移出异步工作线程");
    let sum = tokio::task::spawn_blocking(|| {
        // 这里可以安全地做 std::thread::sleep、同步文件 IO、重计算
        std::thread::sleep(ms(20));
        (1..=1_000_000u64).sum::<u64>()
    })
    .await
    .unwrap();
    println!("阻塞任务结果: {sum}");

    step("10. JoinSet：管理一组任务，按完成顺序收结果");
    let mut set = tokio::task::JoinSet::new();
    for (name, d) in [("c", 45), ("a", 15), ("b", 30)] {
        set.spawn(async move {
            sleep(ms(d)).await;
            name
        });
    }
    let mut order = Vec::new();
    while let Some(r) = set.join_next().await {
        order.push(r.unwrap());
    }
    println!("完成顺序: {order:?}  ← 按完成时间，而不是提交顺序");

    step("11. 共享状态：Arc<tokio::sync::Mutex<T>>（跨 await 持锁时用）");
    let counter = std::sync::Arc::new(tokio::sync::Mutex::new(0u32));
    let mut hs = Vec::new();
    for _ in 0..10 {
        let c = counter.clone();
        hs.push(tokio::spawn(async move {
            let mut g = c.lock().await;
            *g += 1;
        }));
    }
    for h in hs {
        h.await.unwrap();
    }
    println!("10 个任务各加 1，结果 = {}", *counter.lock().await);
    println!("（不跨 .await 持锁时，用 std::sync::Mutex 更快；这是 tokio 官方建议）");
}
