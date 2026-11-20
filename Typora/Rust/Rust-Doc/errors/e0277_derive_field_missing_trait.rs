// expect: E0277
// 编译错误博物馆 · E0277 · derive 的前提：每个字段也要实现该 trait
//
// 【心智模型】
// derive 只是帮你写 `impl Clone for Outer { fn clone(&self) { Outer { i: self.i.clone() } } }`，里面调用的 `Inner::clone` 必须存在。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0277_derive_field_missing_trait.rs
//   diff -u errors/e0277_derive_field_missing_trait.rs errors/fixed/e0277_derive_field_missing_trait.rs      # 对照修复版
//   bash tools/check_errors.sh e0277_derive_field_missing_trait                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0277） =====
pub struct Inner;

#[derive(Clone)]
pub struct Outer {
    pub i: Inner,
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0277_derive_field_missing_trait.rs 内容相同）。
pub mod fixed {
    #[derive(Clone)]
    pub struct Inner;

    #[derive(Clone)]
    pub struct Outer {
        pub i: Inner,
    }
}
