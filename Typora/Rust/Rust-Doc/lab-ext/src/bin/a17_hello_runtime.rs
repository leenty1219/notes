//! # a17 · 运行时入门：`#[tokio::main]` 到底展开成了什么
//!
//! 运行：`cargo run -p lab-ext --bin a17_hello_runtime`
//!
//! 观察什么：
//! - `async fn` 被调用时只得到一个“惰性的 Future”，不 `.await`（或交给运行时）就什么都不会发生；
//! - `main` 不能是 `async`（E0752），所以必须有人创建运行时并 `block_on`；
//! - `#[tokio::main]` 只是语法糖：展开后就是 `Builder::new_multi_thread().enable_all().build().block_on(...)`；
//! - `current_thread` 运行时只有一个线程，所有任务轮流在这个线程上跑；
//!   `multi_thread` 运行时有若干 worker 线程，任务可能在不同线程间被偷来偷去；
//! - 一个运行时里 `spawn` 出的任务，用的是运行时的线程，而不是调用者的线程。
//!
//! 试着改改：
//! 1. 把 `main` 前面加上 `async`，不写宏，观察编译错误 `E0752: main function is not allowed to be async`；
//! 2. 在 `lazy_future_demo` 里删掉 `.await`，观察编译器警告 `unused implementer of Future that must be used`
//!    以及 "不会打印任何东西" 的运行结果；
//! 3. 把 `worker_threads(3)` 改成 `1`，观察多线程运行时里线程名的变化；
//! 4. 在 `current_thread` 的演示里把 `tokio::time::sleep` 换成 `std::thread::sleep`，
//!    观察三个任务不再“同时”进行，总耗时从 ~100ms 变成 ~300ms（详见 a17_blocking）；
//! 5. 把 `enable_all()` 删掉再运行：`sleep` 会 panic，提示 time driver 未启用。

use std::thread;
use std::time::{Duration, Instant};
use tokio::runtime::Builder;

/// 一个最普通的 async fn。
/// 编译器把它变成：`fn greet(name: &str) -> impl Future<Output = String>`，
/// 函数体里的代码在被轮询（poll）之前一行都不会执行。
async fn greet(name: &str) -> String {
    println!("    （greet 的函数体开始执行了，name = {name}）");
    tokio::time::sleep(Duration::from_millis(10)).await;
    format!("你好，{name}！")
}

/// [1] 惰性：调用 async fn 不会执行函数体。
async fn lazy_future_demo() {
    println!("[1] 惰性演示：先创建 future，但还没有 .await");
    let fut = greet("Rust"); // 此刻不会打印任何“greet 的函数体开始”
    println!(
        "    future 已创建，类型占用 {} 字节",
        std::mem::size_of_val(&fut)
    );
    println!("    现在 .await：");
    let s = fut.await; // 到这里才真正开始执行
    println!("    得到：{s}");
}

/// 线程名辅助函数：current_thread 运行时里，任务就跑在调用 block_on 的线程上。
fn tname() -> String {
    thread::current().name().unwrap_or("<无名>").to_string()
}

/// 这就是 `#[tokio::main]` 展开出来的东西（简化版）：
///
/// ```ignore
/// #[tokio::main]
/// async fn main() { body }
/// // ==>
/// fn main() {
///     tokio::runtime::Builder::new_multi_thread()
///         .enable_all()
///         .build()
///         .unwrap()
///         .block_on(async { body })
/// }
/// ```
fn main() {
    println!("主线程名：{}", tname());

    // ---- [A] 手动创建 current_thread 运行时 ----
    println!("\n===== A. current_thread 运行时（单线程）=====");
    let rt = Builder::new_current_thread()
        .enable_all() // 同时打开 IO 驱动和时间驱动；缺了它 sleep 会 panic
        .build()
        .expect("创建运行时失败");

    // block_on：让“当前线程”一直驱动这个 future，直到它完成。
    rt.block_on(async {
        lazy_future_demo().await;

        println!("[2] 三个任务并发 sleep 100ms（同一个线程）");
        let start = Instant::now();
        let mut handles = Vec::new();
        for i in 1..=3 {
            // spawn：把 future 交给运行时当作独立任务。立即返回 JoinHandle。
            handles.push(tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(100)).await;
                // current_thread 下，任务跑在 block_on 所在线程（也就是 main 线程）
                (i, tname())
            }));
        }
        for h in handles {
            let (i, t) = h.await.unwrap();
            println!("    任务 {i} 完成，所在线程：{t}");
        }
        let ms = start.elapsed().as_millis();
        // 100ms 级别的 sleep 并发进行：总耗时接近 100ms，远小于 300ms
        println!("    总耗时 < 250ms ? {}", ms < 250);
    });

    // ---- [B] 手动创建 multi_thread 运行时 ----
    println!("\n===== B. multi_thread 运行时（工作窃取）=====");
    let rt = Builder::new_multi_thread()
        .worker_threads(3) // 默认 = CPU 核数
        .thread_name("my-worker") // 给 worker 线程起名，调试/日志里很有用
        .enable_all()
        .build()
        .expect("创建运行时失败");

    let names = rt.block_on(async {
        println!("[3] block_on 里的代码跑在：{}", tname()); // 仍是调用者线程（main）
        let mut hs = Vec::new();
        for i in 0..4 {
            hs.push(tokio::spawn(async move {
                // spawn 出的任务跑在 worker 线程上
                // 线程名是 my-worker，但具体是哪个 worker 不确定（所以不逐个打印）
                tokio::time::sleep(Duration::from_millis(20)).await;
                (i, tname())
            }));
        }
        let mut v = Vec::new();
        for h in hs {
            v.push(h.await.unwrap());
        }
        v
    });
    println!(
        "[4] spawn 出的任务是否都在 my-worker 线程上？ {}",
        names.iter().all(|(_, n)| n == "my-worker")
    );

    // ---- [C] 不阻塞调用者：Runtime::spawn + 同步世界里等结果 ----
    println!("\n===== C. 在同步代码里使用运行时 =====");
    // 运行时对象可以保存起来反复使用；非 async 的代码用 block_on 进入 async 世界。
    let n = rt.block_on(async { 6 * 7 });
    println!("[5] block_on 返回值：{n}");
    // 也可以不进入 block_on 就 spawn（运行时的 worker 会去跑它）
    let h = rt.spawn(async { "来自 rt.spawn 的结果" });
    println!("[6] {}", rt.block_on(h).unwrap());

    // 运行时 drop 时：未完成的任务被取消，worker 线程被关闭。
    drop(rt);
    println!("\n运行时已关闭，结束。");
}
