// 修复版：对应 errors/lint_unused_mut.rs（lint unused_mut）。
// 检查：bash tools/check_errors.sh lint_unused_mut

pub fn f() -> i32 {
    let x = 5;
    x + 1
}
