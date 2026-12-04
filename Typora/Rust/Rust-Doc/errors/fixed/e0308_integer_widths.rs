// 修复版：对应 errors/e0308_integer_widths.rs（E0308）。
// 检查：bash tools/check_errors.sh e0308_integer_widths

pub fn widen(a: i32) -> i64 {
    let b: i64 = i64::from(a);
    b
}
