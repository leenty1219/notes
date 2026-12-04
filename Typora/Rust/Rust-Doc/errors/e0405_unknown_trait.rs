// expect: E0405
// 编译错误博物馆 · E0405 · 找不到这个 trait
//
// 【心智模型】
// 名字解析发生在类型检查之前。trait 名和类型名一样，需要路径或 `use`。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0405_unknown_trait.rs
//   diff -u errors/e0405_unknown_trait.rs errors/fixed/e0405_unknown_trait.rs      # 对照修复版
//   bash tools/check_errors.sh e0405_unknown_trait                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0405） =====
pub fn show<T: Displey>(_x: T) {}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0405_unknown_trait.rs 内容相同）。
pub mod fixed {
    use std::fmt::Display;

    pub fn show<T: Display>(_x: T) {}
}
