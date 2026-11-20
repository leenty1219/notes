// 修复版：对应 errors/e0308_semicolon_returns_unit.rs（E0308）。
// 检查：bash tools/check_errors.sh e0308_semicolon_returns_unit

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
