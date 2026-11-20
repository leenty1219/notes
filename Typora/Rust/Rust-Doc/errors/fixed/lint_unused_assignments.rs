// 修复版：对应 errors/lint_unused_assignments.rs（lint unused_assignments）。
// 检查：bash tools/check_errors.sh lint_unused_assignments

pub fn f() -> i32 {
    let x = 2;
    x
}
