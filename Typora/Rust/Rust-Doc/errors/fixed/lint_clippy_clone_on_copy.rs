// 修复版：对应 errors/lint_clippy_clone_on_copy.rs（clippy clone_on_copy）。
// 检查：bash tools/check_errors.sh lint_clippy_clone_on_copy

pub fn f(x: i32) -> i32 {
    x
}
