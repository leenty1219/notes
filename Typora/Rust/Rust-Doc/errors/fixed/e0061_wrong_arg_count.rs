// 修复版：对应 errors/e0061_wrong_arg_count.rs（E0061）。
// 检查：bash tools/check_errors.sh e0061_wrong_arg_count

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn demo() -> i32 {
    add(1, 2)
}
