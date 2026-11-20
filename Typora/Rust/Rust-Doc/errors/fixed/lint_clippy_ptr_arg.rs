// 修复版：对应 errors/lint_clippy_ptr_arg.rs（clippy ptr_arg）。
// 检查：bash tools/check_errors.sh lint_clippy_ptr_arg

pub fn count(v: &[i32]) -> usize {
    v.len()
}
