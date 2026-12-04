// 修复版：对应 errors/e0277_derive_field_missing_trait.rs（E0277）。
// 检查：bash tools/check_errors.sh e0277_derive_field_missing_trait

#[derive(Clone)]
pub struct Inner;

#[derive(Clone)]
pub struct Outer {
    pub i: Inner,
}
