// 修复版：对应 errors/e0449_visibility_on_trait_impl.rs（E0449）。
// 检查：bash tools/check_errors.sh e0449_visibility_on_trait_impl

pub trait T {
    fn a(&self);
}

pub struct S;

impl T for S {
    fn a(&self) {}
}
