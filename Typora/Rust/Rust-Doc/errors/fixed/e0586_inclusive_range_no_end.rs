// 修复版：对应 errors/e0586_inclusive_range_no_end.rs（E0586）。
// 检查：bash tools/check_errors.sh e0586_inclusive_range_no_end

pub fn tail(v: &[i32]) -> &[i32] {
    &v[1..]
}
