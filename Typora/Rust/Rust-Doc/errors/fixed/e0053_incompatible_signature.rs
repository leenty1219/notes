// 修复版：对应 errors/e0053_incompatible_signature.rs（E0053）。
// 检查：bash tools/check_errors.sh e0053_incompatible_signature

pub trait T {
    fn f(&self, x: i32);
}

pub struct S;

impl T for S {
    fn f(&self, _x: i32) {}
}
