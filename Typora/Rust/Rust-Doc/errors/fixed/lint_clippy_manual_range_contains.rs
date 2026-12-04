// 修复版：对应 errors/lint_clippy_manual_range_contains.rs（clippy manual_range_contains）。
// 检查：bash tools/check_errors.sh lint_clippy_manual_range_contains

pub fn in_range(x: i32) -> bool {
    (1..=10).contains(&x)
}
