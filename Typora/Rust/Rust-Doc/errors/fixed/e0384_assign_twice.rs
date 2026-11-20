// 修复版：对应 errors/e0384_assign_twice.rs（E0384）。
// 检查：bash tools/check_errors.sh e0384_assign_twice

pub fn demo() -> i32 {
    let mut x = 1;
    x += 1;
    x
}
