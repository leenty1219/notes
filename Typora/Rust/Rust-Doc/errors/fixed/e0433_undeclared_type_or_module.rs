// 修复版：对应 errors/e0433_undeclared_type_or_module.rs（E0433）。
// 检查：bash tools/check_errors.sh e0433_undeclared_type_or_module

use std::collections::HashMap;

pub fn make() -> usize {
    let m = HashMap::<i32, i32>::new();
    m.len()
}
