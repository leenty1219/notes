// 修复版：对应 errors/lint_clippy_needless_bool.rs（clippy needless_bool）。
// 检查：bash tools/check_errors.sh lint_clippy_needless_bool

pub fn big(x: i32) -> bool {
    x > 1
}
