// expect: warn:unsafe_op_in_unsafe_fn
// 编译错误博物馆 · lint unsafe_op_in_unsafe_fn · unsafe fn 的函数体不再自动是 unsafe 块
//
// 【心智模型】
// 签名上的 `unsafe` 表示"调用者要担保"，函数体里的 `unsafe {}` 表示"实现者在这里做了危险的事"，两者含义不同，不应合并。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_unsafe_op_in_unsafe_fn.rs
//   diff -u errors/lint_unsafe_op_in_unsafe_fn.rs errors/fixed/lint_unsafe_op_in_unsafe_fn.rs      # 对照修复版
//   bash tools/check_errors.sh lint_unsafe_op_in_unsafe_fn                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 rustc 警告 unsafe_op_in_unsafe_fn =====
pub unsafe fn read(p: *const i32) -> i32 {
    *p
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_unsafe_op_in_unsafe_fn.rs 内容相同）。
pub mod fixed {
    pub unsafe fn read(p: *const i32) -> i32 {
        // SAFETY: 调用者保证 p 有效。
        unsafe { *p }
    }
}
