// 修复版：对应 errors/e0200_unsafe_trait_needs_unsafe_impl.rs（E0200）。
// 检查：bash tools/check_errors.sh e0200_unsafe_trait_needs_unsafe_impl

pub unsafe trait Zeroable {}

pub struct S;

// SAFETY: S 没有字段，全零就是合法值。
unsafe impl Zeroable for S {}
