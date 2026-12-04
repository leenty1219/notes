// 修复版：对应 errors/e0403_duplicate_generic_param.rs（E0403）。
// 检查：bash tools/check_errors.sh e0403_duplicate_generic_param

pub fn pair<T, U>(_a: T, _b: U) {}
