// 修复版：对应 errors/msg_format_missing_arg.rs（无错误码）。
// 检查：bash tools/check_errors.sh msg_format_missing_arg

pub fn demo() {
    println!("{} {}", 1, 2);
}
