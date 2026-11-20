// 修复版：对应 errors/lint_clippy_useless_vec.rs（clippy useless_vec）。
// 检查：bash tools/check_errors.sh lint_clippy_useless_vec

pub fn f() -> i32 {
    let v = [1, 2, 3];
    v.iter().sum()
}
