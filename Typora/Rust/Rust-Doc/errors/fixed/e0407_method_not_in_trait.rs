// 修复版：对应 errors/e0407_method_not_in_trait.rs（E0407）。
// 检查：bash tools/check_errors.sh e0407_method_not_in_trait

pub trait A {
    fn a(&self);
}

pub struct S;

impl A for S {
    fn a(&self) {}
}

impl S {
    pub fn b(&self) {}
}
