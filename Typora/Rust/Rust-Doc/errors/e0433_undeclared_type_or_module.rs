// expect: E0433
// 编译错误博物馆 · E0433 · 路径的第一段无法解析
//
// 【心智模型】
// Rust 的 prelude 只包含最常用的一小撮名字（Vec、String、Option、Result…），HashMap 不在其中，必须显式导入。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0433_undeclared_type_or_module.rs
//   diff -u errors/e0433_undeclared_type_or_module.rs errors/fixed/e0433_undeclared_type_or_module.rs      # 对照修复版
//   bash tools/check_errors.sh e0433_undeclared_type_or_module                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0433） =====
pub fn make() -> usize {
    let m = HashMap::<i32, i32>::new();
    m.len()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0433_undeclared_type_or_module.rs 内容相同）。
pub mod fixed {
    use std::collections::HashMap;

    pub fn make() -> usize {
        let m = HashMap::<i32, i32>::new();
        m.len()
    }
}
