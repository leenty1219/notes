// expect: E0599
// 编译错误博物馆 · E0599 · 泛型 T 上没有这个方法
//
// 【心智模型】
// 泛型函数里 T 只拥有约束中列出的能力。没写 `T: Display` 就等于"不能转成字符串"。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0599_generic_method.rs
//   diff -u errors/e0599_generic_method.rs errors/fixed/e0599_generic_method.rs      # 对照修复版
//   bash tools/check_errors.sh e0599_generic_method                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0599） =====
pub fn show<T>(x: T) -> String {
    x.to_string()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0599_generic_method.rs 内容相同）。
pub mod fixed {
    pub fn show<T: std::fmt::Display>(x: T) -> String {
        x.to_string()
    }
}
