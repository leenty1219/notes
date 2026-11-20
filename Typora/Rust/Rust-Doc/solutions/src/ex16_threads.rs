//! 练习：线程（Threads）
//!
//! 先读：`docs/ch16-concurrency.md` 的 16.1 节（`spawn`、`join`、`move` 闭包、`thread::scope`）。

use std::thread;

/// 把 `data` 按顺序切成最多 `parts` 块（`parts` 至少为 1），每块交给一个线程求和，最后把所有结果加起来。
/// `data` 为空时返回 0。每个线程要拿到自己那一块数据的所有权，所以用 `move` 闭包。
pub fn sum_in_threads(data: Vec<u64>, parts: usize) -> u64 {
    let size = data.len().div_ceil(parts);
    let mut iter = data.into_iter();
    let mut handles = Vec::new();
    loop {
        let chunk: Vec<u64> = iter.by_ref().take(size).collect();
        if chunk.is_empty() {
            break;
        }
        handles.push(thread::spawn(move || chunk.iter().sum::<u64>()));
    }
    handles
        .into_iter()
        .map(|h| h.join().unwrap())
        .sum::<u64>()
}

/// 与 `sum_in_threads` 功能相同，但改用 `thread::scope`：线程可以直接借用 `data`，不需要拿走所有权。
/// 返回 i64 的和。`data` 为空时返回 0。
pub fn sum_scoped(data: &[i64], parts: usize) -> i64 {
    let size = data.len().div_ceil(parts).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(size)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<i64>()))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .sum::<i64>()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawned_threads_sum_chunks() {
        assert_eq!(sum_in_threads((1..=100).collect(), 4), 5050);
        assert_eq!(sum_in_threads(vec![1, 2], 5), 3);
        assert_eq!(sum_in_threads(vec![], 3), 0);
    }

    #[test]
    fn scoped_threads_borrow_data() {
        assert_eq!(sum_scoped(&[1, 2, 3, 4, 5], 2), 15);
        assert_eq!(sum_scoped(&[], 2), 0);
    }
}
