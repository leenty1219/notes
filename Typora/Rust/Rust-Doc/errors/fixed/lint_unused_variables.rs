// 修复版：对应 errors/lint_unused_variables.rs（lint unused_variables）。
// 检查：bash tools/check_errors.sh lint_unused_variables

pub fn f(a: i32) -> i32 {
    let doubled = a * 2;
    doubled
}
