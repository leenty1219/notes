// 修复版：对应 errors/e0605_invalid_cast.rs（E0605）。
// 检查：bash tools/check_errors.sh e0605_invalid_cast

pub fn to_num(s: String) -> i32 {
    s.parse().unwrap_or(0)
}
