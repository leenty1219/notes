// 修复版：对应 errors/e0027_missing_fields_in_pattern.rs（E0027）。
// 检查：bash tools/check_errors.sh e0027_missing_fields_in_pattern

pub struct P {
    pub x: i32,
    pub y: i32,
}

pub fn get(p: P) -> i32 {
    let P { x, .. } = p;
    x
}
