// 修复版：对应 errors/lint_clippy_redundant_clone.rs（clippy redundant_clone）。
// 检查：bash tools/check_errors.sh lint_clippy_redundant_clone

#![warn(clippy::redundant_clone)]

pub fn f() -> usize {
    let s = String::from("abc");
    s.len()
}
