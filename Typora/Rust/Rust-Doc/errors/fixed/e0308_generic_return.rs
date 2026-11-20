// 修复版：对应 errors/e0308_generic_return.rs（E0308）。
// 检查：bash tools/check_errors.sh e0308_generic_return

pub fn zero<T: Default>() -> T {
    T::default()
}
