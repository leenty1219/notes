// 修复版：对应 errors/lint_clippy_let_and_return.rs（clippy let_and_return）。
// 检查：bash tools/check_errors.sh lint_clippy_let_and_return

pub fn f(a: i32) -> i32 {
    a + 1
}
