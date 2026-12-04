// 修复版：对应 errors/lint_mismatched_lifetime_syntaxes.rs（lint mismatched_lifetime_syntaxes）。
// 检查：bash tools/check_errors.sh lint_mismatched_lifetime_syntaxes

pub fn chars(s: &str) -> std::str::Chars<'_> {
    s.chars()
}
