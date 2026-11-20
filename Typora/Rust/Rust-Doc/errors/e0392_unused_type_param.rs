// expect: E0392
// 编译错误博物馆 · E0392 · 类型参数没有被使用
//
// 【心智模型】
// 编译器需要 T 来判断型变（variance）和 drop 检查，没出现在字段里它就无从判断。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0392_unused_type_param.rs
//   diff -u errors/e0392_unused_type_param.rs errors/fixed/e0392_unused_type_param.rs      # 对照修复版
//   bash tools/check_errors.sh e0392_unused_type_param                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0392） =====
pub struct Wrapper<T> {
    pub n: i32,
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0392_unused_type_param.rs 内容相同）。
pub mod fixed {
    use std::marker::PhantomData;

    pub struct Wrapper<T> {
        pub n: i32,
        pub _marker: PhantomData<T>,
    }
}
