// 修复版：对应 errors/e0191_missing_assoc_type.rs（E0191）。
// 检查：bash tools/check_errors.sh e0191_missing_assoc_type

pub fn f(_i: Box<dyn Iterator<Item = i32>>) {}
