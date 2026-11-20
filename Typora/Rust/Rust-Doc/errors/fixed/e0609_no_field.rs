// 修复版：对应 errors/e0609_no_field.rs（E0609）。
// 检查：bash tools/check_errors.sh e0609_no_field

pub struct P {
    pub x: i32,
}

pub fn get(p: &P) -> i32 {
    p.x
}
