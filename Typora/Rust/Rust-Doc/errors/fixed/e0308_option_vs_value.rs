// 修复版：对应 errors/e0308_option_vs_value.rs（E0308）。
// 检查：bash tools/check_errors.sh e0308_option_vs_value

pub fn first(v: &[i32]) -> i32 {
    v.first().copied().unwrap_or(0)
}
