// 修复版：对应 errors/lint_unconditional_panic.rs（无错误码）。
// 检查：bash tools/check_errors.sh lint_unconditional_panic

pub fn f() -> i32 {
    let a = [1, 2, 3];
    a[2]
}
