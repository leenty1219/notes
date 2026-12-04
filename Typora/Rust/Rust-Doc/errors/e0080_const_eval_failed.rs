// expect: E0080
// 编译错误博物馆 · E0080 · 常量求值失败
//
// 【心智模型】
// 常量表达式由编译器当场执行；如果运行到会 panic，就直接报错，不会等到运行时。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0080_const_eval_failed.rs
//   diff -u errors/e0080_const_eval_failed.rs errors/fixed/e0080_const_eval_failed.rs      # 对照修复版
//   bash tools/check_errors.sh e0080_const_eval_failed                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0080） =====
pub const X: u8 = 255 + 1;

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0080_const_eval_failed.rs 内容相同）。
pub mod fixed {
    pub const X: u16 = 255 + 1;
}
