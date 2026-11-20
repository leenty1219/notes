// expect: E0063
// 编译错误博物馆 · E0063 · 构造结构体时漏了字段
//
// 【心智模型】
// Rust 没有"默认零值"，所以每个字段都必须出现，杜绝未初始化的数据。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0063_missing_struct_field.rs
//   diff -u errors/e0063_missing_struct_field.rs errors/fixed/e0063_missing_struct_field.rs      # 对照修复版
//   bash tools/check_errors.sh e0063_missing_struct_field                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0063） =====
pub struct P {
    pub x: i32,
    pub y: i32,
}

pub fn make() -> P {
    P { x: 1 }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0063_missing_struct_field.rs 内容相同）。
pub mod fixed {
    #[derive(Default)]
    pub struct P {
        pub x: i32,
        pub y: i32,
    }

    pub fn make() -> P {
        P {
            x: 1,
            ..Default::default()
        }
    }
}
