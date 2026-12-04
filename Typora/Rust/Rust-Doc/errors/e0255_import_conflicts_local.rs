// expect: E0255
// 编译错误博物馆 · E0255 · 导入的名字与本地定义冲突
//
// 【心智模型】
// 与 E0252 同理，只是撞车的一方是本地定义。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0255_import_conflicts_local.rs
//   diff -u errors/e0255_import_conflicts_local.rs errors/fixed/e0255_import_conflicts_local.rs      # 对照修复版
//   bash tools/check_errors.sh e0255_import_conflicts_local                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0255） =====
use std::collections::HashMap;

pub struct HashMap;

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0255_import_conflicts_local.rs 内容相同）。
pub mod fixed {
    use std::collections::HashMap as StdHashMap;

    pub struct HashMap;

    pub fn make() -> StdHashMap<i32, i32> {
        StdHashMap::new()
    }
}
