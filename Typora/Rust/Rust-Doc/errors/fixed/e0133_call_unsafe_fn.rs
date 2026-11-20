// 修复版：对应 errors/e0133_call_unsafe_fn.rs（E0133）。
// 检查：bash tools/check_errors.sh e0133_call_unsafe_fn

/// # Safety
/// 无前置条件。
pub unsafe fn dangerous() -> i32 {
    1
}

pub fn demo() -> i32 {
    // SAFETY: dangerous 没有任何前置条件。
    unsafe { dangerous() }
}
