// 修复版：对应 errors/msg_unsafe_extern_block.rs（无错误码）。
// 检查：bash tools/check_errors.sh msg_unsafe_extern_block

unsafe extern "C" {
    pub safe fn abs(x: i32) -> i32;
}
