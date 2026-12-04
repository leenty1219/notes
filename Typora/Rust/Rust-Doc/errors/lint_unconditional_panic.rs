// expect: msg:this operation will panic at runtime
// 编译错误博物馆 · 无错误码 · 编译期就能确定会越界
//
// 【心智模型】
// 数组长度和下标都是常量，编译器当场算出必定 panic，直接拒绝。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_unconditional_panic.rs
//   diff -u errors/lint_unconditional_panic.rs errors/fixed/lint_unconditional_panic.rs      # 对照修复版
//   bash tools/check_errors.sh lint_unconditional_panic                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（无错误码，错误信息含 “this operation will panic at runtime”） =====
pub fn f() -> i32 {
    let a = [1, 2, 3];
    a[5]
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_unconditional_panic.rs 内容相同）。
pub mod fixed {
    pub fn f() -> i32 {
        let a = [1, 2, 3];
        a[2]
    }
}
