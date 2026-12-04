//! 练习：所有权、移动与克隆（Ownership, Move and Clone）
//!
//! 先读：`docs/ch04-ownership.md` 的 4.1 节（所有权规则、变量与数据的交互：移动与克隆）。

/// 比较两个 String 的字节长度，把较长的那个返回给调用者。长度相同时返回 `a`。
/// 两个参数都按值传入，所以函数取得了它们的所有权。
pub fn longer_owned(a: String, b: String) -> String {
    if b.len() > a.len() { b } else { a }
}

/// 返回两个值：第一个是 `s` 的副本（用 clone），第二个就是 `s` 本身。
pub fn duplicate(s: String) -> (String, String) {
    let copy = s.clone();
    (copy, s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_longer_string() {
        assert_eq!(longer_owned("hi".to_string(), "hello".to_string()), "hello");
    }

    #[test]
    fn tie_returns_first() {
        assert_eq!(longer_owned("abc".to_string(), "xyz".to_string()), "abc");
    }

    #[test]
    fn duplicate_gives_two_equal_strings() {
        let (a, b) = duplicate("rust".to_string());
        assert_eq!(a, "rust");
        assert_eq!(b, "rust");
    }
}
