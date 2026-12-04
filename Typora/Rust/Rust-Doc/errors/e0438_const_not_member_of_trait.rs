// expect: E0438
// 编译错误博物馆 · E0438 · impl 里多写了关联常量
//
// 【心智模型】
// 与 E0407、E0437 相同的规则，对象是 `const`。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0438_const_not_member_of_trait.rs
//   diff -u errors/e0438_const_not_member_of_trait.rs errors/fixed/e0438_const_not_member_of_trait.rs      # 对照修复版
//   bash tools/check_errors.sh e0438_const_not_member_of_trait                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0438） =====
pub trait A {}

pub struct S;

impl A for S {
    const X: i32 = 1;
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0438_const_not_member_of_trait.rs 内容相同）。
pub mod fixed {
    pub trait A {
        const X: i32;
    }

    pub struct S;

    impl A for S {
        const X: i32 = 1;
    }
}
