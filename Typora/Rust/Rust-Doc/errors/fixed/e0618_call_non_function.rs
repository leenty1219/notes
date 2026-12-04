// 修复版：对应 errors/e0618_call_non_function.rs（E0618）。
// 检查：bash tools/check_errors.sh e0618_call_non_function

pub fn demo() -> i32 {
    let x = || 1;
    x()
}
