// 修复版：对应 errors/e0107_wrong_generic_count.rs（E0107）。
// 检查：bash tools/check_errors.sh e0107_wrong_generic_count

pub fn f(_x: Option<i32>) {}
