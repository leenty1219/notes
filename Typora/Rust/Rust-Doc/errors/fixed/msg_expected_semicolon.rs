// 修复版：对应 errors/msg_expected_semicolon.rs（无错误码）。
// 检查：bash tools/check_errors.sh msg_expected_semicolon

pub fn f() -> i32 {
    let a = 1;
    let b = 2;
    a + b
}
