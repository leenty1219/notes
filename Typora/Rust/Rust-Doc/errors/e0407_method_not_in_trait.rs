// expect: E0407
// 编译错误博物馆 · E0407 · impl 里写了 trait 里没有的方法
//
// 【心智模型】
// trait impl 是对契约的履行，不能夹带私货。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0407_method_not_in_trait.rs
//   diff -u errors/e0407_method_not_in_trait.rs errors/fixed/e0407_method_not_in_trait.rs      # 对照修复版
//   bash tools/check_errors.sh e0407_method_not_in_trait                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0407） =====
pub trait A {
    fn a(&self);
}

pub struct S;

impl A for S {
    fn a(&self) {}
    fn b(&self) {}
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0407_method_not_in_trait.rs 内容相同）。
pub mod fixed {
    pub trait A {
        fn a(&self);
    }

    pub struct S;

    impl A for S {
        fn a(&self) {}
    }

    impl S {
        pub fn b(&self) {}
    }
}
