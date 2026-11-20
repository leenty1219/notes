// 修复版：对应 errors/lint_clippy_len_zero.rs（clippy len_zero）。
// 检查：bash tools/check_errors.sh lint_clippy_len_zero

pub fn empty(v: &[i32]) -> bool {
    v.is_empty()
}
