// expect: E0199
// 编译错误博物馆 · E0199 · 对安全 trait 写了 unsafe impl
//
// 【心智模型】
// unsafe impl 只用于契约依赖不变量的 unsafe trait；多余的 unsafe 会误导读者。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0199_unsafe_impl_of_safe_trait.rs
//   diff -u errors/e0199_unsafe_impl_of_safe_trait.rs errors/fixed/e0199_unsafe_impl_of_safe_trait.rs      # 对照修复版
//   bash tools/check_errors.sh e0199_unsafe_impl_of_safe_trait                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0199） =====
pub trait Foo {}

pub struct S;

unsafe impl Foo for S {}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0199_unsafe_impl_of_safe_trait.rs 内容相同）。
pub mod fixed {
    pub trait Foo {}

    pub struct S;

    impl Foo for S {}
}
