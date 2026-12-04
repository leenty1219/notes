//! # a17 · 官方书里的 `trpl` 到底是什么？用 tokio + futures 手写一遍
//!
//! 运行：`cargo run -p lab-ext --bin a17_trpl_equiv`
//!
//! 官方书第 17 章用了一个教学专用的 crate `trpl`，它只是一层很薄的包装：
//!
//! | trpl 里的名字          | 真身                                                       |
//! |------------------------|------------------------------------------------------------|
//! | `trpl::block_on`       | `tokio::runtime::Runtime::block_on`                        |
//! | `trpl::spawn_task`     | `tokio::spawn`                                             |
//! | `trpl::sleep`          | `tokio::time::sleep`                                       |
//! | `trpl::channel()`      | `tokio::sync::mpsc::unbounded_channel()`                   |
//! | `trpl::join!`/`join`   | `futures::join!` / `futures::future::join`                 |
//! | `trpl::join3`          | `futures::future::join3`                                   |
//! | `trpl::join_all`       | `futures::future::join_all`                                |
//! | `trpl::select` + `Either` | `futures::future::select`（要求 Unpin）+ `Either`       |
//! | `trpl::yield_now`      | `tokio::task::yield_now`                                   |
//! | `trpl::timeout`        | `tokio::time::timeout`                                     |
//! | `trpl::stream_from_iter` | `tokio_stream::iter`（本 demo 用等价的 `futures::stream::iter`）|
//! | `trpl::StreamExt`      | `futures::StreamExt`（trpl 另外混入了 tokio_stream 的方法） |
//!
//! 本程序在一个叫 `trpl` 的小模块里把这些函数全部“重新实现”一遍，
//! 然后用和官方书几乎一模一样的写法调用它们。
//! 为了不碰网络，书里的 `trpl::get(url)` 被换成“带延时的模拟抓取”。
//!
//! 观察什么：
//! - 每一节 `[n]` 对应书里的一个例子；
//! - 带 sleep 的并发例子，输出顺序由 sleep 时长决定，因此是稳定的；
//! - `select` 返回 `Either::Left/Right`，输家 future 被直接丢弃（= 取消）。
//!
//! 试着改改：
//! 1. 把 `trpl::select(fast, slow)` 里的 `Box::pin` 换成直接传 future，
//!    观察 `E0277: ... cannot be unpinned`（因为 `futures::future::select` 需要 `Unpin`）；
//! 2. 把 `trpl::join_all` 里的 `Vec<Pin<Box<dyn Future>>>` 换成 `Vec<Box<dyn Future>>`，
//!    观察和官方书一模一样的 E0277（`dyn Future<Output = ()>` cannot be unpinned）；
//! 3. 把 `channel` 示例里 `drop(tx)` 删掉，观察接收循环永远不会结束（程序卡住，Ctrl+C）；
//! 4. 把 `timeout` 的 50ms 改成 500ms，观察 `Err(Elapsed)` 变成 `Ok(...)`；
//! 5. 把 `spawn_task` 的 `async move` 里引用外部局部变量而不 move，观察 E0373 / `'static` 错误。

/// 迷你 trpl：和官方 `trpl` crate 的接口形状相同，实现全部来自 tokio / futures。
mod trpl {
    use std::pin::Pin;
    use std::time::Duration;

    pub use futures::future::Either;
    pub use futures::future::{join, join_all, join3};
    pub use tokio::task::{JoinHandle, yield_now};
    pub use tokio::time::{sleep, timeout};

    /// trpl::block_on：每次都新建一个运行时，然后阻塞当前线程直到 future 完成。
    pub fn block_on<F: Future>(future: F) -> F::Output {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(future)
    }

    /// trpl::spawn_task：tokio::spawn 的改名。
    pub fn spawn_task<F>(future: F) -> JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        tokio::spawn(future)
    }

    /// trpl::channel：无界 mpsc。官方把 Sender::send 保持同步，Receiver 暴露 async recv。
    pub fn channel<T>() -> (
        tokio::sync::mpsc::UnboundedSender<T>,
        tokio::sync::mpsc::UnboundedReceiver<T>,
    ) {
        tokio::sync::mpsc::unbounded_channel()
    }

    /// trpl::select：futures::future::select 要求两个 future 都是 Unpin，
    /// trpl 在内部用 pin! 帮你固定住，并把结果换成更直观的 Either<A::Output, B::Output>。
    pub async fn select<A, B>(a: A, b: B) -> Either<A::Output, B::Output>
    where
        A: Future,
        B: Future,
    {
        let a = std::pin::pin!(a);
        let b = std::pin::pin!(b);
        match futures::future::select(a, b).await {
            Either::Left((a_out, _unfinished_b)) => Either::Left(a_out),
            Either::Right((b_out, _unfinished_a)) => Either::Right(b_out),
        }
    }

    /// trpl::stream_from_iter：把迭代器变成 Stream（官方用 tokio_stream::iter）。
    pub fn stream_from_iter<I: IntoIterator>(iter: I) -> impl futures::Stream<Item = I::Item> {
        futures::stream::iter(iter)
    }

    /// 为了演示 `Vec<Pin<Box<dyn Future>>>` 这个书里 17.5 的类型别名。
    pub type BoxedUnit = Pin<Box<dyn Future<Output = ()>>>;

    /// 模拟 trpl::get + 解析 <title>：不联网，用一个 sleep 代替网络延迟。
    pub async fn fake_get(url: &str, latency_ms: u64) -> String {
        sleep(Duration::from_millis(latency_ms)).await;
        format!("<html><title>{url} 的标题</title></html>")
    }
}

use futures::StreamExt as _; // 引入 StreamExt 的方法（next/map/filter/...）
use std::time::{Duration, Instant};
use trpl::Either;

/// 对应书 17-1：page_title（把网络换成模拟）。返回 (url, 标题)。
async fn page_title(url: &str, latency_ms: u64) -> (&str, Option<String>) {
    let text = trpl::fake_get(url, latency_ms).await;
    let title = text
        .split("<title>")
        .nth(1)
        .and_then(|rest| rest.split("</title>").next())
        .map(str::to_string);
    (url, title)
}

fn main() {
    // 对应 17.1：用 trpl::block_on 驱动一个 async 块
    trpl::block_on(async {
        // ---------- [1] 一个 page_title ----------
        println!("[1] 单个 page_title");
        let (url, title) = page_title("https://example.invalid/a", 20).await;
        println!("    {url} -> {title:?}");

        // ---------- [2] select / Either：竞速两个“URL” ----------
        println!("[2] select 竞速：谁先完成谁赢，输家被丢弃");
        let fut_slow = page_title("slow.example", 120);
        let fut_fast = page_title("fast.example", 30);
        let (url, title) = match trpl::select(fut_slow, fut_fast).await {
            Either::Left(left) => left,
            Either::Right(right) => right,
        };
        println!("    {url} 先返回，标题 = {title:?}");

        // ---------- [3] spawn_task + JoinHandle ----------
        println!("[3] spawn_task：任务立刻开始在后台运行");
        let handle = trpl::spawn_task(async {
            for i in 1..4 {
                println!("    子任务：第 {i} 次");
                trpl::sleep(Duration::from_millis(10)).await;
            }
            "子任务的返回值"
        });
        for i in 1..3 {
            println!("    主任务：第 {i} 次");
            trpl::sleep(Duration::from_millis(15)).await;
        }
        // 等子任务结束（否则 block_on 返回时运行时会被丢掉，任务被取消）
        println!("    handle.await = {:?}", handle.await.unwrap());

        // ---------- [4] channel：两个任务之间传消息 ----------
        println!("[4] channel + join + async move");
        let (tx, mut rx) = trpl::channel();
        let tx1 = tx.clone();
        let tx1_fut = async move {
            for s in ["hi", "from", "the", "future"] {
                tx1.send(s.to_string()).unwrap();
                trpl::sleep(Duration::from_millis(20)).await;
            }
        };
        let tx_fut = async move {
            // 先睡 10ms，让两个发送者错开，输出顺序才稳定
            trpl::sleep(Duration::from_millis(10)).await;
            for s in ["more", "messages", "for", "you"] {
                tx.send(s.to_string()).unwrap();
                trpl::sleep(Duration::from_millis(20)).await;
            }
        };
        let rx_fut = async {
            // tx1、tx 都在上面的 async move 块里，两个块结束时发送端被 drop，
            // recv 才会返回 None，循环才会结束。
            while let Some(v) = rx.recv().await {
                println!("    收到 '{v}'");
            }
        };
        // join3：三个 future 在“同一个任务里”被轮流轮询（并发，但不是并行）
        trpl::join3(tx1_fut, tx_fut, rx_fut).await;

        // ---------- [5] join! 宏 ----------
        println!("[5] join! 宏 vs join 函数");
        let ((), ()) = futures::join!(trpl::sleep(Duration::from_millis(10)), async {
            println!("    join! 的第二个分支");
        });
        let (a, b) = trpl::join(async { 1 }, async { 2 }).await;
        println!("    join 的结果：({a}, {b})");

        // ---------- [6] join_all 与 Pin<Box<dyn Future>> ----------
        println!("[6] join_all：数量在运行时才知道的 future");
        let futs: Vec<trpl::BoxedUnit> = vec![
            Box::pin(async {
                trpl::sleep(Duration::from_millis(30)).await;
                println!("    第 0 个（30ms）");
            }),
            Box::pin(async {
                trpl::sleep(Duration::from_millis(10)).await;
                println!("    第 1 个（10ms）");
            }),
            Box::pin(async {
                trpl::sleep(Duration::from_millis(20)).await;
                println!("    第 2 个（20ms）");
            }),
        ];
        trpl::join_all(futs).await;

        // 同类型的 future（比如同一个 async fn 的多次调用）不需要 Box，
        // 因为它们是同一个类型。
        let results = trpl::join_all((1..=3u64).map(|i| async move {
            trpl::sleep(Duration::from_millis(40 - i * 10)).await;
            i * 100
        }))
        .await;
        // join_all 的结果顺序 = 输入顺序，和完成顺序无关
        println!("    join_all 结果（保持输入顺序）：{results:?}");

        // ---------- [7] yield_now ----------
        println!("[7] yield_now：主动让出");
        let t0 = Instant::now();
        let a = async {
            for i in 0..3 {
                println!("    a-{i}");
                trpl::yield_now().await; // 没有这行，a 会一口气跑完，b 才有机会
            }
        };
        let b = async {
            for i in 0..3 {
                println!("    b-{i}");
                trpl::yield_now().await;
            }
        };
        futures::join!(a, b); // 交替输出 a-0 b-0 a-1 b-1 ...
        println!(
            "    耗时 < 50ms ? {}（yield 不会真的睡眠）",
            t0.elapsed() < Duration::from_millis(50)
        );

        // ---------- [8] timeout ----------
        println!("[8] timeout");
        let slow = async {
            trpl::sleep(Duration::from_millis(200)).await;
            "慢操作的结果"
        };
        match trpl::timeout(Duration::from_millis(50), slow).await {
            Ok(v) => println!("    成功：{v}"),
            Err(e) => println!("    超时：{e}（slow 被丢弃，里面剩下的 sleep 不会继续）"),
        }
        let quick = async {
            trpl::sleep(Duration::from_millis(5)).await;
            "快操作的结果"
        };
        println!(
            "    {:?}",
            trpl::timeout(Duration::from_millis(50), quick).await
        );

        // ---------- [9] stream_from_iter ----------
        println!("[9] stream_from_iter + StreamExt::next");
        let values = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        let iter = values.iter().map(|n| n * 2);
        let mut stream = trpl::stream_from_iter(iter);
        // 没有 `use futures::StreamExt` 就没有 next 方法：E0599，提示 trait 不在作用域
        while let Some(value) = stream.next().await {
            print!("{value} ");
        }
        println!();

        // ---------- [10] 手写 throttle / 逐项超时 ----------
        println!("[10] 手写 throttle：相邻两项之间至少间隔 30ms");
        let t0 = Instant::now();
        let throttled = trpl::stream_from_iter(1..=4).then(|n| async move {
            trpl::sleep(Duration::from_millis(30)).await;
            n
        });
        let collected: Vec<i32> = throttled.collect().await;
        println!(
            "    {collected:?}，耗时 >= 120ms ? {}",
            t0.elapsed() >= Duration::from_millis(120)
        );

        println!("[11] 手写“每项带超时”的消费循环（Stream 的 timeout 效果）");
        let (tx, mut rx) = trpl::channel::<u32>();
        trpl::spawn_task(async move {
            tx.send(1).unwrap();
            trpl::sleep(Duration::from_millis(30)).await;
            tx.send(2).unwrap();
            trpl::sleep(Duration::from_millis(300)).await; // 第三条太慢
            tx.send(3).unwrap();
        });
        loop {
            match trpl::timeout(Duration::from_millis(100), rx.recv()).await {
                Ok(Some(v)) => println!("    收到 {v}"),
                Ok(None) => {
                    println!("    通道关闭");
                    break;
                }
                Err(_) => {
                    println!("    100ms 内没有新消息，放弃等待");
                    break;
                }
            }
        }
    });
    println!("全部完成。");
}
