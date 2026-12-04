// 修复版：对应 errors/msg_unclosed_delimiter.rs（无错误码）。
// 检查：bash tools/check_errors.sh msg_unclosed_delimiter

pub fn f() -> i32 {
    if true { 1 } else { 2 }
}
