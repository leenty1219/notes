//! 练习：生命周期（Lifetimes）
//!
//! 先读：`docs/ch10-lifetimes.md` 的「函数中的泛型生命周期」和「结构体定义中的生命周期标注」。

/// 返回较长的那个字符串切片（按字节长度比较）。长度相同时返回 `a`。
/// 返回值可能指向任意一个参数，所以两个参数都标 `'a`，返回值的生命周期不超过两者中较短的那个。
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

/// 指向原文一部分的结构体。它不拥有字符串，只借用。
pub struct Excerpt<'a> {
    pub part: &'a str,
}

impl<'a> Excerpt<'a> {
    /// 用 `text` 创建 Excerpt。
    pub fn new(text: &'a str) -> Self {
        Excerpt { part: text }
    }

    /// 返回第一个 '.' 之前的部分；没有 '.' 时返回整个 `part`。
    pub fn first_sentence(&self) -> &str {
        match self.part.find('.') {
            Some(i) => &self.part[..i],
            None => self.part,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longer_picks_longer_str() {
        assert_eq!(longer("abc", "de"), "abc");
        assert_eq!(longer("ab", "xyz"), "xyz");
    }

    #[test]
    fn excerpt_first_sentence() {
        let e = Excerpt::new("Hi there. Bye.");
        assert_eq!(e.first_sentence(), "Hi there");
        assert_eq!(Excerpt::new("no dot").first_sentence(), "no dot");
    }

    #[test]
    fn excerpt_borrows_original() {
        let text = String::from("One. Two.");
        let e = Excerpt::new(&text);
        assert_eq!(e.part, "One. Two.");
    }
}
