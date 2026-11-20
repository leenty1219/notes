//! 练习：借用与切片（Borrowing and Slices）
//!
//! 先读：`docs/ch04-ownership.md` 的 4.2 节（引用与借用、可变引用）和 4.3 节（字符串切片）。

/// 返回第一个空格之前的部分。没有空格时返回整个字符串。返回值借用自 `s`，不复制。
pub fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(i) => &s[..i],
        None => s,
    }
}

/// 在字符串末尾追加一个 `!`。通过可变引用修改调用者的 String。
pub fn append_exclaim(s: &mut String) {
    s.push('!');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_word_stops_at_space() {
        assert_eq!(first_word("hello world"), "hello");
    }

    #[test]
    fn first_word_without_space_is_whole_string() {
        assert_eq!(first_word("single"), "single");
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn appends_exclamation_mark() {
        let mut s = String::from("hi");
        append_exclaim(&mut s);
        assert_eq!(s, "hi!");
    }
}
