// 修复版：对应 errors/lint_clippy_needless_range_loop.rs（clippy needless_range_loop）。
// 检查：bash tools/check_errors.sh lint_clippy_needless_range_loop

pub fn total(v: &[i32]) -> i32 {
    let mut s = 0;
    for x in v {
        s += *x;
    }
    s
}
