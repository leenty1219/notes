//! # c16_atomics_counter：原子类型 Atomic*（计数器、compare_exchange、耗时对比）
//!
//! 运行：`cargo run -p lab --bin c16_atomics_counter`
//! （建议用 release 模式观察耗时差异：`cargo run --release -p lab --bin c16_atomics_counter`）
//!
//! 对应文档：`docs/ch16-concurrency.md` →「原子类型」
//!
//! ## 观察什么
//! - `AtomicUsize::fetch_add` 是一条不可分割的「读-改-写」：多线程累加不会丢更新。
//! - 原子类型是 `Sync` 的，靠 `&AtomicUsize` 就能共享，配合 `thread::scope` 连 Arc 都不用。
//! - **`load` 然后 `store` 不是原子的「加一」**：每步单独是原子的，合起来仍会丢更新（步骤 2）。
//!   这是「没有数据竞争，但有逻辑竞争」的典型例子。
//! - `compare_exchange`（CAS）：「如果当前值等于 expected，就换成 new」，失败时告诉你当前值。无锁算法的基石。
//! - 步骤 4 的耗时每次不同，只看相对大小；`Relaxed` 与 `SeqCst` 在 x86 上几乎一样快，在 ARM（Apple Silicon）上略有差别。
//!
//! ## 试着改改
//! 1. 步骤 2：把线程数/循环次数调小（比如 2 线程 × 10 次），丢更新会变得很难复现——这就是并发 bug 难查的原因。
//! 2. 步骤 3：把 `compare_exchange` 换成 `compare_exchange_weak`，在循环里行为一致（weak 允许「虚假失败」，但在 ARM 上更快）。
//! 3. 步骤 1：把 `AtomicUsize` 换成普通 `usize` 并 `static mut` → 需要 `unsafe`，编译器就是在提醒你：这是数据竞争。
//! 4. 把 `static NEXT_ID: AtomicUsize` 换成 `static mut NEXT_ID: usize` 并在 2024 edition 里引用它 → 会被 `static_mut_refs` 拒绝（deny-by-default 的 lint）。
//! 5. 步骤 6：把 `fetch_update` 的闭包返回 `None`，看它返回 `Err(当前值)` 而不修改。

use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 全局 id 生成器：static + 原子类型，不需要 Mutex，也不需要 unsafe
static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

fn next_id() -> usize {
    // 只需要「每次拿到不同的数」，不依赖与其他内存的先后关系 → Relaxed 就够
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

const THREADS: usize = 8;
const PER_THREAD: usize = 100_000;

fn main() {
    step(1, "fetch_add：多线程累加，一次不丢");
    let counter = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..THREADS)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..PER_THREAD {
                    counter.fetch_add(1, Ordering::Relaxed);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!(
        "  期望 {}，实际 {}",
        THREADS * PER_THREAD,
        counter.load(Ordering::Relaxed)
    );

    step(2, "反面教材：load 再 store 不是原子加一（丢更新）");
    let counter = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                for _ in 0..PER_THREAD {
                    let v = counter.load(Ordering::SeqCst); // 读
                    counter.store(v + 1, Ordering::SeqCst); // 写：这两步之间别的线程可能插进来
                }
            });
        }
    });
    let got = counter.load(Ordering::SeqCst);
    // 每次实际数字都不同，但在多核机器上几乎必然小于期望值
    println!(
        "  实际结果 < 期望（丢了更新）? {}   （具体数字每次不同）",
        got < THREADS * PER_THREAD
    );
    println!("  注意：全程没有数据竞争（每次访问都是原子的），出问题的是「读-改-写」被拆成了两步");

    step(3, "compare_exchange：只有一个线程能赢");
    // 场景一：抢「第一名」。8 个线程同时 CAS(false → true)，恰好一个成功
    let claimed = AtomicBool::new(false);
    let winners = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                // 返回 Ok(旧值) 表示换成功；Err(当前值) 表示失败
                if claimed
                    .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok()
                {
                    winners.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!(
        "  8 个线程抢同一个 false→true，成功者数量 = {}",
        winners.load(Ordering::Relaxed)
    );

    // 场景二：CAS 循环——手写「原子地取最大值」（标准库有现成的 fetch_max，这里展示套路）
    let max = AtomicI64::new(0);
    thread::scope(|s| {
        for t in 0..THREADS as i64 {
            let max = &max;
            s.spawn(move || {
                let candidate = t * 10 + 7;
                let mut cur = max.load(Ordering::Relaxed);
                loop {
                    if candidate <= cur {
                        break; // 已经有更大的了
                    }
                    match max.compare_exchange_weak(
                        cur,
                        candidate,
                        Ordering::Relaxed,
                        Ordering::Relaxed,
                    ) {
                        Ok(_) => break,
                        Err(actual) => cur = actual, // 被别人抢先改了：用最新值重试
                    }
                }
            });
        }
    });
    println!(
        "  CAS 循环求最大值 = {}（期望 {}）",
        max.load(Ordering::Relaxed),
        (THREADS as i64 - 1) * 10 + 7
    );

    step(
        4,
        "耗时对比：Relaxed / SeqCst / Mutex（只看相对大小，具体数字每次不同）",
    );
    let bench = |name: &str, f: &(dyn Fn() + Sync)| {
        let t = Instant::now();
        thread::scope(|s| {
            for _ in 0..THREADS {
                s.spawn(f);
            }
        });
        println!("  {name:<10} 耗时 {:>8.2?}", t.elapsed());
    };
    let a = AtomicUsize::new(0);
    bench("Relaxed", &|| {
        for _ in 0..PER_THREAD {
            a.fetch_add(1, Ordering::Relaxed);
        }
    });
    let b = AtomicUsize::new(0);
    bench("SeqCst", &|| {
        for _ in 0..PER_THREAD {
            b.fetch_add(1, Ordering::SeqCst);
        }
    });
    let m = Mutex::new(0usize);
    bench("Mutex", &|| {
        for _ in 0..PER_THREAD {
            *m.lock().unwrap() += 1;
        }
    });
    println!(
        "  三种结果都等于 {}？ {}",
        THREADS * PER_THREAD,
        [
            a.load(Ordering::SeqCst),
            b.load(Ordering::SeqCst),
            *m.lock().unwrap()
        ]
        .iter()
        .all(|&v| v == THREADS * PER_THREAD)
    );

    step(5, "其它常用方法一览");
    let n = AtomicI64::new(10);
    println!(
        "  swap(20) 返回旧值 {}，现在 {}",
        n.swap(20, Ordering::SeqCst),
        n.load(Ordering::SeqCst)
    );
    println!(
        "  fetch_sub(5) 返回旧值 {}，现在 {}",
        n.fetch_sub(5, Ordering::SeqCst),
        n.load(Ordering::SeqCst)
    );
    println!(
        "  fetch_max(100) 返回旧值 {}，现在 {}",
        n.fetch_max(100, Ordering::SeqCst),
        n.load(Ordering::SeqCst)
    );
    println!(
        "  fetch_min(3)   返回旧值 {}，现在 {}",
        n.fetch_min(3, Ordering::SeqCst),
        n.load(Ordering::SeqCst)
    );
    let bits = AtomicUsize::new(0b0101);
    bits.fetch_or(0b0010, Ordering::SeqCst);
    bits.fetch_and(0b0110, Ordering::SeqCst);
    bits.fetch_xor(0b1111, Ordering::SeqCst);
    println!(
        "  fetch_or/and/xor 之后位模式 = {:#06b}",
        bits.load(Ordering::SeqCst)
    );
    let flag = AtomicBool::new(false);
    println!(
        "  AtomicBool::fetch_or(true) 旧值 = {}，现在 = {}",
        flag.fetch_or(true, Ordering::SeqCst),
        flag.load(Ordering::SeqCst)
    );
    // 独占时（&mut）不需要原子操作：get_mut / into_inner
    let mut owned = AtomicUsize::new(5);
    *owned.get_mut() += 1;
    println!(
        "  get_mut 直接改: {}，into_inner: {}",
        owned.load(Ordering::Relaxed),
        owned.into_inner()
    );

    step(6, "fetch_update：用闭包描述「读-改-写」，内部自动 CAS 重试");
    let level = AtomicUsize::new(3);
    // 例：饱和减法（到 0 就不再减）
    for _ in 0..5 {
        let r = level.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |v| v.checked_sub(1));
        print!("  {r:?}");
    }
    println!();
    println!("  （Ok(旧值) 表示更新成功；闭包返回 None 时得到 Err(当前值)）");

    step(7, "static 原子变量做全局 id 生成器");
    let ids: Vec<usize> = (0..3).map(|_| next_id()).collect();
    println!("  连续取 3 个 id: {ids:?}");
    let more: Vec<usize> = thread::scope(|s| {
        let hs: Vec<_> = (0..4).map(|_| s.spawn(next_id)).collect();
        let mut v: Vec<usize> = hs.into_iter().map(|h| h.join().unwrap()).collect();
        v.sort();
        v
    });
    println!("  4 个线程各取一个（排序后）: {more:?}  ← 互不重复");
    thread::sleep(Duration::from_millis(1));
}
