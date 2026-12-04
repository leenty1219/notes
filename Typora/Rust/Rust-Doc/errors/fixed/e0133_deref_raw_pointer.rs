// 修复版：对应 errors/e0133_deref_raw_pointer.rs（E0133）。
// 检查：bash tools/check_errors.sh e0133_deref_raw_pointer

/// # Safety
/// `p` 必须非空、对齐且指向有效的 i32。
pub unsafe fn read(p: *const i32) -> i32 {
    // SAFETY: 由调用者保证，见上方 Safety 文档。
    unsafe { *p }
}
