// 修复版：对应 errors/e0201_duplicate_in_trait_impl.rs（E0201）。
// 检查：bash tools/check_errors.sh e0201_duplicate_in_trait_impl

pub struct S;

pub trait T {
    fn f(&self);
}

impl T for S {
    fn f(&self) {}
}
