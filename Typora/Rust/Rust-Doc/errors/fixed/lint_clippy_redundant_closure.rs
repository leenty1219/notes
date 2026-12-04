// 修复版：对应 errors/lint_clippy_redundant_closure.rs（clippy redundant_closure）。
// 检查：bash tools/check_errors.sh lint_clippy_redundant_closure

fn double(x: i32) -> i32 {
    x * 2
}

pub fn f() -> Vec<i32> {
    (0..3).map(double).collect()
}
