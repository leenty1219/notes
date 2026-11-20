// 修复版：对应 errors/e0604_cast_to_char.rs（E0604）。
// 检查：bash tools/check_errors.sh e0604_cast_to_char

pub fn to_char(x: u32) -> char {
    char::from_u32(x).unwrap_or('?')
}
