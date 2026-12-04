// expect: clippy:redundant_field_names
// 编译错误博物馆 · clippy redundant_field_names · 字段名与变量名相同却写了两遍
//
// 【心智模型】
// 字段初始化简写（field init shorthand）是语言特性。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_redundant_field_names.rs
//   diff -u errors/lint_clippy_redundant_field_names.rs errors/fixed/lint_clippy_redundant_field_names.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_redundant_field_names                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 redundant_field_names =====
pub struct P {
    pub x: i32,
}

pub fn make(x: i32) -> P {
    P { x: x }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_redundant_field_names.rs 内容相同）。
pub mod fixed {
    pub struct P {
        pub x: i32,
    }

    pub fn make(x: i32) -> P {
        P { x }
    }
}
