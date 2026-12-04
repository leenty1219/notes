// 修复版：对应 errors/e0592_duplicate_inherent_method.rs（E0592）。
// 检查：bash tools/check_errors.sh e0592_duplicate_inherent_method

pub struct S;

impl S {
    pub fn f() {}
}

impl S {
    pub fn g() {}
}
