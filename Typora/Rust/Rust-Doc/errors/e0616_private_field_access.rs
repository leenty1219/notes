// expect: E0616
// 编译错误博物馆 · E0616 · 读取了私有字段
//
// 【心智模型】
// 字段私有是封装。getter 让作者保留日后改内部表示的自由。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0616_private_field_access.rs
//   diff -u errors/e0616_private_field_access.rs errors/fixed/e0616_private_field_access.rs      # 对照修复版
//   bash tools/check_errors.sh e0616_private_field_access                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0616） =====
pub mod m {
    pub struct S {
        x: i32,
    }

    impl S {
        pub fn new() -> S {
            S { x: 1 }
        }
    }
}

pub fn get(s: &m::S) -> i32 {
    s.x
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0616_private_field_access.rs 内容相同）。
pub mod fixed {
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
}
