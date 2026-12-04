// expect: warn:non_snake_case
// 编译错误博物馆 · lint non_snake_case · 函数/变量名不是 snake_case
//
// 【心智模型】
// 命名风格是社区约定的一部分，编译器直接帮你检查。类型、trait、枚举变体用 UpperCamelCase，常量用 SCREAMING_SNAKE_CASE。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_non_snake_case.rs
//   diff -u errors/lint_non_snake_case.rs errors/fixed/lint_non_snake_case.rs      # 对照修复版
//   bash tools/check_errors.sh lint_non_snake_case                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 rustc 警告 non_snake_case =====
pub fn MyFunc() {}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_non_snake_case.rs 内容相同）。
pub mod fixed {
    pub fn my_func() {}
}
