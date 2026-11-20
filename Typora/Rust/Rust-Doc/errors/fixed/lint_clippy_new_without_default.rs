// 修复版：对应 errors/lint_clippy_new_without_default.rs（clippy new_without_default）。
// 检查：bash tools/check_errors.sh lint_clippy_new_without_default

#[derive(Default)]
pub struct S {
    pub n: i32,
}

impl S {
    pub fn new() -> S {
        S::default()
    }
}
