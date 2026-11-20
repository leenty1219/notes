// 修复版：对应 errors/msg_unsafe_attribute.rs（无错误码）。
// 检查：bash tools/check_errors.sh msg_unsafe_attribute

#[unsafe(no_mangle)]
pub extern "C" fn exported() {}
