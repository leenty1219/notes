//! # a17 · Stream：异步世界的 Iterator（futures 0.3 的 StreamExt）
//!
//! 运行：`cargo run -p lab-ext --bin a17_streams`
//!
//! 记忆口诀：`Iterator::next()` 返回 `Option<Item>`；`Stream::poll_next()` 返回 `Poll<Option<Item>>`。
//! 平时用的是 `StreamExt::next().await`，要 `use futures::StreamExt;` 才有这个方法（Ext = extension trait）。
//!
//! 观察什么：
//! - [1] 从迭代器造 Stream，用 `while let Some(x) = s.next().await` 消费；
//! - [2] 适配器：`map / filter / then / take / enumerate / chain / zip / fold / collect`；
//!   注意 `map` 的闭包是同步的，`then` 的闭包返回 future（异步版 map）；
//! - [3] 并发：`buffered(n)`（保持顺序）、`buffer_unordered(n)`（谁先完成先出）、
//!   `for_each_concurrent(n, f)`；这是“同时最多 n 个请求”的最常见写法；
//! - [4] `FuturesUnordered`：一个可以动态往里 push future 的“完成顺序 Stream”；
//! - [5] 把 mpsc 的 `Receiver` 变成 Stream（`stream::unfold`），以及“不是 Unpin”时需要 `pin!`；
//! - [6] 合并两个 Stream：`stream::select`，以及 `tokio::select!` 手写版；
//! - [7] 手写“逐项超时”和“限速（throttle）”。
//!
//! 试着改改：
//! 1. 去掉文件开头的 `use futures::StreamExt;`，观察 E0599
//!    `no method named next found ... items from traits can only be used if the trait is in scope`；
//! 2. 在 [5] 里去掉 `pin!`，直接对 `unfold` 得到的流调用 `.next()`，观察 E0277 `cannot be unpinned`；
//! 3. 把 [3] 里的 `buffer_unordered(3)` 换成 `buffered(3)`，观察结果顺序变成输入顺序；
//! 4. 把 `buffer_unordered(3)` 换成 `buffer_unordered(1)`，观察总耗时从 ~140ms 变成 ~390ms；
//! 5. 在 [2] 里把 `.then(...)` 换成 `.map(...)` 并在闭包里写 `.await`，观察 E0728。

use futures::stream::{self, FuturesUnordered, Stream, StreamExt, TryStreamExt};
use std::pin::pin;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use tokio::time::sleep;

/// 返回 `impl Stream`：像返回 `impl Iterator` 一样。
fn countdown(from: u32) -> impl Stream<Item = u32> {
    stream::iter((1..=from).rev())
}

/// 模拟一次耗时 `ms` 毫秒的“网络请求”。
async fn fake_request(id: u32, ms: u64) -> (u32, u64) {
    sleep(Duration::from_millis(ms)).await;
    (id, ms)
}

/// 把 mpsc::Receiver 变成 Stream（tokio-stream 里的 ReceiverStream 就是这么做的）。
fn rx_to_stream<T>(rx: mpsc::Receiver<T>) -> impl Stream<Item = T> {
    stream::unfold(rx, |mut rx| async move {
        // 返回 Some((产出的元素, 下一轮的状态)) 或 None（结束）
        rx.recv().await.map(|v| (v, rx))
    })
}

#[tokio::main]
async fn main() {
    // ---------- [1] 基本消费 ----------
    println!("[1] stream::iter + while let Some(..) = s.next().await");
    let mut s = stream::iter(vec![10, 20, 30]);
    while let Some(v) = s.next().await {
        println!("    得到 {v}");
    }
    print!("    返回 impl Stream 的函数：");
    let mut c = pin!(countdown(3)); // 对不确定是否 Unpin 的 impl Stream，先 pin! 再 next
    while let Some(v) = c.next().await {
        print!("{v} ");
    }
    println!();

    // ---------- [2] 适配器 ----------
    println!("[2] 适配器（和 Iterator 很像）");
    let v: Vec<u32> = stream::iter(1..=10)
        .filter(|n| std::future::ready(n % 2 == 0)) // filter 的闭包返回 future，所以要 ready(..) 或 async 块
        .map(|n| n * n) // map：同步闭包
        .take(3)
        .collect()
        .await;
    println!("    偶数的平方，取前 3 个：{v:?}");

    let v: Vec<String> = stream::iter(["a", "b", "c"])
        .enumerate()
        .then(|(i, s)| async move {
            sleep(Duration::from_millis(5)).await; // then：异步版的 map
            format!("{i}:{s}")
        })
        .collect()
        .await;
    println!("    enumerate + then：{v:?}");

    let sum = stream::iter(1..=5)
        .fold(0, |acc, x| async move { acc + x })
        .await;
    println!("    fold 求和：{sum}");

    let chained: Vec<i32> = stream::iter([1, 2])
        .chain(stream::iter([3, 4]))
        .collect()
        .await;
    println!("    chain：{chained:?}");
    let zipped: Vec<(i32, char)> = stream::iter([1, 2, 3])
        .zip(stream::iter(['x', 'y']))
        .collect()
        .await;
    println!("    zip（以较短的为准）：{zipped:?}");

    // try_ 系列：遇到 Err 就停
    let r: Result<Vec<i32>, String> = stream::iter([Ok(1), Ok(2), Err("坏了".to_string()), Ok(4)])
        .try_collect::<Vec<i32>>() // TryStreamExt：元素是 Result 的流专用
        .await;
    println!("    try_collect：{r:?}");

    // ---------- [3] 并发：buffered / buffer_unordered / for_each_concurrent ----------
    println!("[3] 并发处理一批请求（同时最多 3 个）");
    // 时长选得错开（各完成时刻相差 >= 10ms），这样完成顺序在繁忙的机器上也稳定
    let jobs = [(1u32, 120u64), (2, 40), (3, 80), (4, 20), (5, 80), (6, 50)];

    let t0 = Instant::now();
    let unordered: Vec<(u32, u64)> = stream::iter(jobs)
        .map(|(id, ms)| fake_request(id, ms)) // 注意：map 只“创建” future，还没运行
        .buffer_unordered(3) // 同时最多 3 个在跑，谁先完成谁先出来
        .collect()
        .await;
    println!(
        "    buffer_unordered(3) 完成顺序：{:?}",
        unordered.iter().map(|x| x.0).collect::<Vec<_>>()
    );
    println!(
        "    耗时 < 6 个请求串行之和(390ms)：{}",
        t0.elapsed() < Duration::from_millis(300)
    );

    let ordered: Vec<(u32, u64)> = stream::iter(jobs)
        .map(|(id, ms)| fake_request(id, ms))
        .buffered(3)
        .collect()
        .await;
    println!(
        "    buffered(3) 结果顺序：{:?}（总是输入顺序）",
        ordered.iter().map(|x| x.0).collect::<Vec<_>>()
    );

    // for_each_concurrent：不关心返回值，只做事
    let done = std::sync::Mutex::new(Vec::new());
    stream::iter(jobs)
        .for_each_concurrent(3, |(id, ms)| {
            let done = &done;
            async move {
                sleep(Duration::from_millis(ms)).await;
                done.lock().unwrap().push(id); // 锁不跨 await
            }
        })
        .await;
    let mut done = done.into_inner().unwrap();
    done.sort(); // 完成顺序不稳定，排序后再打印
    println!("    for_each_concurrent 处理了：{done:?}");

    // ---------- [4] FuturesUnordered ----------
    println!("[4] FuturesUnordered：动态地往里加 future，按完成顺序取");
    let mut fu = FuturesUnordered::new();
    fu.push(fake_request(1, 50));
    fu.push(fake_request(2, 10));
    fu.push(fake_request(3, 30));
    let mut order = Vec::new();
    while let Some((id, _)) = fu.next().await {
        order.push(id);
        if id == 2 {
            // 运行中途再加一个新的（比如处理完一个结果后发现还要追加请求）
            fu.push(fake_request(4, 5));
        }
    }
    println!("    完成顺序：{order:?}");

    // ---------- [5] 通道 -> Stream ----------
    println!("[5] Receiver 变成 Stream");
    let (tx, rx) = mpsc::channel::<u32>(4);
    tokio::spawn(async move {
        for i in 1..=4 {
            tx.send(i * 100).await.unwrap();
            sleep(Duration::from_millis(5)).await;
        }
    });
    // unfold 返回的 Stream 内部持有 async 块的 future，不是 Unpin：必须 pin! 之后才能调用 next()
    let mut stream = pin!(rx_to_stream(rx));
    while let Some(v) = stream.next().await {
        println!("    收到 {v}");
    }

    // ---------- [6] 合并两个 Stream ----------
    println!("[6] 合并多个 Stream");
    let a = stream::iter([1, 3, 5]).then(|n| async move {
        sleep(Duration::from_millis(30)).await;
        n
    });
    let b = stream::iter([2, 4, 6]).then(|n| async move {
        sleep(Duration::from_millis(30)).await;
        n
    });
    // stream::select：只要任一边有新元素就产出（公平轮询），两边都结束才结束
    let mut merged: Vec<i32> = stream::select(a, b).collect().await;
    merged.sort(); // 两个流同时就绪，交错顺序依赖轮询顺序；排序保证输出稳定
    println!("    stream::select 合并后（排序）：{merged:?}");

    // 手写：tokio::select! + 两个 next()
    let mut a = pin!(stream::iter(["a1", "a2"]).then(|s| async move {
        sleep(Duration::from_millis(30)).await;
        s
    }));
    let mut b = pin!(stream::iter(["b1"]).then(|s| async move {
        sleep(Duration::from_millis(100)).await;
        s
    }));
    let (mut a_done, mut b_done) = (false, false);
    let mut order = Vec::new();
    while !(a_done && b_done) {
        tokio::select! {
            x = a.next(), if !a_done => match x { Some(x) => order.push(x), None => a_done = true },
            x = b.next(), if !b_done => match x { Some(x) => order.push(x), None => b_done = true },
        }
    }
    println!("    select! 手写合并：{order:?}（a1@30ms, a2@60ms, b1@100ms）");

    // ---------- [7] 逐项超时 & 限速 ----------
    println!("[7] 逐项超时：两项之间等太久就放弃");
    let slow = stream::iter([1, 2, 3]).then(|n| async move {
        sleep(Duration::from_millis(if n == 3 { 200 } else { 10 })).await;
        n
    });
    let mut slow = pin!(slow);
    loop {
        match tokio::time::timeout(Duration::from_millis(60), slow.next()).await {
            Ok(Some(n)) => println!("    收到 {n}"),
            Ok(None) => {
                println!("    流正常结束");
                break;
            }
            Err(_) => {
                println!("    60ms 内没有下一项，放弃");
                break;
            }
        }
    }

    println!("    限速：每项至少间隔 25ms");
    let t0 = Instant::now();
    let mut interval = tokio::time::interval(Duration::from_millis(25));
    let mut fast = pin!(stream::iter(1..=4));
    let mut stamps = Vec::new();
    while let Some(n) = fast.next().await {
        interval.tick().await; // 每取一项前先等一个节拍
        stamps.push(n);
    }
    println!(
        "    取了 {stamps:?}，耗时 >= 75ms：{}",
        t0.elapsed() >= Duration::from_millis(75)
    );

    println!("完成。");
}
