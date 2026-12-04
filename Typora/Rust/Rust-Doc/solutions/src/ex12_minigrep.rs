//! 练习：迷你 grep 的搜索函数（Minigrep Search）
//!
//! 先读：`docs/ch12-io-project.md` 的 12.4 节（测试驱动开发：`search`）和 12.5 节（`search_case_insensitive`）。

/// 返回包含 `query` 的行（区分大小写）。返回的切片借用自 `contents`。
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents.lines().filter(|line| line.contains(query)).collect()
}

/// 返回包含 `query` 的行（不区分大小写）。
/// 提示：把 `query` 和每一行都用 `to_lowercase` 转成小写再比较。
pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    contents
        .lines()
        .filter(|line| line.to_lowercase().contains(&query))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONTENTS: &str = "Rust:\nsafe, fast, reliable.\nPick three.\nDuct tape.\nduct again";

    #[test]
    fn case_sensitive_search() {
        assert_eq!(search("duct", CONTENTS), vec!["duct again"]);
    }

    #[test]
    fn case_insensitive_search() {
        assert_eq!(search_case_insensitive("duct", CONTENTS), vec!["Duct tape.", "duct again"]);
        assert_eq!(search_case_insensitive("rust", CONTENTS), vec!["Rust:"]);
    }

    #[test]
    fn no_match_gives_empty() {
        assert!(search("zzz", CONTENTS).is_empty());
    }
}
