// 修复版：对应 errors/e0199_unsafe_impl_of_safe_trait.rs（E0199）。
// 检查：bash tools/check_errors.sh e0199_unsafe_impl_of_safe_trait

pub trait Foo {}

pub struct S;

impl Foo for S {}
