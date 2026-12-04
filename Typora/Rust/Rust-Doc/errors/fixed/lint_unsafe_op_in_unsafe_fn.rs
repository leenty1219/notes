// 修复版：对应 errors/lint_unsafe_op_in_unsafe_fn.rs（lint unsafe_op_in_unsafe_fn）。
// 检查：bash tools/check_errors.sh lint_unsafe_op_in_unsafe_fn

pub unsafe fn read(p: *const i32) -> i32 {
    // SAFETY: 调用者保证 p 有效。
    unsafe { *p }
}
