// expect: E0449
// 编译错误博物馆 · E0449 · trait impl 里的方法不能写 pub
//
// 【心智模型】
// 如果 trait 是 pub 的，它的方法就是 pub 的；trait 是私有的，方法就私有。不存在例外。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0449_visibility_on_trait_impl.rs
//   diff -u errors/e0449_visibility_on_trait_impl.rs errors/fixed/e0449_visibility_on_trait_impl.rs      # 对照修复版
//   bash tools/check_errors.sh e0449_visibility_on_trait_impl                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0449） =====
pub trait T {
    fn a(&self);
}

pub struct S;

impl T for S {
    pub fn a(&self) {}
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0449_visibility_on_trait_impl.rs 内容相同）。
pub mod fixed {
    pub trait T {
        fn a(&self);
    }

    pub struct S;

    impl T for S {
        fn a(&self) {}
    }
}
