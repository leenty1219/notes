//! # e23 · tokio::sync::Semaphore：限制 spawn 任务的并发数
//!
//! 运行：`cargo run -p lab-ext --bin e23_tokio_semaphore`
//!
//! 观察什么：
//! - 8 个任务同时 spawn，但每个任务先 `acquire_owned` 拿许可，最多 3 个能同时持有；
//! - `OwnedSemaphorePermit` 可以移进任务，任务结束（drop）时自动归还许可；
//! - 用 `AtomicUsize` 记录“同一时刻正在执行的任务数”的最大值，它等于许可数 3；
//! - `Semaphore::close` 之后，新的 acquire 都返回 Err。
//!
//! 为了输出稳定，只打印最大并发数，不打印各任务的先后顺序。
//!
//! 试着改改：
//! 1. 把 `LIMIT` 从 3 改成 1，观察最大并发变成 1；
//! 2. 把 `TASKS` 改成 2，观察最大并发变成 2：任务数少于许可数时，许可不会成为瓶颈；
//! 3. 把任务里的 `sleep` 换成 `std::thread::sleep`，观察它会占住工作线程，最大并发是否还能达到 3；
//! 4. 去掉 `running.fetch_sub` 那一行，观察最大并发变成 8，说明统计只增不减。

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::time::sleep;

/// 同时最多允许多少个任务执行。
const LIMIT: usize = 3;
/// 一共 spawn 多少个任务（需要 >= LIMIT，许可数才会成为瓶颈）。
const TASKS: usize = 8;

fn step(title: &str) {
    println!("\n── {title} ──");
}

#[tokio::main]
async fn main() {
    step("1. 最多 3 个任务同时执行");
    let sem = Arc::new(Semaphore::new(LIMIT));
    let running = Arc::new(AtomicUsize::new(0));
    let max_seen = Arc::new(AtomicUsize::new(0));

    let mut handles = Vec::with_capacity(TASKS);
    for id in 0..TASKS {
        let sem = Arc::clone(&sem);
        let running = Arc::clone(&running);
        let max_seen = Arc::clone(&max_seen);
        handles.push(tokio::spawn(async move {
            // 拿不到许可就在这里挂起；许可存放在 `_permit` 里，任务结束时自动归还
            let _permit = sem.acquire_owned().await.expect("semaphore 未关闭");
            let now = running.fetch_add(1, Ordering::SeqCst) + 1;
            max_seen.fetch_max(now, Ordering::SeqCst);
            sleep(Duration::from_millis(30)).await;
            running.fetch_sub(1, Ordering::SeqCst);
            id
        }));
    }

    let mut done = 0;
    for handle in handles {
        handle.await.expect("任务 panic");
        done += 1;
    }
    let max = max_seen.load(Ordering::SeqCst);
    println!("  完成任务数 = {done}");
    println!("  最大并发 = {max}");
    assert!(max <= LIMIT, "并发超过许可数");
    println!("  断言 最大并发 <= {LIMIT}：通过");
    println!("  结束后可用许可 = {}", sem.available_permits());

    step("2. close：关闭后 acquire 返回 Err");
    let closed = Semaphore::new(1);
    println!("  关闭前 acquire 成功：{}", closed.acquire().await.is_ok());
    closed.close();
    println!("  is_closed() = {}", closed.is_closed());
    let result = closed.acquire().await;
    println!("  关闭后 acquire 返回 Err：{}", result.is_err());
}
