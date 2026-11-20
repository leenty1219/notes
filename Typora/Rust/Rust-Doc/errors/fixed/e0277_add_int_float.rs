// 修复版：对应 errors/e0277_add_int_float.rs（E0277）。
// 检查：bash tools/check_errors.sh e0277_add_int_float

pub fn mix() -> f64 {
    let a: i32 = 1;
    let b: f64 = 2.0;
    f64::from(a) + b
}
