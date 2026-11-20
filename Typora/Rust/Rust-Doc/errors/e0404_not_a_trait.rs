// expect: E0404
// 编译错误博物馆 · E0404 · impl ... for 后面的名字不是 trait
//
// 【心智模型】
// 固有 impl 写 `impl Type {}`，trait impl 写 `impl Trait for Type {}`。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0404_not_a_trait.rs
//   diff -u errors/e0404_not_a_trait.rs errors/fixed/e0404_not_a_trait.rs      # 对照修复版
//   bash tools/check_errors.sh e0404_not_a_trait                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0404） =====
pub struct Foo;
pub struct Bar;

impl Foo for Bar {}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0404_not_a_trait.rs 内容相同）。
pub mod fixed {
    pub trait Foo {}
    pub struct Bar;

    impl Foo for Bar {}
}
