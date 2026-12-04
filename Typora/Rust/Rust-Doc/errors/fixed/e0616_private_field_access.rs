// 修复版：对应 errors/e0616_private_field_access.rs（E0616）。
// 检查：bash tools/check_errors.sh e0616_private_field_access

pub mod m {
    pub struct S {
        x: i32,
    }

    impl S {
        pub fn new() -> S {
            S { x: 1 }
        }

        pub fn x(&self) -> i32 {
            self.x
        }
    }

    impl Default for S {
        fn default() -> S {
            S::new()
        }
    }
}

pub fn get(s: &m::S) -> i32 {
    s.x()
}
