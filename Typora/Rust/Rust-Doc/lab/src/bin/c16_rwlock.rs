//! # c16_rwlock：RwLock<T>，多读单写
//!
//! 运行：`cargo run -p lab --bin c16_rwlock`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「RwLock：读写锁」
//!
//! ## 观察什么
//! - 读锁 `read()` 可以**同时**被多个线程持有；写锁 `write()` 必须独占（此时没有任何读者）。
//! - 读多写少的场景（配置、缓存）里，RwLock 比 Mutex 并发度高（步骤 2 的耗时对比）。
//! - 坑：同一线程持有读锁时再 `write()` 会死锁（没有「升级」操作）。步骤 3 用 `try_write` 安全探测。
//! - 公平性（有写者在排队时，新读者能不能插队）**取决于操作系统/实现**，标准库不保证（步骤 4 记录本机的观察结果）。
//! - 写守卫在 panic 时才会让 RwLock 中毒；读守卫 panic 不会（步骤 5）。
//!
//! ## 试着改改
//! 1. 步骤 3：把 `drop(r)` 删掉，再在同线程里调用 `lock.write().unwrap()` → 死锁（卡住）。别忘了 Ctrl-C。
//! 2. 步骤 2：把读者数改成 8，对比 Mutex 与 RwLock 的耗时差距变大。
//! 3. 步骤 1：把 `RwLock<Vec<i32>>` 换成 `RwLock<Rc<i32>>` 并跨线程使用 → 编译错误 E0277（RwLock<T> 要求 T: Send + Sync 才是 Sync）。
//! 4. 想一想：写者很多时 RwLock 会比 Mutex 更慢吗？（读写锁自己的簿记开销更大。）

use std::panic;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock, TryLockError};
use std::thread;
use std::time::{Duration, Instant};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

fn main() {
    step(1, "多个读者同时持有读锁");
    let config = Arc::new(RwLock::new(vec![1, 2, 3]));
    let now_reading = Arc::new(AtomicUsize::new(0)); // 此刻有几个读者在读
    let max_reading = Arc::new(AtomicUsize::new(0)); // 历史最大同时读者数
    let readers: Vec<_> = (0..3)
        .map(|_| {
            let (config, now, max) = (
                Arc::clone(&config),
                Arc::clone(&now_reading),
                Arc::clone(&max_reading),
            );
            thread::spawn(move || {
                let guard = config.read().unwrap(); // 读锁：RwLockReadGuard，只能当 &T 用
                let n = now.fetch_add(1, Ordering::SeqCst) + 1;
                max.fetch_max(n, Ordering::SeqCst);
                thread::sleep(Duration::from_millis(80)); // 持锁一会儿，让大家有机会重叠
                now.fetch_sub(1, Ordering::SeqCst);
                guard.len()
            })
        })
        .collect();
    let lens: Vec<usize> = readers.into_iter().map(|h| h.join().unwrap()).collect();
    println!("  三个读者读到的长度: {lens:?}");
    println!(
        "  历史上最多同时有 {} 个读者（说明读锁是共享的）",
        max_reading.load(Ordering::SeqCst)
    );

    // 写者：独占。写锁需要 &mut 语义的访问
    config.write().unwrap().push(4);
    println!("  写者追加后: {:?}", config.read().unwrap());

    step(2, "耗时对比：Mutex vs RwLock（4 个读者各持锁 50ms）");
    let t_mutex = {
        let m = Arc::new(Mutex::new(0));
        let t = Instant::now();
        let hs: Vec<_> = (0..4)
            .map(|_| {
                let m = Arc::clone(&m);
                thread::spawn(move || {
                    let _g = m.lock().unwrap(); // 即使只是读，Mutex 也是互斥的
                    thread::sleep(Duration::from_millis(50));
                })
            })
            .collect();
        hs.into_iter().for_each(|h| h.join().unwrap());
        t.elapsed()
    };
    let t_rw = {
        let rw = Arc::new(RwLock::new(0));
        let t = Instant::now();
        let hs: Vec<_> = (0..4)
            .map(|_| {
                let rw = Arc::clone(&rw);
                thread::spawn(move || {
                    let _g = rw.read().unwrap(); // 读锁可共享：四个读者并行
                    thread::sleep(Duration::from_millis(50));
                })
            })
            .collect();
        hs.into_iter().for_each(|h| h.join().unwrap());
        t.elapsed()
    };
    println!(
        "  Mutex 串行 ≥ 200ms ? {}",
        t_mutex >= Duration::from_millis(200)
    );
    println!("  RwLock 并行，明显更快 ? {}", t_rw < t_mutex);

    step(3, "读写互斥：持有读锁时写不进去（也不能「升级」）");
    let lock = RwLock::new(10);
    let r = lock.read().unwrap();
    println!(
        "  持有读锁时，再来一个读: try_read ok = {}",
        lock.try_read().is_ok()
    );
    match lock.try_write() {
        Err(TryLockError::WouldBlock) => println!("  持有读锁时 try_write => WouldBlock"),
        other => println!("  意外: {:?}", other.is_ok()),
    }
    // 如果这里写 lock.write().unwrap()，当前线程会永远等自己释放读锁 → 死锁
    drop(r); // 必须先释放读锁，再去拿写锁
    *lock.write().unwrap() += 1;
    println!("  释放读锁后写成功: {}", lock.read().unwrap());
    // 「先读后写」的正确姿势：读完立刻释放，写锁里重新检查条件（因为释放到重新加锁之间别人可能改过）
    let need_update = *lock.read().unwrap() < 100; // 读守卫是临时值，语句结束就释放了
    if need_update {
        let mut w = lock.write().unwrap();
        if *w < 100 {
            *w = 100; // double-check：拿到写锁后再确认一次
        }
    }
    println!("  double-check 之后: {}", lock.read().unwrap());

    step(4, "公平性：有写者排队时，新读者能插队吗？（平台相关）");
    let lock = Arc::new(RwLock::new(0));
    let first_reader = lock.read().unwrap(); // 主线程先持有一个读锁
    let l2 = Arc::clone(&lock);
    let writer = thread::spawn(move || {
        *l2.write().unwrap() += 1; // 在这里排队等待
    });
    thread::sleep(Duration::from_millis(100)); // 让写者先排上队
    let newcomer = lock.try_read();
    println!(
        "  本机观察：写者排队时新来的 try_read 是否成功 = {}（std 文档: 优先策略取决于平台，不要依赖它）",
        newcomer.is_ok()
    );
    drop(newcomer);
    drop(first_reader);
    writer.join().unwrap();
    println!("  写者最终拿到锁并完成: {}", lock.read().unwrap());

    step(5, "中毒：只有「写守卫」panic 才会让 RwLock 中毒");
    panic::set_hook(Box::new(|_| {}));
    let rw = Arc::new(RwLock::new(0));
    let r2 = Arc::clone(&rw);
    let _ = thread::spawn(move || {
        let _g = r2.read().unwrap();
        panic!("读者 panic");
    })
    .join();
    println!("  读者 panic 后 is_poisoned = {}", rw.is_poisoned());
    let r3 = Arc::clone(&rw);
    let _ = thread::spawn(move || {
        let _g = r3.write().unwrap();
        panic!("写者 panic");
    })
    .join();
    println!("  写者 panic 后 is_poisoned = {}", rw.is_poisoned());
}
