// 修复版：对应 errors/e0599_method_not_found.rs（E0599）。
// 检查：bash tools/check_errors.sh e0599_method_not_found

pub fn count(v: Vec<i32>) -> usize {
    v.len()
}
