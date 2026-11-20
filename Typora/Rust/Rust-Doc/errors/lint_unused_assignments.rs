// expect: warn:unused_assignments
// 编译错误博物馆 · lint unused_assignments · 赋的值从未被读取
//
// 【心智模型】
// 这类赋值通常是逻辑错误：以为第一个赋值有用，其实马上被覆盖了。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_unused_assignments.rs
//   diff -u errors/lint_unused_assignments.rs errors/fixed/lint_unused_assignments.rs      # 对照修复版
//   bash tools/check_errors.sh lint_unused_assignments                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 rustc 警告 unused_assignments =====
pub fn f() -> i32 {
    let mut x = 1;
    x = 2;
    x
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_unused_assignments.rs 内容相同）。
pub mod fixed {
    pub fn f() -> i32 {
        let x = 2;
        x
    }
}
