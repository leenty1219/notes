// 修复版：对应 errors/e0423_struct_called_as_function.rs（E0423）。
// 检查：bash tools/check_errors.sh e0423_struct_called_as_function

pub struct P {
    pub x: i32,
}

pub fn make() -> P {
    P { x: 1 }
}
