// 修复版：对应 errors/msg_format_not_literal.rs（无错误码）。
// 检查：bash tools/check_errors.sh msg_format_not_literal

pub fn demo(s: &str) {
    println!("{s}");
}
