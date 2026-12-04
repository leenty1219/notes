// expect: E0200
// 编译错误博物馆 · E0200 · unsafe trait 必须用 unsafe impl 实现
//
// 【心智模型】
// 有些 trait（Send、Sync、自定义的 Zeroable）依赖编译器检查不了的不变量，实现者写 `unsafe impl` 表示"我保证这些不变量成立"。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0200_unsafe_trait_needs_unsafe_impl.rs
//   diff -u errors/e0200_unsafe_trait_needs_unsafe_impl.rs errors/fixed/e0200_unsafe_trait_needs_unsafe_impl.rs      # 对照修复版
//   bash tools/check_errors.sh e0200_unsafe_trait_needs_unsafe_impl                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0200） =====
pub unsafe trait Zeroable {}

pub struct S;

impl Zeroable for S {}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0200_unsafe_trait_needs_unsafe_impl.rs 内容相同）。
pub mod fixed {
    pub unsafe trait Zeroable {}

    pub struct S;

    // SAFETY: S 没有字段，全零就是合法值。
    unsafe impl Zeroable for S {}
}
