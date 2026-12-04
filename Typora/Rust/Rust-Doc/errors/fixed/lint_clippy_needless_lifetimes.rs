// 修复版：对应 errors/lint_clippy_needless_lifetimes.rs（clippy needless_lifetimes）。
// 检查：bash tools/check_errors.sh lint_clippy_needless_lifetimes

pub fn first(x: &str) -> &str {
    &x[..1]
}
