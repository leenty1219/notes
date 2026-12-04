//! 练习：let ... else（Let-Else）
//!
//! 先读：`docs/ch09-error-handling.md` 的 9.2.4 节（`let ... else`：失败就提前退出）。
//! 也可以对照 `docs/ch06-enums-and-match.md` 的 6.3 节（`let ... else`）。

/// 把 "key=value" 拆成 `(key, value)`，两边去掉空白。
/// 没有 `=`，或 key 去掉空白后为空，返回 `None`。
/// 提示：用 `let Some(...) = ... else { return None; };` 写提前退出。
pub fn split_key_value(line: &str) -> Option<(&str, &str)> {
    let Some((key, value)) = line.split_once('=') else {
        return None;
    };
    let key = key.trim();
    if key.is_empty() {
        return None;
    }
    Some((key, value.trim()))
}

/// 返回第一个偶数。没有偶数时返回 `Err("no even number")`。
/// 提示：用 `let-else` 把 `find` 的结果解包。
pub fn first_even_or_err(values: &[i32]) -> Result<i32, &'static str> {
    let Some(&even) = values.iter().find(|&&x| x % 2 == 0) else {
        return Err("no even number");
    };
    Ok(even)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_and_trims() {
        assert_eq!(split_key_value("name = Ferris"), Some(("name", "Ferris")));
    }

    #[test]
    fn rejects_missing_equals_or_empty_key() {
        assert_eq!(split_key_value("no equals"), None);
        assert_eq!(split_key_value(" = x"), None);
    }

    #[test]
    fn finds_first_even() {
        assert_eq!(first_even_or_err(&[1, 3, 4, 6]), Ok(4));
        assert_eq!(first_even_or_err(&[1, 3]), Err("no even number"));
    }
}
