//! # c16_race_condition：数据竞争（data race）vs 竞态条件（race condition）
//!
//! 运行：`cargo run -p lab --bin c16_race_condition`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「数据竞争与竞态条件」
//!
//! ## 观察什么
//! - **数据竞争**（data race）：两个线程无同步地访问同一内存，且至少一个在写。这是未定义行为。
//!   **安全 Rust 里不可能写出数据竞争**——编译器用 Send/Sync + 借用规则挡住了。
//! - **竞态条件**（race condition）：结果取决于线程执行的先后。这是**逻辑错误**，Rust 拦不住：
//!   即使每次加锁都正确，「检查」和「行动」分开加锁，中间依然有空隙（check-then-act / TOCTOU）。
//! - 修复的通用办法：让「检查 + 行动」处于**同一次**加锁之内（同一个守卫），或使用原子的 CAS / entry API。
//! - 本程序用 `Barrier` 把「危险的交错」固定下来，保证每次运行结果相同（真实世界里它只是偶尔发生，这才可怕）。
//!
//! ## 试着改改
//! 1. 步骤 1：把 `barrier.wait()` 删掉，余额可能是 20 也可能是 -60，取决于调度——这就是竞态条件难复现的原因。
//! 2. 步骤 2：把 `let mut bal = balance.lock().unwrap();` 的作用域缩小到只包住 `if` 的条件，bug 就回来了。
//! 3. 步骤 4：把 `entry(..).or_insert_with(..)` 换成 `contains_key` + `insert` 两步，初始化次数变成 2。
//! 4. 想想：为什么 `Mutex<i32>` 的 `*m.lock().unwrap() += 1` 是安全的，而 `let v = *m.lock().unwrap(); *m.lock().unwrap() = v + 1` 不是？

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex};
use std::thread;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 有 bug 的取款：检查和扣款分成两次加锁
fn withdraw_buggy(balance: &Mutex<i64>, amount: i64, barrier: &Barrier) -> bool {
    let enough = *balance.lock().unwrap() >= amount; // 第一次加锁：检查（语句结束，锁释放）
    barrier.wait(); // 人为制造「两个线程都已检查完」的交错（真实情况是偶尔发生）
    if enough {
        *balance.lock().unwrap() -= amount; // 第二次加锁：扣款。此时余额可能早已不够了
        true
    } else {
        false
    }
}

/// 修复：整个「检查 + 扣款」在同一个守卫下完成。
/// 不需要 Barrier 来制造交错：第二个线程在第一个线程做完之前根本进不来。
fn withdraw_fixed(balance: &Mutex<i64>, amount: i64) -> bool {
    let mut bal = balance.lock().unwrap(); // 守卫活到函数结束
    if *bal >= amount {
        *bal -= amount;
        true
    } else {
        false
    }
}

fn main() {
    step(1, "check-then-act：两个线程各取 80，余额只有 100");
    let balance = Arc::new(Mutex::new(100i64));
    let barrier = Arc::new(Barrier::new(2));
    let handles: Vec<_> = (0..2)
        .map(|_| {
            let (balance, barrier) = (Arc::clone(&balance), Arc::clone(&barrier));
            thread::spawn(move || withdraw_buggy(&balance, 80, &barrier))
        })
        .collect();
    let successes = handles
        .into_iter()
        .map(|h| h.join().unwrap())
        .filter(|ok| *ok)
        .count();
    println!(
        "  成功取款 {successes} 次，最终余额 = {}   ← 透支了！每次加锁都对，合起来却错",
        balance.lock().unwrap()
    );

    step(2, "修复：检查和扣款在同一个守卫里");
    let balance = Arc::new(Mutex::new(100i64));
    let handles: Vec<_> = (0..2)
        .map(|_| {
            let balance = Arc::clone(&balance);
            thread::spawn(move || withdraw_fixed(&balance, 80))
        })
        .collect();
    let successes = handles
        .into_iter()
        .map(|h| h.join().unwrap())
        .filter(|ok| *ok)
        .count();
    println!(
        "  成功取款 {successes} 次，最终余额 = {}   ← 恰好一个成功，余额没有变负",
        balance.lock().unwrap()
    );

    step(3, "丢失更新：读-算-写 拆成两次加锁");
    let counter = Arc::new(Mutex::new(0));
    let barrier = Arc::new(Barrier::new(2));
    let handles: Vec<_> = (0..2)
        .map(|_| {
            let (counter, barrier) = (Arc::clone(&counter), Arc::clone(&barrier));
            thread::spawn(move || {
                let v = *counter.lock().unwrap(); // 读（锁已释放）
                barrier.wait(); // 两个线程都读到了 0
                *counter.lock().unwrap() = v + 1; // 写回 1，后写的覆盖先写的
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!(
        "  两个线程各加一次，结果 = {}（期望 2）",
        counter.lock().unwrap()
    );
    // 正确写法：一次加锁，一次完成
    *counter.lock().unwrap() = 0;
    thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| *counter.lock().unwrap() += 1); // 读-改-写都在同一个临时守卫里
        }
    });
    println!(
        "  正确写法 `*m.lock().unwrap() += 1`，结果 = {}",
        counter.lock().unwrap()
    );

    step(4, "缓存「没有就初始化」：contains_key + insert 的竞态");
    let cache: Arc<Mutex<HashMap<&'static str, u32>>> = Arc::new(Mutex::new(HashMap::new()));
    let init_count = Arc::new(AtomicUsize::new(0)); // 数「昂贵的初始化」被执行了几次
    let barrier = Arc::new(Barrier::new(2));
    let handles: Vec<_> = (0..2)
        .map(|_| {
            let (cache, init_count, barrier) = (
                Arc::clone(&cache),
                Arc::clone(&init_count),
                Arc::clone(&barrier),
            );
            thread::spawn(move || {
                let missing = !cache.lock().unwrap().contains_key("config"); // 检查
                barrier.wait();
                if missing {
                    init_count.fetch_add(1, Ordering::SeqCst); // 昂贵的初始化
                    cache.lock().unwrap().insert("config", 1); // 行动
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!(
        "  有 bug 的版本：昂贵初始化执行了 {} 次（期望 1）",
        init_count.load(Ordering::SeqCst)
    );

    // 修复：entry API，检查+插入在同一把锁、同一个调用里
    let cache: Arc<Mutex<HashMap<&'static str, u32>>> = Arc::new(Mutex::new(HashMap::new()));
    let init_count = Arc::new(AtomicUsize::new(0));
    thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                cache.lock().unwrap().entry("config").or_insert_with(|| {
                    init_count.fetch_add(1, Ordering::SeqCst); // 闭包在持锁时运行 → 只会运行一次
                    1
                });
            });
        }
    });
    println!(
        "  entry 修复版：昂贵初始化执行了 {} 次",
        init_count.load(Ordering::SeqCst)
    );
    println!("  （「只初始化一次」的更好工具：OnceLock / LazyLock，见 c16_once_lazy）");

    step(5, "小结");
    println!("  数据竞争：安全 Rust 编译期就挡住了。");
    println!("  竞态条件：逻辑问题，编译器不管。口诀：「检查」与「行动」要在同一个临界区里。");
}
