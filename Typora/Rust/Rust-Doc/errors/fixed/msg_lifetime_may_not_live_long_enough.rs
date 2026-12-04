// 修复版：对应 errors/msg_lifetime_may_not_live_long_enough.rs（无错误码）。
// 检查：bash tools/check_errors.sh msg_lifetime_may_not_live_long_enough

pub fn pick<'a, 'b: 'a>(x: &'a str, y: &'b str) -> &'a str {
    if x.is_empty() { y } else { x }
}
