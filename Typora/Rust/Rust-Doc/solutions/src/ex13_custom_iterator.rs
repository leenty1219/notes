//! 练习：自己实现 Iterator（Implementing Iterator）
//!
//! 先读：`docs/ch13-closures-iterators.md` 的 13.2.6 节（自己实现 `Iterator`）。

/// 斐波那契数列：0, 1, 1, 2, 3, 5, 8, ...。这是一个无限迭代器。
pub struct Fib {
    curr: u64,
    next: u64,
}

impl Fib {
    /// 从 0 开始的斐波那契迭代器。
    pub fn new() -> Self {
        Fib { curr: 0, next: 1 }
    }
}

impl Iterator for Fib {
    type Item = u64;

    /// 返回当前值，并把状态推进到下一项。总是返回 `Some`（不处理 u64 溢出）。
    fn next(&mut self) -> Option<u64> {
        let value = self.curr;
        let sum = self.curr + self.next;
        self.curr = self.next;
        self.next = sum;
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_eight_values() {
        let v: Vec<u64> = Fib::new().take(8).collect();
        assert_eq!(v, vec![0, 1, 1, 2, 3, 5, 8, 13]);
    }

    #[test]
    fn eleventh_value_is_55() {
        assert_eq!(Fib::new().nth(10), Some(55));
    }

    #[test]
    fn take_while_counts_small_values() {
        assert_eq!(Fib::new().take_while(|&x| x < 20).count(), 8);
    }
}
