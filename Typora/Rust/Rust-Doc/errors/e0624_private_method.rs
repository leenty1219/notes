// expect: E0624
// 编译错误博物馆 · E0624 · 调用了私有方法
//
// 【心智模型】
// 与 E0603 同理，对象是方法。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0624_private_method.rs
//   diff -u errors/e0624_private_method.rs errors/fixed/e0624_private_method.rs      # 对照修复版
//   bash tools/check_errors.sh e0624_private_method                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0624） =====
pub mod m {
    pub struct S;

    impl S {
        fn hidden(&self) {}
    }
}

pub fn call(s: &m::S) {
    s.hidden();
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0624_private_method.rs 内容相同）。
pub mod fixed {
    pub mod m {
        pub struct S;

        impl S {
            pub fn hidden(&self) {}
        }
    }

    pub fn call(s: &m::S) {
        s.hidden();
    }
}
