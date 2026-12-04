// 修复版：对应 errors/e0262_invalid_lifetime_name.rs（E0262）。
// 检查：bash tools/check_errors.sh e0262_invalid_lifetime_name

pub fn show(x: &'static str) -> usize {
    x.len()
}
