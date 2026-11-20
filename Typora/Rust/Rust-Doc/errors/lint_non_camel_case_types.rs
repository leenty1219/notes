// expect: warn:non_camel_case_types
// 编译错误博物馆 · lint non_camel_case_types · 类型名不是 UpperCamelCase
//
// 【心智模型】
// 与 non_snake_case 相同：命名约定由编译器检查。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_non_camel_case_types.rs
//   diff -u errors/lint_non_camel_case_types.rs errors/fixed/lint_non_camel_case_types.rs      # 对照修复版
//   bash tools/check_errors.sh lint_non_camel_case_types                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 rustc 警告 non_camel_case_types =====
pub struct my_type;

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_non_camel_case_types.rs 内容相同）。
pub mod fixed {
    pub struct MyType;
}
