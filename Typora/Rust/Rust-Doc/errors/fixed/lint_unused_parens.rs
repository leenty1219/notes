// 修复版：对应 errors/lint_unused_parens.rs（lint unused_parens）。
// 检查：bash tools/check_errors.sh lint_unused_parens

pub fn f(x: i32) -> i32 {
    if x > 1 { 1 } else { 0 }
}
