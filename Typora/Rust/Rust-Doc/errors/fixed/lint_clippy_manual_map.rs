// 修复版：对应 errors/lint_clippy_manual_map.rs（clippy manual_map）。
// 检查：bash tools/check_errors.sh lint_clippy_manual_map

pub fn inc(o: Option<i32>) -> Option<i32> {
    o.map(|x| x + 1)
}
