// 修复版：对应 errors/e0063_missing_struct_field.rs（E0063）。
// 检查：bash tools/check_errors.sh e0063_missing_struct_field

#[derive(Default)]
pub struct P {
    pub x: i32,
    pub y: i32,
}

pub fn make() -> P {
    P {
        x: 1,
        ..Default::default()
    }
}
