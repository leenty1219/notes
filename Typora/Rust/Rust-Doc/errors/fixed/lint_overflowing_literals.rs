// 修复版：对应 errors/lint_overflowing_literals.rs（无错误码）。
// 检查：bash tools/check_errors.sh lint_overflowing_literals

pub fn f() -> u16 {
    256
}
