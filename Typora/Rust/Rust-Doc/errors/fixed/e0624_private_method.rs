// 修复版：对应 errors/e0624_private_method.rs（E0624）。
// 检查：bash tools/check_errors.sh e0624_private_method

pub mod m {
    pub struct S;

    impl S {
        pub fn hidden(&self) {}
    }
}

pub fn call(s: &m::S) {
    s.hidden();
}
