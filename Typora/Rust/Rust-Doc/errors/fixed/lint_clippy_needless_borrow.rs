// 修复版：对应 errors/lint_clippy_needless_borrow.rs（clippy needless_borrow）。
// 检查：bash tools/check_errors.sh lint_clippy_needless_borrow

fn g(s: &str) -> usize {
    s.len()
}

pub fn f(s: &str) -> usize {
    g(s)
}
