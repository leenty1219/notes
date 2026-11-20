// expect: warn:unused_parens
// 编译错误博物馆 · lint unused_parens · 多余的括号
//
// 【心智模型】
// Rust 的条件表达式不需要括号，花括号才是必需的。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_unused_parens.rs
//   diff -u errors/lint_unused_parens.rs errors/fixed/lint_unused_parens.rs      # 对照修复版
//   bash tools/check_errors.sh lint_unused_parens                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 rustc 警告 unused_parens =====
pub fn f(x: i32) -> i32 {
    if (x > 1) { 1 } else { 0 }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_unused_parens.rs 内容相同）。
pub mod fixed {
    pub fn f(x: i32) -> i32 {
        if x > 1 { 1 } else { 0 }
    }
}
