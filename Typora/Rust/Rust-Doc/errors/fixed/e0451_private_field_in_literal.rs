// 修复版：对应 errors/e0451_private_field_in_literal.rs（E0451）。
// 检查：bash tools/check_errors.sh e0451_private_field_in_literal

pub mod m {
    pub struct S {
        pub a: i32,
        b: i32,
    }

    impl S {
        pub fn new(a: i32, b: i32) -> S {
            S { a, b }
        }

        pub fn b(&self) -> i32 {
            self.b
        }
    }
}

pub fn make() -> m::S {
    m::S::new(1, 2)
}
