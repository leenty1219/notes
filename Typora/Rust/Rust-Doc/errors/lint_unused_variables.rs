// expect: warn:unused_variables
// 编译错误博物馆 · lint unused_variables · 变量从未被使用
//
// 【心智模型】
// 没用的变量多半是 bug 的征兆（拼错名字、忘记返回）。以 `_` 开头的名字告诉编译器"我有意不用"。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_unused_variables.rs
//   diff -u errors/lint_unused_variables.rs errors/fixed/lint_unused_variables.rs      # 对照修复版
//   bash tools/check_errors.sh lint_unused_variables                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 rustc 警告 unused_variables =====
pub fn f(a: i32) -> i32 {
    let doubled = a * 2;
    a
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_unused_variables.rs 内容相同）。
pub mod fixed {
    pub fn f(a: i32) -> i32 {
        let doubled = a * 2;
        doubled
    }
}
