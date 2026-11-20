// 修复版：对应 errors/lint_clippy_unwrap_or_default.rs（clippy unwrap_or_default）。
// 检查：bash tools/check_errors.sh lint_clippy_unwrap_or_default

pub fn name(o: Option<String>) -> String {
    o.unwrap_or_default()
}
