//! # c16_barrier：Barrier 屏障
//!
//! 运行：`cargo run -p lab --bin c16_barrier`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「Barrier：大家都到齐再继续」
//!
//! ## 观察什么
//! - `Barrier::new(n)`：`n` 个线程都调用了 `wait()` 才会一起放行；先到的线程在这里阻塞。
//! - 屏障可以**重复使用**（每一轮都能再来一遍）：适合「分阶段」的并行计算（阶段 1 全算完才能进阶段 2）。
//! - 每轮恰好有一个线程的 `wait()` 返回的 `BarrierWaitResult::is_leader()` 为 true，可以让它做汇总。
//! - 线程数少于 `n` → 永远凑不齐，全体卡死（步骤 4 只用文字说明，不真的卡）。
//!
//! ## 试着改改
//! 1. 步骤 1：把 `Barrier::new(3)` 改成 `Barrier::new(4)` 但只开 3 个线程 → 程序永远卡住（凑不齐 4 个）。
//! 2. 步骤 2：把 `ROUNDS` 改成 5，看每一轮仍然恰好一个 leader。
//! 3. 步骤 3：把 `barrier.wait()` 注释掉，观察「阶段 2 的数据里混进了阶段 1 还没算完的数据」。
//! 4. 想想：Barrier 和 `thread::scope` 的「自动 join」有什么区别？（scope 是等线程**结束**；Barrier 是等线程**走到某一点**，之后线程还继续跑。）

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex};
use std::thread;
use std::time::Duration;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

fn main() {
    step(1, "三个线程：阶段 1 全部完成之后才开始阶段 2");
    let barrier = Arc::new(Barrier::new(3));
    let log = Arc::new(Mutex::new(Vec::<(u32, usize)>::new())); // (阶段, 线程号)
    let handles: Vec<_> = (0..3usize)
        .map(|id| {
            let (barrier, log) = (Arc::clone(&barrier), Arc::clone(&log));
            thread::spawn(move || {
                // 阶段 1：各线程耗时不同
                thread::sleep(Duration::from_millis(30 * (3 - id) as u64));
                log.lock().unwrap().push((1, id));
                barrier.wait(); // ← 都到齐才放行
                // 阶段 2
                log.lock().unwrap().push((2, id));
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let log = log.lock().unwrap();
    let phases: Vec<u32> = log.iter().map(|(p, _)| *p).collect();
    println!("  日志里的阶段序列: {phases:?}");
    println!(
        "  所有阶段 1 都排在阶段 2 前面 ? {}",
        phases.windows(2).all(|w| w[0] <= w[1])
    );

    step(2, "重复使用 + is_leader：每一轮恰好一个 leader");
    const THREADS: usize = 4;
    const ROUNDS: usize = 3;
    let barrier = Arc::new(Barrier::new(THREADS));
    let leaders = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..THREADS)
        .map(|_| {
            let (barrier, leaders) = (Arc::clone(&barrier), Arc::clone(&leaders));
            thread::spawn(move || {
                for _ in 0..ROUNDS {
                    if barrier.wait().is_leader() {
                        leaders.fetch_add(1, Ordering::SeqCst);
                    }
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!(
        "  {ROUNDS} 轮里 leader 一共出现 {} 次（应当等于轮数）",
        leaders.load(Ordering::SeqCst)
    );

    step(3, "分阶段计算：每一轮用上一轮的结果");
    // 每个线程持有一个数；每轮：把自己的数 += 左邻居的数（用上一轮的值），需要屏障把「读」和「写」分开
    const N: usize = 4;
    let cells: Arc<Vec<AtomicUsize>> = Arc::new((1..=N).map(AtomicUsize::new).collect());
    let barrier = Arc::new(Barrier::new(N));
    let handles: Vec<_> = (0..N)
        .map(|i| {
            let (cells, barrier) = (Arc::clone(&cells), Arc::clone(&barrier));
            thread::spawn(move || {
                for _round in 0..2 {
                    let left = cells[(i + N - 1) % N].load(Ordering::SeqCst); // 读上一轮的值
                    barrier.wait(); // 所有人都读完了，才允许任何人写
                    cells[i].fetch_add(left, Ordering::SeqCst); // 写本轮的值
                    barrier.wait(); // 所有人都写完了，下一轮才能读
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let final_vals: Vec<usize> = cells.iter().map(|c| c.load(Ordering::SeqCst)).collect();
    println!("  初始 [1, 2, 3, 4] 经过 2 轮「加左邻居」后: {final_vals:?}");

    step(4, "注意：n 必须等于真正会调用 wait 的线程数");
    println!("  Barrier::new(3) 却只有 2 个线程 wait → 这 2 个线程永远等不到第 3 个（死锁）。");
    println!("  标准库没有「超时版」Barrier；需要超时请改用 Condvar::wait_timeout 自己写。");
}
