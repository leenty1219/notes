//! 练习：共享状态与 Mutex（Shared State with Mutex and Arc）
//!
//! 先读：`docs/ch16-concurrency.md` 的 16.3 节（共享状态并发：`Mutex<T>` 与 `Arc<T>`）。

use std::sync::{Arc, Mutex};
use std::thread;

/// 启动 `threads` 个线程，每个线程把共享计数器加 1，共加 `per_thread` 次。
/// 所有线程结束后返回计数器的值，应该等于 `threads * per_thread`。
/// 计数器用 `Arc<Mutex<u32>>` 保存。
pub fn count_with_mutex(threads: u32, per_thread: u32) -> u32 {
    let counter = Arc::new(Mutex::new(0u32));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..per_thread {
                    *counter.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    let total = *counter.lock().unwrap();
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_threads_count_to_4000() {
        assert_eq!(count_with_mutex(4, 1000), 4000);
    }

    #[test]
    fn zero_threads_gives_zero() {
        assert_eq!(count_with_mutex(0, 5), 0);
    }
}
