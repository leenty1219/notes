// expect: E0599
// 编译错误博物馆 · E0599 · 方法来自一个没有引入作用域的 trait
//
// 【心智模型】
// trait 方法不是类型的"固有"方法，Rust 要求你在当前作用域里导入 trait，避免来自不同库的同名方法互相冲突。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0599_trait_not_in_scope.rs
//   diff -u errors/e0599_trait_not_in_scope.rs errors/fixed/e0599_trait_not_in_scope.rs      # 对照修复版
//   bash tools/check_errors.sh e0599_trait_not_in_scope                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0599） =====
pub fn demo(buf: &mut Vec<u8>) {
    buf.write_all(b"x").unwrap();
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0599_trait_not_in_scope.rs 内容相同）。
pub mod fixed {
    use std::io::Write;

    pub fn demo(buf: &mut Vec<u8>) {
        buf.write_all(b"x").unwrap();
    }
}
