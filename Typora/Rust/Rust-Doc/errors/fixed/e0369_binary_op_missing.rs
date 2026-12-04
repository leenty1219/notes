// 修复版：对应 errors/e0369_binary_op_missing.rs（E0369）。
// 检查：bash tools/check_errors.sh e0369_binary_op_missing

#[derive(PartialEq)]
pub struct P {
    pub x: i32,
}

pub fn same(a: &P, b: &P) -> bool {
    a == b
}
