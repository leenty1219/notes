// expect: E0053
// 编译错误博物馆 · E0053 · impl 里方法签名和 trait 声明不一致
//
// 【心智模型】
// 调用者按 trait 的签名使用，实现者不能偷偷换签名。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0053_incompatible_signature.rs
//   diff -u errors/e0053_incompatible_signature.rs errors/fixed/e0053_incompatible_signature.rs      # 对照修复版
//   bash tools/check_errors.sh e0053_incompatible_signature                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0053） =====
pub trait T {
    fn f(&self, x: i32);
}

pub struct S;

impl T for S {
    fn f(&self, _x: u32) {}
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0053_incompatible_signature.rs 内容相同）。
pub mod fixed {
    pub trait T {
        fn f(&self, x: i32);
    }

    pub struct S;

    impl T for S {
        fn f(&self, _x: i32) {}
    }
}
