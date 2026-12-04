//! 练习：String 与 UTF-8（Strings and UTF-8）
//!
//! 先读：`docs/ch08-collections.md` 的 8.2 节（String、字符串索引、遍历字符串）。

/// 返回 (字符数, 字节数)。例：「你好abc」有 5 个字符，占 9 个字节。
/// 提示：`chars().count()` 数字符，`len()` 数字节。
pub fn char_and_byte_len(s: &str) -> (usize, usize) {
    (s.chars().count(), s.len())
}

/// 按字符（不是字节）倒序，返回新 String。例：「你好」变成「好你」。
pub fn reverse_chars(s: &str) -> String {
    s.chars().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_chars_and_bytes() {
        assert_eq!(char_and_byte_len("你好abc"), (5, 9));
        assert_eq!(char_and_byte_len(""), (0, 0));
    }

    #[test]
    fn reverses_by_char() {
        assert_eq!(reverse_chars("abc"), "cba");
        assert_eq!(reverse_chars("你好"), "好你");
    }
}
