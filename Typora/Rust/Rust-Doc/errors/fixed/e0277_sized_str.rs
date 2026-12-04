// 修复版：对应 errors/e0277_sized_str.rs（E0277）。
// 检查：bash tools/check_errors.sh e0277_sized_str

pub fn show(s: &str) -> usize {
    s.len()
}
