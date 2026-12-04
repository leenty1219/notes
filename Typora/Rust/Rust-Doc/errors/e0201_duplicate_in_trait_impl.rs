// expect: E0201
// 编译错误博物馆 · E0201 · trait impl 里重复定义了同一个方法
//
// 【心智模型】
// 与 E0592 类似，但发生在同一个 trait impl 内部。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0201_duplicate_in_trait_impl.rs
//   diff -u errors/e0201_duplicate_in_trait_impl.rs errors/fixed/e0201_duplicate_in_trait_impl.rs      # 对照修复版
//   bash tools/check_errors.sh e0201_duplicate_in_trait_impl                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0201） =====
pub struct S;

pub trait T {
    fn f(&self);
}

impl T for S {
    fn f(&self) {}
    fn f(&self) {}
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0201_duplicate_in_trait_impl.rs 内容相同）。
pub mod fixed {
    pub struct S;

    pub trait T {
        fn f(&self);
    }

    impl T for S {
        fn f(&self) {}
    }
}
