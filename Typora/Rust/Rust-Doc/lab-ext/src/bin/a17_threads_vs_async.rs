//! # a17 · 线程 vs 任务：同一份“等 IO”的活，1000 个线程 vs 1000 个 async 任务
//!
//! 运行：`cargo run --release -p lab-ext --bin a17_threads_vs_async`（debug 也能跑，release 数字更真实）
//!
//! 工作负载：模拟“I/O 密集”——每个工作单元什么都不算，只是等 100ms（像在等网络响应），然后累加一个计数器。
//!
//! 观察什么：
//! - [1] 1000 个 OS 线程：每个线程有自己的栈（默认 2MiB 虚拟地址空间）、内核调度结构，创建/销毁有成本；
//! - [2] 1000 个 tokio 任务：每个任务只是堆上一个几十~几百字节的状态机，创建便宜得多；
//! - [3] 再把规模放大 100 倍到 100_000 个任务：线程版根本不可能做到（会碰到系统线程数上限）；
//! - [4] 对 CPU 密集的活，任务并不比线程快——只有线程数 = 核数的并行才有用（此处用 `spawn_blocking`/线程对比）；
//! - 打印的毫秒数每次、每台机器都不同；真正稳定的是**数量级**：任务版远小于线程版的创建开销。
//!
//! 试着改改：
//! 1. 把 `N_THREADS` 从 1000 改成 10_000，观察线程创建失败（`Resource temporarily unavailable`）或明显变慢；
//! 2. 给线程版加 `std::thread::Builder::new().stack_size(64 * 1024)`，观察启动时间与内存的变化；
//! 3. 把 [3] 的 100_000 个任务改成 1_000_000，观察内存与时间（放心，它仍然能跑完）；
//! 4. 把 [4] 里的 CPU 工作量改成 0（只 sleep），观察两种做法的差距重新出现；
//! 5. 把运行时改成 `current_thread`，观察 [2] 的耗时几乎不变——并发≠并行，等 IO 的活一个线程就够了。

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

const N_THREADS: usize = 1000;
const N_TASKS: usize = 1000;
const N_BIG: usize = 100_000;
const WAIT: Duration = Duration::from_millis(100);

/// 纯 CPU 工作单元：对 5000 个整数各算一遍 3n+1（Collatz）步数再求和。返回值用来防止被优化掉。
fn cpu_work(unit: u64) -> u32 {
    (unit * 5000 + 1..=(unit + 1) * 5000)
        .map(|mut n| {
            let mut steps = 0u32;
            while n != 1 {
                n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
                steps += 1;
            }
            steps
        })
        .sum()
}

fn main() {
    // ---------- [1] 1000 个线程 ----------
    println!("[1] {N_THREADS} 个 OS 线程，各自“等 100ms”");
    let counter = Arc::new(AtomicUsize::new(0));
    let t0 = Instant::now();
    let handles: Vec<_> = (0..N_THREADS)
        .map(|_| {
            let c = counter.clone();
            thread::spawn(move || {
                thread::sleep(WAIT);
                c.fetch_add(1, Ordering::SeqCst);
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let thread_ms = t0.elapsed().as_millis();
    println!(
        "    完成数 = {}，耗时（因机器而异）≈ {thread_ms}ms",
        counter.load(Ordering::SeqCst)
    );

    // ---------- [2] 1000 个任务 ----------
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    println!(
        "[2] {N_TASKS} 个 tokio 任务，各自“等 100ms”（运行时只有 {} 个 worker 线程）",
        rt.metrics().num_workers()
    );
    let counter = Arc::new(AtomicUsize::new(0));
    let t0 = Instant::now();
    rt.block_on(async {
        let mut set = tokio::task::JoinSet::new();
        for _ in 0..N_TASKS {
            let c = counter.clone();
            set.spawn(async move {
                tokio::time::sleep(WAIT).await;
                c.fetch_add(1, Ordering::SeqCst);
            });
        }
        while set.join_next().await.is_some() {}
    });
    let task_ms = t0.elapsed().as_millis();
    println!(
        "    完成数 = {}，耗时（因机器而异）≈ {task_ms}ms",
        counter.load(Ordering::SeqCst)
    );
    println!(
        "    任务版的“额外开销”（耗时 - 100ms 的等待）通常比线程版小得多：任务版 {}ms，线程版 {}ms",
        task_ms.saturating_sub(100),
        thread_ms.saturating_sub(100)
    );

    // ---------- [3] 100_000 个任务 ----------
    println!("[3] {N_BIG} 个任务同时在等（线程版做不到这个量级）");
    let counter = Arc::new(AtomicUsize::new(0));
    let t0 = Instant::now();
    rt.block_on(async {
        let mut set = tokio::task::JoinSet::new();
        for _ in 0..N_BIG {
            let c = counter.clone();
            set.spawn(async move {
                tokio::time::sleep(Duration::from_millis(100)).await;
                c.fetch_add(1, Ordering::Relaxed);
            });
        }
        while set.join_next().await.is_some() {}
    });
    println!(
        "    完成数 = {}，耗时 < 5s：{}",
        counter.load(Ordering::SeqCst),
        t0.elapsed() < Duration::from_secs(5)
    );

    // ---------- [4] CPU 密集：任务不比线程快 ----------
    let cores = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    println!("[4] CPU 密集（本机并行度 = {cores}）：每个单元算 Collatz，共 64 个单元");
    let t0 = Instant::now();
    let total: u64 = (0..64u64).map(|i| cpu_work(i) as u64).sum(); // 单线程基线
    let single = t0.elapsed();
    println!("    单线程：总步数 = {total}");

    let t0 = Instant::now();
    let total2: u64 = thread::scope(|s| {
        let hs: Vec<_> = (0..cores as u64)
            .map(|k| {
                s.spawn(move || {
                    // 每个线程处理 i % cores == k 的那些单元
                    (0..64u64)
                        .filter(|i| i % cores as u64 == k)
                        .map(|i| cpu_work(i) as u64)
                        .sum::<u64>()
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).sum()
    });
    let par = t0.elapsed();
    println!(
        "    {cores} 个线程分片：总步数 = {total2}（和基线一致：{}）",
        total == total2
    );

    // 任务版：把 64 个 CPU 活丢给 tokio::spawn（它们在 worker 上并行执行，因为每个 worker 是一个 OS 线程）
    let t0 = Instant::now();
    let total3: u64 = rt.block_on(async {
        let mut set = tokio::task::JoinSet::new();
        for i in 0..64u64 {
            set.spawn(async move { cpu_work(i) as u64 });
        }
        let mut sum = 0;
        while let Some(r) = set.join_next().await {
            sum += r.unwrap();
        }
        sum
    });
    let tasks = t0.elapsed();
    println!(
        "    tokio 任务版：总步数 = {total3}（一致：{}）",
        total == total3
    );
    println!(
        "    （这些活没有 await，本质是占着 worker 线程做并行；写 CPU 并行用 rayon / 线程 / spawn_blocking 更直白）"
    );
    // 具体数值因机器而异（release/debug 差别也很大），这里只打印，不做断言
    println!("    耗时：单线程 {single:?}，{cores} 个线程 {par:?}，tokio 任务 {tasks:?}");
    println!("    结论：等待型 -> async 任务；计算型 -> 线程数 ≈ 核数，async 并不能让 CPU 变快。");
}
