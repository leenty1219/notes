// 修复版：对应 errors/e0425_unknown_type.rs（E0425）。
// 检查：bash tools/check_errors.sh e0425_unknown_type

pub fn len(x: String) -> usize {
    x.len()
}
