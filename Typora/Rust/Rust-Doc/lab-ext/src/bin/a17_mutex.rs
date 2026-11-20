//! # a17 · async 里的锁：std::sync::Mutex vs tokio::sync::Mutex，RwLock，Semaphore，Notify
//!
//! 运行：`cargo run -p lab-ext --bin a17_mutex`
//!
//! 观察什么：
//! - 规则一：**不要把 `std::sync::MutexGuard` 拿着跨过 `.await`**。
//!   它不是 `Send`，`tokio::spawn` 会拒绝编译（E0277）；即使在单线程里编译通过也可能死锁；
//! - 正确写法一：用大括号缩小 guard 的作用域，先取出/改完，再 `.await`；
//! - 正确写法二：确实需要在持锁期间 `.await`（例如持锁做 IO）时，用 `tokio::sync::Mutex`，
//!   它的 `lock()` 是 async 的，等待锁时不会阻塞线程；
//! - `RwLock`：读者可并发，写者独占；
//! - `Semaphore`：限制“同时进行的数量”（限流、连接池）。本程序用原子变量记下实际观测到的最大并发数；
//! - `Notify`：最轻量的“叫醒一下”，没有数据，只有信号。
//!
//! 试着改改：
//! 1. 取消 [1] 里 `bad_hold_std_guard` 的注释并对它调用 `tokio::spawn`，
//!    观察 `future cannot be sent between threads safely`（E0277，说明 MutexGuard 不是 Send）；
//! 2. 把 [5] 中的许可数 3 改成 1（= 互斥）或 10（= 不限流），观察 `最大并发` 的变化；
//! 3. 在 [4] 里把 `read()` 换成 `write()`，观察读者不再能并发（总耗时从 ~50ms 变成 ~150ms）；
//! 4. 把 [2] 里的 `tokio::sync::Mutex` 换成 `std::sync::Mutex`，并保留跨 await 持锁，观察 E0277；
//! 5. 在 [6] 里去掉 `permit` 的 `drop`，让许可一直占着，观察后面的任务被饿住（用超时检测）。

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::{Mutex as AsyncMutex, Notify, RwLock, Semaphore};
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

/// 反面教材：持有 std 的 guard 跨 await。
/// 在 `block_on` 里直接运行它能编译；但把它交给 `tokio::spawn` 就会 E0277。
/// 所以这里只留一个“能编译”的版本，并加 allow 说明这是故意的。
#[allow(clippy::await_holding_lock)]
async fn bad_hold_std_guard(m: &std::sync::Mutex<u32>) {
    let mut g = m.lock().unwrap();
    *g += 1;
    sleep(Duration::from_millis(1)).await; // guard 还活着！线程被占着锁去“睡”
}

/// 正确写法：guard 在 await 之前就释放。
async fn good_scope_guard(m: &std::sync::Mutex<u32>) {
    {
        let mut g = m.lock().unwrap();
        *g += 1;
    } // guard 在这里 drop
    sleep(Duration::from_millis(1)).await;
}

#[tokio::main]
async fn main() {
    // ---------- [1] std::sync::Mutex：短临界区，不跨 await ----------
    println!("[1] std Mutex：临界区很短、不含 await 时，用它最快最简单");
    let counter = Arc::new(std::sync::Mutex::new(0u32));
    let mut set = JoinSet::new();
    for _ in 0..8 {
        let c = counter.clone();
        set.spawn(async move {
            good_scope_guard(&c).await; // 这个 future 是 Send 的，可以被 spawn
        });
    }
    while set.join_next().await.is_some() {}
    println!("    计数 = {}", counter.lock().unwrap());
    // 反面教材只在原地 await（没有 spawn），可以编译，也能跑，但它是个坑：
    bad_hold_std_guard(&counter).await;
    println!(
        "    （bad_hold_std_guard 在单个任务里没出事，但换成 spawn 就编译不过 / 多任务争用就可能死锁）"
    );

    // ---------- [2] tokio::sync::Mutex：持锁期间可以 await ----------
    println!("[2] tokio Mutex：持锁期间 await 是允许的（代价：更慢）");
    let log = Arc::new(AsyncMutex::new(Vec::<String>::new()));
    let mut set = JoinSet::new();
    for id in 0..3u32 {
        let log = log.clone();
        set.spawn(async move {
            let mut guard = log.lock().await; // 等锁时不阻塞线程
            guard.push(format!("任务 {id} 进入"));
            sleep(Duration::from_millis(20)).await; // 持锁睡眠：别的任务得排队
            guard.push(format!("任务 {id} 离开"));
        });
    }
    while set.join_next().await.is_some() {}
    // 同一时刻只有一个任务在临界区，所以“进入/离开”一定成对出现
    let log = log.lock().await;
    let paired = log
        .chunks(2)
        .all(|c| c[0].ends_with("进入") && c[1].ends_with("离开") && c[0][..8] == c[1][..8]);
    println!("    进入/离开成对出现：{paired}（共 {} 条记录）", log.len());

    // ---------- [3] 取数据出来再 await：更好的写法 ----------
    println!("[3] 更常见的做法：锁里只做“拷贝/修改”，不在锁里 await");
    let cfg = Arc::new(std::sync::Mutex::new(String::from("配置-v1")));
    let snapshot = cfg.lock().unwrap().clone(); // 临时 guard 在这一行结束就释放
    sleep(Duration::from_millis(5)).await; // 然后随便 await
    println!("    拿到快照：{snapshot}");

    // ---------- [4] RwLock ----------
    println!("[4] RwLock：多个读者并发，写者独占");
    let data = Arc::new(RwLock::new(vec![1, 2, 3]));
    let t0 = Instant::now();
    let mut set = JoinSet::new();
    for _ in 0..3 {
        let d = data.clone();
        set.spawn(async move {
            let r = d.read().await; // 多个 read 可同时持有
            sleep(Duration::from_millis(50)).await;
            r.len()
        });
    }
    let mut lens = Vec::new();
    while let Some(r) = set.join_next().await {
        lens.push(r.unwrap());
    }
    println!(
        "    三个读者各读到长度 {lens:?}，并发 -> 总耗时 < 120ms：{}",
        t0.elapsed() < Duration::from_millis(120)
    );
    data.write().await.push(4); // 写者要等所有读者释放
    println!("    写入后：{:?}", *data.read().await);

    // ---------- [5] Semaphore：限制并发数 ----------
    println!("[5] Semaphore：10 个任务，同时最多 3 个在“干活”");
    let sem = Arc::new(Semaphore::new(3));
    let running = Arc::new(AtomicUsize::new(0));
    let max_seen = Arc::new(AtomicUsize::new(0));
    let mut set = JoinSet::new();
    for id in 0..10u32 {
        let (sem, running, max_seen) = (sem.clone(), running.clone(), max_seen.clone());
        set.spawn(async move {
            let _permit = sem.acquire().await.unwrap(); // 许可在 _permit 被 drop 时归还
            let now = running.fetch_add(1, Ordering::SeqCst) + 1;
            max_seen.fetch_max(now, Ordering::SeqCst);
            sleep(Duration::from_millis(20)).await;
            running.fetch_sub(1, Ordering::SeqCst);
            id
        });
    }
    let mut done = Vec::new();
    while let Some(r) = set.join_next().await {
        done.push(r.unwrap());
    }
    done.sort();
    println!("    完成的任务：{done:?}");
    println!(
        "    观测到的最大并发数 = {}（上限 3）",
        max_seen.load(Ordering::SeqCst)
    );

    // ---------- [6] 许可没归还会怎样 ----------
    println!("[6] 许可泄漏：持有 permit 不放，别人只能超时");
    let sem = Arc::new(Semaphore::new(1));
    let permit = sem.clone().acquire_owned().await.unwrap(); // 唯一的许可被拿走
    let r = timeout(Duration::from_millis(30), sem.acquire()).await;
    println!(
        "    第二个获取者等 30ms：{}",
        if r.is_err() {
            "超时（被饿住）"
        } else {
            "拿到了"
        }
    );
    drop(permit);
    let r = timeout(Duration::from_millis(30), sem.acquire()).await;
    println!(
        "    归还后再试：{}",
        if r.is_ok() {
            "立刻拿到"
        } else {
            "仍然超时"
        }
    );
    drop(r); // r 里装着刚拿到的 permit，不放回去，下面的 try_acquire 会失败
    println!("    try_acquire 在没有许可时不等待：{}", {
        let _p = sem.try_acquire().unwrap();
        sem.try_acquire().is_err()
    });

    // ---------- [7] Notify ----------
    println!("[7] Notify：没有数据的“叫醒”");
    let notify = Arc::new(Notify::new());
    let n2 = notify.clone();
    let waiter = tokio::spawn(async move {
        n2.notified().await; // 等被叫醒
        "被叫醒了"
    });
    sleep(Duration::from_millis(20)).await;
    // notify_one 会存下一个“许可”，即使对方还没开始等也不会丢
    notify.notify_one();
    println!("    {}", waiter.await.unwrap());
    println!("完成。");
}
