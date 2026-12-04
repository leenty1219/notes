// expect: E0592
// 编译错误博物馆 · E0592 · 固有方法重复定义
//
// 【心智模型】
// 固有方法名在类型上必须唯一，不允许重载。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0592_duplicate_inherent_method.rs
//   diff -u errors/e0592_duplicate_inherent_method.rs errors/fixed/e0592_duplicate_inherent_method.rs      # 对照修复版
//   bash tools/check_errors.sh e0592_duplicate_inherent_method                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0592） =====
pub struct S;

impl S {
    pub fn f() {}
}

impl S {
    pub fn f() {}
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0592_duplicate_inherent_method.rs 内容相同）。
pub mod fixed {
    pub struct S;

    impl S {
        pub fn f() {}
    }

    impl S {
        pub fn g() {}
    }
}
