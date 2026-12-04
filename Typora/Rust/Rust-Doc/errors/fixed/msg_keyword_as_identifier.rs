// 修复版：对应 errors/msg_keyword_as_identifier.rs（无错误码）。
// 检查：bash tools/check_errors.sh msg_keyword_as_identifier

pub fn f() -> i32 {
    let kind = 1;
    kind + 1
}
