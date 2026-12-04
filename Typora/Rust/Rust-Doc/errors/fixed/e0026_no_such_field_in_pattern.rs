// 修复版：对应 errors/e0026_no_such_field_in_pattern.rs（E0026）。
// 检查：bash tools/check_errors.sh e0026_no_such_field_in_pattern

pub struct P {
    pub x: i32,
}

pub fn get(p: P) -> i32 {
    let P { x } = p;
    x
}
