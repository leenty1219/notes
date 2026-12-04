// 修复版：对应 errors/lint_while_true.rs（lint while_true）。
// 检查：bash tools/check_errors.sh lint_while_true

pub fn f() -> i32 {
    let mut n = 0;
    loop {
        n += 1;
        if n > 3 {
            break;
        }
    }
    n
}
