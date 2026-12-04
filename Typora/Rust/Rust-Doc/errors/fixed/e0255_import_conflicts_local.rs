// 修复版：对应 errors/e0255_import_conflicts_local.rs（E0255）。
// 检查：bash tools/check_errors.sh e0255_import_conflicts_local

use std::collections::HashMap as StdHashMap;

pub struct HashMap;

pub fn make() -> StdHashMap<i32, i32> {
    StdHashMap::new()
}
