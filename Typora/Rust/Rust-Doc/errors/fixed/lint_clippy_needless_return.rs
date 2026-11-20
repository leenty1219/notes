// 修复版：对应 errors/lint_clippy_needless_return.rs（clippy needless_return）。
// 检查：bash tools/check_errors.sh lint_clippy_needless_return

pub fn f() -> i32 {
    1
}
