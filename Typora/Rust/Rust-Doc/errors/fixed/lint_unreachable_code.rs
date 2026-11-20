// 修复版：对应 errors/lint_unreachable_code.rs（lint unreachable_code）。
// 检查：bash tools/check_errors.sh lint_unreachable_code

pub fn f() -> i32 {
    println!("once");
    1
}
