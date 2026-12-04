// expect: E0451
// 编译错误博物馆 · E0451 · 构造结构体时用到了私有字段
//
// 【心智模型】
// 私有字段是封装的一部分。允许外部直接构造，就能绕过你的不变量检查。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0451_private_field_in_literal.rs
//   diff -u errors/e0451_private_field_in_literal.rs errors/fixed/e0451_private_field_in_literal.rs      # 对照修复版
//   bash tools/check_errors.sh e0451_private_field_in_literal                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0451） =====
pub mod m {
    pub struct S {
        pub a: i32,
        b: i32,
    }
}

pub fn make() -> m::S {
    m::S { a: 1, b: 2 }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0451_private_field_in_literal.rs 内容相同）。
pub mod fixed {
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
}
