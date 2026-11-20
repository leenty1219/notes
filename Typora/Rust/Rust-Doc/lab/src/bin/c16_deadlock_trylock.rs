//! # c16_deadlock_trylock：死锁（两把锁、相反顺序）——安全地制造、检测与修复
//!
//! 运行：`cargo run -p lab --bin c16_deadlock_trylock`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「死锁」
//!
//! ## 观察什么
//! - 经典死锁：线程 1 先锁 A 再锁 B，线程 2 先锁 B 再锁 A，各自握着一把等对方那把，谁也走不了。
//! - **Rust 不能在编译期防止死锁**（内存安全 ≠ 无死锁）。标准库也没有死锁检测。
//! - 本程序用 `try_lock`（带超时的重试）把「永远卡住」变成「检测到并放弃」，所以程序一定会结束。
//! - 三种修复：①全局统一的加锁顺序（最推荐）②失败就退让重试（back-off）③合并成一把锁。
//! - 转账例子：按「地址」排序加锁，保证不管调用方怎么传参顺序都一致。
//!
//! ## 试着改改
//! 1. 步骤 1：把 `try_lock` 重试改成 `lock()`——这就是真正的死锁，程序会永远卡住（Ctrl-C 退出）。
//!    卡住时可以用调试器看每个线程停在哪：`lldb -p <pid>` 然后 `thread backtrace all`。
//! 2. 步骤 2：把线程 2 的加锁顺序改回 B 再 A，同时把 try_lock 换成 lock() → 又会死锁。
//! 3. 步骤 4：把 `lock_in_order` 换成「按参数顺序加锁」，在大量互相转账时会死锁（别直接这么跑，加个超时再试）。
//! 4. 想想：为什么在同一线程里连续两次 `m.lock()` 也会死锁（或 panic）？（步骤 5 用 try_lock 展示）

use std::sync::{Arc, Barrier, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 在 `limit` 时间内反复 try_lock；拿不到就返回 None（相当于「带超时的 lock」）
fn lock_with_timeout<T>(m: &Mutex<T>, limit: Duration) -> Option<MutexGuard<'_, T>> {
    let start = Instant::now();
    loop {
        if let Ok(g) = m.try_lock() {
            return Some(g);
        }
        if start.elapsed() >= limit {
            return None;
        }
        thread::sleep(Duration::from_millis(2));
    }
}

struct Account {
    id: u32,
    balance: Mutex<i64>,
}

/// 转账：按「内存地址」决定加锁顺序。这样无论调用方是 transfer(a,b) 还是 transfer(b,a)，
/// 两把锁总是以同样的先后被获取 → 不会形成环 → 不会死锁。
fn transfer(from: &Account, to: &Account, amount: i64) {
    assert!(!std::ptr::eq(from, to), "不能给自己转账（同一把锁锁两次）");
    let (first, second) = if (from as *const Account) < (to as *const Account) {
        (from, to)
    } else {
        (to, from)
    };
    let g1 = first.balance.lock().unwrap();
    let g2 = second.balance.lock().unwrap();
    // 把守卫还原成「from / to」的角色
    let (mut from_bal, mut to_bal) = if std::ptr::eq(first, from) {
        (g1, g2)
    } else {
        (g2, g1)
    };
    *from_bal -= amount;
    *to_bal += amount;
}

fn main() {
    step(1, "制造死锁形势，用 try_lock 检测（而不是真的卡住）");
    let a = Arc::new(Mutex::new(1));
    let b = Arc::new(Mutex::new(2));
    let both_hold_first = Arc::new(Barrier::new(2)); // 确保双方都握住了第一把锁
    let both_failed = Arc::new(Barrier::new(2)); // 确保双方都失败之后才释放（让结果稳定）

    let t1 = {
        let (a, b, h, f) = (
            Arc::clone(&a),
            Arc::clone(&b),
            Arc::clone(&both_hold_first),
            Arc::clone(&both_failed),
        );
        thread::spawn(move || {
            let _ga = a.lock().unwrap(); // 线程 1：先 A
            h.wait();
            let got_b = lock_with_timeout(&b, Duration::from_millis(100)).is_some(); // 再 B
            f.wait();
            got_b
        })
    };
    let t2 = {
        let (a, b, h, f) = (
            Arc::clone(&a),
            Arc::clone(&b),
            Arc::clone(&both_hold_first),
            Arc::clone(&both_failed),
        );
        thread::spawn(move || {
            let _gb = b.lock().unwrap(); // 线程 2：先 B
            h.wait();
            let got_a = lock_with_timeout(&a, Duration::from_millis(100)).is_some(); // 再 A
            f.wait();
            got_a
        })
    };
    let (r1, r2) = (t1.join().unwrap(), t2.join().unwrap());
    println!("  线程 1 拿到第二把锁(B)了吗? {r1}");
    println!("  线程 2 拿到第二把锁(A)了吗? {r2}");
    println!("  → 双方都超时放弃：这正是「死锁」的形状（如果用的是 lock()，就永远卡在这里）");

    step(2, "修复一：全局统一加锁顺序（总是先 A 后 B）");
    let a = Arc::new(Mutex::new(0));
    let b = Arc::new(Mutex::new(0));
    let hs: Vec<_> = (0..2)
        .map(|i| {
            let (a, b) = (Arc::clone(&a), Arc::clone(&b));
            thread::spawn(move || {
                for _ in 0..1000 {
                    let mut ga = a.lock().unwrap(); // 所有线程都是先 A
                    let mut gb = b.lock().unwrap(); // 再 B
                    *ga += 1;
                    *gb += i;
                }
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    println!(
        "  两个线程都顺利完成：a = {}, b = {}",
        a.lock().unwrap(),
        b.lock().unwrap()
    );

    step(3, "修复二：拿不到就放弃已持有的锁，退让后重试（back-off）");
    let a = Arc::new(Mutex::new(0));
    let b = Arc::new(Mutex::new(0));
    let hs: Vec<_> = (0..2u64)
        .map(|i| {
            let (first, second) = if i == 0 {
                (Arc::clone(&a), Arc::clone(&b))
            } else {
                (Arc::clone(&b), Arc::clone(&a))
            };
            thread::spawn(move || {
                let mut retries = 0;
                loop {
                    let g1 = first.lock().unwrap();
                    match second.try_lock() {
                        Ok(mut g2) => {
                            // 两把锁都拿到了：干活（g1 仍然存活，到这个分支结束才释放）
                            *g2 += 1;
                            break retries;
                        }
                        Err(_) => {
                            drop(g1); // 放弃已持有的锁，打破「持有并等待」
                            retries += 1;
                            // 两个线程用不同的退让时间，避免同步重试形成「活锁」
                            thread::sleep(Duration::from_millis(1 + i * 3));
                        }
                    }
                }
            })
        })
        .collect();
    for h in hs {
        let _retries = h.join().unwrap();
    }
    println!(
        "  顺序相反的两个线程也都完成了（靠退让）：a = {}, b = {}",
        a.lock().unwrap(),
        b.lock().unwrap()
    );
    println!("  注意：退让只是兜底，会浪费 CPU 且可能活锁；能统一顺序就别用它。");

    step(4, "转账：按地址排序加锁，互相转账不死锁");
    let acc1 = Arc::new(Account {
        id: 1,
        balance: Mutex::new(10_000),
    });
    let acc2 = Arc::new(Account {
        id: 2,
        balance: Mutex::new(10_000),
    });
    let hs: Vec<_> = (0..2)
        .map(|dir| {
            let (x, y) = (Arc::clone(&acc1), Arc::clone(&acc2));
            thread::spawn(move || {
                for _ in 0..2000 {
                    if dir == 0 {
                        transfer(&x, &y, 1); // 1 → 2
                    } else {
                        transfer(&y, &x, 1); // 2 → 1（顺序与上面相反）
                    }
                }
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    let (b1, b2) = (*acc1.balance.lock().unwrap(), *acc2.balance.lock().unwrap());
    println!(
        "  账户 {}: {b1}，账户 {}: {b2}，总额 = {}（守恒）",
        acc1.id,
        acc2.id,
        b1 + b2
    );

    step(5, "同一线程重复加锁：自己等自己");
    let m = Mutex::new(0);
    let _g = m.lock().unwrap();
    println!("  同一线程再 lock()：标准库说「可能死锁也可能 panic」，不要这么写");
    println!(
        "  用 try_lock 探测：{}",
        if m.try_lock().is_err() {
            "WouldBlock（锁被自己占着）"
        } else {
            "成功（不应发生）"
        }
    );

    step(6, "方案三：合并成一把锁");
    let both = Mutex::new((0, 0)); // 一起保护，天然没有「两把锁的顺序问题」
    {
        let mut g = both.lock().unwrap();
        g.0 += 1;
        g.1 += 1;
    }
    println!(
        "  (a, b) = {:?}；代价：两个资源不再能被独立地并发访问",
        both.lock().unwrap()
    );
}
