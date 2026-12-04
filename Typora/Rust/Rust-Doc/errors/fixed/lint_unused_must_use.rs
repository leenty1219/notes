// 修复版：对应 errors/lint_unused_must_use.rs（lint unused_must_use）。
// 检查：bash tools/check_errors.sh lint_unused_must_use

pub fn demo() -> i32 {
    "5".parse::<i32>().unwrap_or(0)
}
