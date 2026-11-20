//! 练习：Result、`?` 与 From（Result, the `?` Operator and From）
//!
//! 先读：`docs/ch09-error-handling.md` 的 9.2 节（Result）、9.2.6 节（`?` 运算符）和 9.2.7 节（`?` 与 From）。

use std::num::ParseIntError;

/// 解析 "a,b" 格式时可能出现的错误。
#[derive(Debug, PartialEq)]
pub enum PairError {
    /// 字符串里没有逗号
    MissingComma,
    /// 逗号两边至少有一边不是合法整数
    BadNumber(ParseIntError),
}

/// 让 `?` 能把 `ParseIntError` 自动转换成 `PairError::BadNumber`。
impl From<ParseIntError> for PairError {
    fn from(e: ParseIntError) -> Self {
        PairError::BadNumber(e)
    }
}

/// 解析形如 "3, 4" 的字符串为 `(3, 4)`，两边的空白会被忽略。
/// 没有逗号时返回 `MissingComma`；数字不合法时用 `?` 让错误自动转换。
pub fn parse_pair(s: &str) -> Result<(i32, i32), PairError> {
    let (a, b) = s.split_once(',').ok_or(PairError::MissingComma)?;
    let a: i32 = a.trim().parse()?;
    let b: i32 = b.trim().parse()?;
    Ok((a, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pair_with_spaces() {
        assert_eq!(parse_pair("3, 4"), Ok((3, 4)));
    }

    #[test]
    fn missing_comma_is_error() {
        assert_eq!(parse_pair("34"), Err(PairError::MissingComma));
    }

    #[test]
    fn bad_number_is_error() {
        assert!(matches!(parse_pair("x,4"), Err(PairError::BadNumber(_))));
    }

    #[test]
    fn from_converts_parse_error() {
        let e = "x".parse::<i32>().unwrap_err();
        assert!(matches!(PairError::from(e), PairError::BadNumber(_)));
    }
}
