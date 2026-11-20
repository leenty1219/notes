// 修复版：对应 errors/lint_clippy_single_match.rs（clippy single_match）。
// 检查：bash tools/check_errors.sh lint_clippy_single_match

pub fn show(o: Option<i32>) {
    if let Some(x) = o {
        println!("{x}");
    }
}
