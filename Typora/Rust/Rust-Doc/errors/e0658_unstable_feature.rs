// expect: E0658
// 编译错误博物馆 · E0658 · 使用了尚未稳定的特性
//
// 【心智模型】
// Rust 的稳定性承诺：stable 上能编译的代码永远不会被破坏，所以实验特性必须在 nightly + `#![feature(..)]` 下使用。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0658_unstable_feature.rs
//   diff -u errors/e0658_unstable_feature.rs errors/fixed/e0658_unstable_feature.rs      # 对照修复版
//   bash tools/check_errors.sh e0658_unstable_feature                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0658） =====
pub type Never = !;

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0658_unstable_feature.rs 内容相同）。
pub mod fixed {
    pub type Never = std::convert::Infallible;
}
