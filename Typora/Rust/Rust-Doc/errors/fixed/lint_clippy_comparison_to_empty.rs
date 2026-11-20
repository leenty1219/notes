// 修复版：对应 errors/lint_clippy_comparison_to_empty.rs（clippy comparison_to_empty）。
// 检查：bash tools/check_errors.sh lint_clippy_comparison_to_empty

pub fn blank(s: &str) -> bool {
    s.is_empty()
}
