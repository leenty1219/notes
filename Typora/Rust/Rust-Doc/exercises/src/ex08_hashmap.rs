//! 练习：HashMap 与 entry（HashMap and the Entry API）
//!
//! 先读：`docs/ch08-collections.md` 的 8.3 节（在哈希 map 中存储键值对）和 8.3.4 节（更新 HashMap）。

use std::collections::HashMap;

/// 按空白字符切分文本，统计每个单词出现的次数。
/// 提示：`entry(key).or_insert(0)` 返回可变引用，用 `*` 解引用后加一。
pub fn count_words(text: &str) -> HashMap<String, usize> {
    todo!()
}

/// 按单词的第一个字符分组，忽略空单词。
/// 例：["apple", "avocado", "", "bee"] 得到 'a' => ["apple", "avocado"]，'b' => ["bee"]。
/// 提示：`entry(c).or_insert_with(Vec::new).push(...)`。
pub fn group_by_first_char(words: &[&str]) -> HashMap<char, Vec<String>> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_each_word() {
        let counts = count_words("a b a c a");
        assert_eq!(counts.get("a"), Some(&3));
        assert_eq!(counts.get("b"), Some(&1));
        assert_eq!(counts.len(), 3);
    }

    #[test]
    fn groups_by_first_char() {
        let groups = group_by_first_char(&["apple", "avocado", "", "bee"]);
        assert_eq!(groups.get(&'a'), Some(&vec!["apple".to_string(), "avocado".to_string()]));
        assert_eq!(groups.get(&'b'), Some(&vec!["bee".to_string()]));
        assert_eq!(groups.len(), 2);
    }
}
