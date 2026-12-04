//! 练习：变量与遮蔽（Variables and Shadowing）
//!
//! 先读：`docs/ch03-common-concepts.md` 的 3.1 节（变量与可变性、遮蔽）和 3.2 节（字符串与数字：parse）。

/// 去掉首尾空白，解析成 i32 再乘以 2。解析失败或乘法溢出时返回 `None`。
/// 提示：用遮蔽（shadowing）把同名变量从字符串变成数字。
pub fn double_from_text(text: &str) -> Option<i32> {
    let text = text.trim();
    let n: i32 = text.parse().ok()?;
    n.checked_mul(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_doubles() {
        assert_eq!(double_from_text("21"), Some(42));
    }

    #[test]
    fn trims_whitespace() {
        assert_eq!(double_from_text("  7\n"), Some(14));
    }

    #[test]
    fn rejects_non_numbers() {
        assert_eq!(double_from_text("abc"), None);
        assert_eq!(double_from_text(""), None);
    }

    #[test]
    fn overflow_gives_none() {
        assert_eq!(double_from_text("2000000000"), None);
    }
}
