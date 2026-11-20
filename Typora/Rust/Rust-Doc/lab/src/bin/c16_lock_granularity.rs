//! # c16_lock_granularity：锁的粒度——别拿着锁干慢活
//!
//! 运行：`cargo run -p lab --bin c16_lock_granularity`
//! （步骤 3 的耗时对比在 `--release` 下更有代表性）
//!
//! 对应文档：`docs/ch16-concurrency.md` →「锁的粒度与争用」
//!
//! ## 观察什么
//! - 锁保护的是**数据**，不是**时间**：持锁期间别的线程全在排队，所以临界区越短越好。
//! - 慢操作（IO、sleep、网络、大计算）放到锁外面：先在锁里把需要的数据取出来（`clone` / `mem::take`），释放锁，再慢慢算。
//! - 最小化争用的终极办法是「少用共享」：每个线程先在本地累加，最后一次性合并（步骤 3）。
//! - 守卫是临时值时，要留意它的**存活范围**：`match` / `if let` 的条件表达式里产生的临时守卫，
//!   可能活到整个 `match` 结束（步骤 4）。edition 2024 对 `if let` 的规则有变化。
//!
//! ## 试着改改
//! 1. 步骤 1：把「好的写法」里的 `drop(guard)` 删掉（即拿着锁睡觉），耗时立刻变成串行。
//! 2. 步骤 3：把 `THREADS` 改成 1，观察全局锁版本的开销（无争用时锁本身很便宜）。
//! 3. 步骤 4：把 `if let ... else` 换成 `match`，看看 else 分支里的 `try_lock` 结果有没有变化。
//! 4. 步骤 3：把「分片」的 `SHARDS` 改成 1，它就退化成全局锁；改成 16 看看。

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 假装的「慢活」：处理一个任务要 20ms
fn slow_work(x: u32) -> u32 {
    thread::sleep(Duration::from_millis(20));
    x * 2
}

fn main() {
    step(1, "拿着锁干慢活 vs 取出数据再干");
    let queue = Arc::new(Mutex::new(vec![1u32, 2, 3, 4]));
    let t = Instant::now();
    let hs: Vec<_> = (0..4)
        .map(|_| {
            let queue = Arc::clone(&queue);
            thread::spawn(move || {
                let guard = queue.lock().unwrap();
                let x = guard[0];
                slow_work(x); // ✗ 持锁期间干慢活：其他线程全在排队
                drop(guard);
            })
        })
        .collect();
    hs.into_iter().for_each(|h| h.join().unwrap());
    let bad = t.elapsed();

    let t = Instant::now();
    let hs: Vec<_> = (0..4)
        .map(|_| {
            let queue = Arc::clone(&queue);
            thread::spawn(move || {
                let x = {
                    let guard = queue.lock().unwrap();
                    guard[0] // ✓ 只在锁里读出需要的数据
                }; // 守卫在这里释放
                slow_work(x); // 慢活在锁外
            })
        })
        .collect();
    hs.into_iter().for_each(|h| h.join().unwrap());
    let good = t.elapsed();
    println!(
        "  持锁干活（4 × 20ms 串行）≥ 80ms ? {}",
        bad >= Duration::from_millis(80)
    );
    println!("  锁外干活（并行）明显更快 ? {}", good < bad);

    step(2, "「取出来再处理」的两个常用手法：clone 与 mem::take");
    let log = Arc::new(Mutex::new(vec![String::from("a"), String::from("b")]));
    // 手法 A：clone 一份快照，处理期间别人仍可写原数据
    let snapshot = log.lock().unwrap().clone();
    println!("  clone 快照: {snapshot:?}");
    // 手法 B：mem::take 把整个 Vec 换走，原位留下空 Vec；适合「攒一批再处理」
    let batch = std::mem::take(&mut *log.lock().unwrap());
    println!(
        "  mem::take 取走一批: {batch:?}，锁里现在: {:?}",
        log.lock().unwrap()
    );

    step(
        3,
        "减少争用：全局锁 vs 线程本地累加 vs 分片（耗时每次不同，只看相对大小）",
    );
    const THREADS: usize = 8;
    const PER_THREAD: u64 = 200_000;

    // A：全局 Mutex，每次 +1 都抢锁
    let global = Mutex::new(0u64);
    let t = Instant::now();
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                for _ in 0..PER_THREAD {
                    *global.lock().unwrap() += 1;
                }
            });
        }
    });
    let t_global = t.elapsed();

    // B：线程本地累加，最后合并一次
    let merged = AtomicU64::new(0);
    let t = Instant::now();
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                let mut local = 0u64; // 没有任何共享，没有任何同步
                for _ in 0..PER_THREAD {
                    local += 1;
                }
                merged.fetch_add(local, Ordering::Relaxed); // 只在最后合并一次
            });
        }
    });
    let t_local = t.elapsed();

    // C：分片，线程按编号落到不同的锁上，减小碰撞概率
    const SHARDS: usize = 8;
    let shards: Vec<Mutex<u64>> = (0..SHARDS).map(|_| Mutex::new(0)).collect();
    let t = Instant::now();
    thread::scope(|s| {
        for id in 0..THREADS {
            let shards = &shards;
            s.spawn(move || {
                for _ in 0..PER_THREAD {
                    *shards[id % SHARDS].lock().unwrap() += 1;
                }
            });
        }
    });
    let t_shard = t.elapsed();

    let expect = THREADS as u64 * PER_THREAD;
    println!(
        "  A 全局锁   结果 {:>8}  耗时 {:>9.2?}",
        *global.lock().unwrap(),
        t_global
    );
    println!(
        "  B 本地累加 结果 {:>8}  耗时 {:>9.2?}",
        merged.load(Ordering::Relaxed),
        t_local
    );
    println!(
        "  C 分片锁   结果 {:>8}  耗时 {:>9.2?}",
        shards.iter().map(|m| *m.lock().unwrap()).sum::<u64>(),
        t_shard
    );
    println!(
        "  三种结果都等于 {expect} ? {}",
        *global.lock().unwrap() == expect && merged.load(Ordering::Relaxed) == expect
    );
    println!("  本地累加比全局锁快 ? {}", t_local < t_global);

    step(4, "临时守卫的存活范围（edition 2024 的变化）");
    let m = Mutex::new(vec![1, 2, 3]);

    // (a) let 语句：守卫是这条语句里的临时值，分号处释放
    let first = m.lock().unwrap().first().copied();
    println!(
        "  (a) let 之后锁已释放? {}  （first = {first:?}）",
        m.try_lock().is_ok()
    );

    // (b) if let 的「体」里：守卫还活着
    if let Some(x) = m.lock().unwrap().first() {
        println!(
            "  (b) if let 体内（x = {x}），锁被占着? {}",
            m.try_lock().is_err()
        );
    }

    // (c) if let ... else：edition 2024 起，条件里的临时值在进入 else 之前就释放了；
    //     2021 及更早版本里，else 分支里它仍然活着（经典死锁来源）
    if let Some(x) = m.lock().unwrap().get(99) {
        println!("  不会走到这里 {x}");
    } else {
        println!(
            "  (c) if let 的 else 分支里，锁已释放? {}  （edition 2024 → true；2021 → false）",
            m.try_lock().is_ok()
        );
    }

    // (d) match：条件表达式里的临时值活到整个 match 结束（2024 里依然如此）
    match m.lock().unwrap().len() {
        3 => println!("  (d) match 分支内，锁被占着? {}", m.try_lock().is_err()),
        _ => unreachable!(),
    }
    println!(
        "  经验：想早点放锁，就先 `let x = m.lock().unwrap().xxx();` 取出结果，再 match / if。"
    );
}
