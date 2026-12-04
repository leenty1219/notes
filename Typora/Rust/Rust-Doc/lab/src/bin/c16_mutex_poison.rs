//! # c16_mutex_poison：Mutex 中毒（poisoning）
//!
//! 运行：`cargo run -p lab --bin c16_mutex_poison`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「Mutex 中毒」
//!
//! ## 观察什么
//! - 线程**持有锁时 panic**，这把 `Mutex` 就被标记为「中毒」：此后 `lock()` 都返回 `Err(PoisonError)`。
//!   意图：持锁线程可能只改了一半数据（不变量被破坏），后来者应该知道。
//! - `PoisonError::into_inner()` 能拿回守卫，**数据照样能读写**，中毒是警告而不是封印。
//! - `is_poisoned()` 查询；`clear_poison()` 在你确认数据没问题（或已修复）后清除标志。
//! - 守卫是「在 panic 期间」被 drop 才中毒：正常持锁、正常释放不会。
//!
//! ## 试着改改
//! 1. 步骤 2：把 `.unwrap_or_else(PoisonError::into_inner)` 换成 `.unwrap()`，第二个线程也会因为 PoisonError 而 panic（中毒会「传染」）。
//! 2. 步骤 5：在 panic 之前把 `*a` 和 `*b` 都改完，对比数据是否一致。
//! 3. 步骤 4：把 `clear_poison()` 注释掉，`is_poisoned` 依然为 true。
//! 4. 想想：为什么 Java/Go/C++ 的锁没有中毒机制？这是 Rust 标准库的取舍；parking_lot 的 Mutex 选择不中毒。

use std::panic;
use std::sync::{Arc, Mutex, PoisonError, TryLockError};
use std::thread;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 一对数据，不变量：a + b == 100
struct Pair {
    a: i32,
    b: i32,
}

fn main() {
    // 屏蔽 panic 打印，让输出干净（stderr 里本来会有 "thread '<unnamed>' panicked ..."）
    panic::set_hook(Box::new(|_| {}));

    step(1, "持锁时 panic → 中毒");
    let m = Arc::new(Mutex::new(0));
    let m2 = Arc::clone(&m);
    let r = thread::spawn(move || {
        let mut g = m2.lock().unwrap();
        *g += 1;
        panic!("持有锁时出事了"); // g 在展开时被 drop；因为正处于 panicking，锁被标记中毒
    })
    .join();
    println!("  子线程 join 是 Err ? {}", r.is_err());
    println!("  m.is_poisoned() = {}", m.is_poisoned());

    step(2, "lock() 返回 Err(PoisonError)，但数据还在");
    match m.lock() {
        Ok(_) => println!("  Ok（不应该发生）"),
        Err(poisoned) => {
            // PoisonError 里装着守卫：into_inner 取出，照样能读写
            let guard = poisoned.into_inner();
            println!("  拿到中毒的守卫，里面的值 = {}", *guard);
        }
    }
    // 常见惯用法：不在乎中毒，直接忽略它
    let v = *m.lock().unwrap_or_else(PoisonError::into_inner);
    println!("  unwrap_or_else(PoisonError::into_inner) => {v}");
    println!("  Display: {}", m.lock().unwrap_err());

    step(3, "try_lock 也会报告 Poisoned");
    match m.try_lock() {
        Err(TryLockError::Poisoned(p)) => {
            println!("  try_lock => Poisoned，守卫里的值 = {}", *p.into_inner())
        }
        Err(TryLockError::WouldBlock) => println!("  try_lock => WouldBlock"),
        Ok(_) => println!("  try_lock => Ok"),
    }

    step(4, "clear_poison：确认数据没问题后「解毒」");
    m.clear_poison();
    println!("  clear_poison 之后 is_poisoned = {}", m.is_poisoned());
    println!("  lock().is_ok() = {}", m.lock().is_ok());

    step(5, "为什么要有中毒：不变量被破坏的例子（a + b == 100）");
    let pair = Arc::new(Mutex::new(Pair { a: 60, b: 40 }));
    let p2 = Arc::clone(&pair);
    let _ = thread::spawn(move || {
        let mut g = p2.lock().unwrap();
        g.a -= 10; // 转走 10 —— 但还没来得及加到 b 上……
        if g.a < 100 {
            panic!("转账到一半崩了"); // 模拟中途出错（用 if 让后面的代码在编译器眼里「可达」）
        }
        g.b += 10;
    })
    .join();
    let g = pair.lock().unwrap_or_else(PoisonError::into_inner);
    println!(
        "  强行读出: a = {}, b = {}, a+b = {}  ← 不变量被破坏了！",
        g.a,
        g.b,
        g.a + g.b
    );
    println!("  这就是中毒要提醒你的事：别无脑 unwrap_or_else(into_inner)，至少该检查/修复数据。");
    drop(g);

    step(6, "into_inner / get_mut 也返回 LockResult");
    let poisoned = Arc::new(Mutex::new(vec![1, 2, 3]));
    let p = Arc::clone(&poisoned);
    let _ = thread::spawn(move || {
        let _g = p.lock().unwrap();
        panic!("boom");
    })
    .join();
    let mutex = Arc::try_unwrap(poisoned).unwrap();
    match mutex.into_inner() {
        Ok(v) => println!("  正常: {v:?}"),
        Err(e) => println!("  into_inner 也是 Err，但数据还在: {:?}", e.into_inner()),
    }

    step(7, "正常释放不会中毒");
    let ok = Arc::new(Mutex::new(1));
    let o2 = Arc::clone(&ok);
    thread::spawn(move || {
        *o2.lock().unwrap() += 1;
    })
    .join()
    .unwrap();
    println!("  线程正常结束后 is_poisoned = {}", ok.is_poisoned());
}
