// expect: warn:mismatched_lifetime_syntaxes
// 编译错误博物馆 · lint mismatched_lifetime_syntaxes · 生命周期写法前后不一致
//
// 【心智模型】
// Chars 带一个生命周期参数，但写成 `Chars` 把它藏起来了。`'_` 把它明摆出来，读者一眼就知道返回值借自输入。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_mismatched_lifetime_syntaxes.rs
//   diff -u errors/lint_mismatched_lifetime_syntaxes.rs errors/fixed/lint_mismatched_lifetime_syntaxes.rs      # 对照修复版
//   bash tools/check_errors.sh lint_mismatched_lifetime_syntaxes                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 rustc 警告 mismatched_lifetime_syntaxes =====
pub fn chars(s: &str) -> std::str::Chars {
    s.chars()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_mismatched_lifetime_syntaxes.rs 内容相同）。
pub mod fixed {
    pub fn chars(s: &str) -> std::str::Chars<'_> {
        s.chars()
    }
}
