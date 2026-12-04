//! 练习：编写测试（Writing Tests）
//!
//! 先读：`docs/ch11-testing.md` 的 11.1 节（测试函数、`assert!`、`assert_eq!`、在测试中使用 `Result`）。

/// 忽略大小写和非字母数字字符后，判断是否为回文。例："A man, a plan, a canal: Panama" 是回文。
/// 空字符串视为回文。只需处理 ASCII 字符。
pub fn is_palindrome(s: &str) -> bool {
    let chars: Vec<char> = s
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    chars.iter().eq(chars.iter().rev())
}

/// 整数除法。除数为 0 时返回 `Err("division by zero")`。
pub fn checked_div(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err("division by zero".to_string())
    } else {
        Ok(a / b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palindromes_ignore_case_and_punctuation() {
        assert!(is_palindrome("A man, a plan, a canal: Panama"));
        assert!(is_palindrome(""));
    }

    #[test]
    fn non_palindrome() {
        assert!(!is_palindrome("hello"));
    }

    #[test]
    fn division_ok_and_error() {
        assert_eq!(checked_div(10, 2), Ok(5));
        assert!(checked_div(1, 0).is_err());
    }

    #[test]
    fn result_return_type_in_test() -> Result<(), String> {
        let q = checked_div(9, 3)?;
        assert_eq!(q, 3);
        Ok(())
    }
}
