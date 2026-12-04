//! 练习：结构体更新语法与元组结构体（Struct Update Syntax and Tuple Structs）
//!
//! 先读：`docs/ch05-structs.md` 的 5.1 节「结构体更新语法」和「元组结构体」。

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Settings {
    pub volume: u8,
    pub muted: bool,
    pub theme: String,
}

#[derive(Debug, PartialEq)]
pub struct Color(pub u8, pub u8, pub u8);

/// 返回静音（`muted` 为 true）的设置，主题为 `theme`，其他字段使用默认值。
/// 提示：用结构体更新语法 `..Default::default()`，不要逐个字段写。
pub fn muted_with_theme(theme: &str) -> Settings {
    Settings {
        muted: true,
        theme: theme.to_string(),
        ..Default::default()
    }
}

/// 把颜色转成小写十六进制写法，例如 `Color(255, 0, 16)` 得到 "#ff0010"。
pub fn to_hex(c: &Color) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_syntax_keeps_defaults() {
        let s = muted_with_theme("dark");
        assert!(s.muted);
        assert_eq!(s.theme, "dark");
        assert_eq!(s.volume, 0);
    }

    #[test]
    fn hex_is_lowercase_and_padded() {
        assert_eq!(to_hex(&Color(255, 0, 16)), "#ff0010");
        assert_eq!(to_hex(&Color(1, 2, 3)), "#010203");
    }
}
