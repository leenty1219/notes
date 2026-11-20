//! 练习：通道（Channels）
//!
//! 先读：`docs/ch16-concurrency.md` 的 16.2 节（创建通道、多个生产者、把 `rx` 当迭代器、断开语义）。

use std::sync::mpsc;
use std::thread;

/// 启动 `n` 个线程，第 i 个线程发送 i * i（i 从 0 开始）。
/// 主线程收集所有结果，排序后返回。`n` 为 0 时返回空 Vec。
/// 提示：每个线程用 clone 出来的 `tx` 发送；原来的 `tx` 要 `drop`，否则 `rx` 永远不会结束。
pub fn collect_squares(n: u32) -> Vec<u32> {
    let (tx, rx) = mpsc::channel();
    for i in 0..n {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send(i * i).unwrap();
        });
    }
    drop(tx);
    let mut out: Vec<u32> = rx.iter().collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_squares_from_threads() {
        assert_eq!(collect_squares(4), vec![0, 1, 4, 9]);
    }

    #[test]
    fn zero_threads_gives_empty() {
        assert_eq!(collect_squares(0), Vec::<u32>::new());
    }
}
