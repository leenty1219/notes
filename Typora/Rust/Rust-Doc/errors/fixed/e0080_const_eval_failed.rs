// 修复版：对应 errors/e0080_const_eval_failed.rs（E0080）。
// 检查：bash tools/check_errors.sh e0080_const_eval_failed

pub const X: u16 = 255 + 1;
