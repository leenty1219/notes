// expect: E0119
// 编译错误博物馆 · E0119 · 两个 impl 重叠
//
// 【心智模型】
// Rust 要求任何类型对某个 trait 至多有一个实现，否则调用时不知道选哪个（目前没有"特化"这一稳定特性）。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0119_conflicting_impls.rs
//   diff -u errors/e0119_conflicting_impls.rs errors/fixed/e0119_conflicting_impls.rs      # 对照修复版
//   bash tools/check_errors.sh e0119_conflicting_impls                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0119） =====
pub trait Hello {}

impl<T> Hello for T {}

impl Hello for i32 {}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0119_conflicting_impls.rs 内容相同）。
pub mod fixed {
    pub trait Hello {}

    impl Hello for i32 {}

    impl Hello for String {}
}
