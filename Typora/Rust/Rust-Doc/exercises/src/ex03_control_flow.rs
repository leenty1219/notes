//! 练习：控制流（Control Flow）
//!
//! 先读：`docs/ch03-common-concepts.md` 的 3.5 节（if 表达式、循环 loop / while / for）。

/// 考拉兹（Collatz）序列：偶数除以 2，奇数变成 3n + 1，直到变成 1。
/// 返回从 n 走到 1 需要的步数。n 为 1 时返回 0。用 `loop` 写，并用 `break` 带出结果。
pub fn collatz_steps(n: u64) -> u32 {
    todo!()
}

/// 负数返回 "negative"，零返回 "zero"，正数返回 "positive"。
/// 提示：`if` 是表达式，可以直接作为返回值。
pub fn sign_label(n: i32) -> &'static str {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collatz_of_one_is_zero() {
        assert_eq!(collatz_steps(1), 0);
    }

    #[test]
    fn collatz_known_values() {
        assert_eq!(collatz_steps(6), 8);
        assert_eq!(collatz_steps(7), 16);
        assert_eq!(collatz_steps(27), 111);
    }

    #[test]
    fn sign_labels() {
        assert_eq!(sign_label(-5), "negative");
        assert_eq!(sign_label(0), "zero");
        assert_eq!(sign_label(9), "positive");
    }
}
