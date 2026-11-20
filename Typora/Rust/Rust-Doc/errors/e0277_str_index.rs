// expect: E0277
// 编译错误博物馆 · E0277 · 用整数下标取字符串里的字符
//
// 【心智模型】
// Rust 的字符串是 UTF-8 字节序列，一个"字"可能占 1–4 字节。`s[i]` 到底该返回字节、码点还是字形？语言选择让你显式说明。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0277_str_index.rs
//   diff -u errors/e0277_str_index.rs errors/fixed/e0277_str_index.rs      # 对照修复版
//   bash tools/check_errors.sh e0277_str_index                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0277） =====
pub fn first_char(s: &str) -> char {
    s[0]
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0277_str_index.rs 内容相同）。
pub mod fixed {
    pub fn first_char(s: &str) -> Option<char> {
        s.chars().next()
    }
}
