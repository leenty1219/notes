// expect: E0225
// 编译错误博物馆 · E0225 · dyn 里不能同时放两个普通 trait
//
// 【心智模型】
// trait object 需要一张虚表(vtable)，多个 trait 的虚表无法简单合并。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0225_multiple_non_auto_traits.rs
//   diff -u errors/e0225_multiple_non_auto_traits.rs errors/fixed/e0225_multiple_non_auto_traits.rs      # 对照修复版
//   bash tools/check_errors.sh e0225_multiple_non_auto_traits                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0225） =====
use std::fmt::{Debug, Display};

pub fn show(_x: Box<dyn Display + Debug>) {}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0225_multiple_non_auto_traits.rs 内容相同）。
pub mod fixed {
    use std::fmt::{Debug, Display};

    pub trait Both: Display + Debug {}

    impl<T: Display + Debug> Both for T {}

    pub fn show(_x: Box<dyn Both>) {}
}
