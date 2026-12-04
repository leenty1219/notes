// 修复版：对应 errors/e0614_deref_non_pointer.rs（E0614）。
// 检查：bash tools/check_errors.sh e0614_deref_non_pointer

pub fn f(x: u32) -> u32 {
    x
}
