// expect: E0432
// 编译错误博物馆 · E0432 · use 的路径不存在
//
// 【心智模型】
// `use` 在编译早期解析，每一段路径都必须真实存在且对当前位置可见。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0432_unresolved_import.rs
//   diff -u errors/e0432_unresolved_import.rs errors/fixed/e0432_unresolved_import.rs      # 对照修复版
//   bash tools/check_errors.sh e0432_unresolved_import                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0432） =====
use std::collections::HashMapp;

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0432_unresolved_import.rs 内容相同）。
pub mod fixed {
    use std::collections::HashMap;

    pub fn make() -> HashMap<i32, i32> {
        HashMap::new()
    }
}
