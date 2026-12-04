//! 练习：Option 与组合子（Option and Its Combinators）
//!
//! 先读：`docs/ch06-enums-and-match.md` 的 6.1 节「`Option` 枚举：替代 `null`」和「Option 组合子」。

/// 取出 `values[index]` 并乘以 2。下标越界时返回 `None`。
/// 提示：`slice::get` 返回 Option，可以接 `map`。
pub fn double_at(values: &[i32], index: usize) -> Option<i32> {
    values.get(index).map(|v| v * 2)
}

/// 有名字就返回 "Hello, <名字>"；没有名字，或名字是空字符串，就返回 "Hello, stranger"。
/// 提示：`match` 或 `if let` 都可以；也可以用 `filter` 组合子先过滤空字符串。
pub fn greet(name: Option<&str>) -> String {
    match name {
        Some(n) if !n.is_empty() => format!("Hello, {n}"),
        _ => "Hello, stranger".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double_at_in_range() {
        assert_eq!(double_at(&[1, 2, 3], 1), Some(4));
    }

    #[test]
    fn double_at_out_of_range_is_none() {
        assert_eq!(double_at(&[1, 2, 3], 3), None);
    }

    #[test]
    fn greet_with_name() {
        assert_eq!(greet(Some("Ann")), "Hello, Ann");
    }

    #[test]
    fn greet_without_name() {
        assert_eq!(greet(None), "Hello, stranger");
        assert_eq!(greet(Some("")), "Hello, stranger");
    }
}
