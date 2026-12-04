//! 纯函数：不碰文件、不碰 IO，所以特别好测。这是 TDD 的“被测对象”。

/// 返回 `contents` 里包含 `query` 的所有行（大小写敏感）。
///
/// 生命周期 `'a` 说明：返回的切片借用自 `contents`，而不是 `query`。
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

/// 忽略大小写版本。`to_lowercase` 会分配新 String，所以 query 只转一次。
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

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        // 只有 "productive" 含小写 duct；"Duct" 大写 D 不匹配
        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";

        assert_eq!(
            vec!["Rust:", "Trust me."],
            search_case_insensitive(query, contents)
        );
    }

    #[test]
    fn no_match_returns_empty() {
        assert!(search("zzz", "abc\ndef").is_empty());
    }

    #[test]
    fn empty_query_matches_every_line() {
        // 空字符串被任何字符串包含：这是 contains 的语义，也是常见的边界情况
        assert_eq!(search("", "a\nb").len(), 2);
    }

    #[test]
    fn multiple_matches_keep_order() {
        let contents = "to be\nor not\nto be";
        assert_eq!(search("to", contents), ["to be", "to be"]);
    }
}
