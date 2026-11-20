// 修复版：对应 errors/e0015_non_const_fn_in_const.rs（E0015）。
// 检查：bash tools/check_errors.sh e0015_non_const_fn_in_const

pub const NAME: &str = "x";
