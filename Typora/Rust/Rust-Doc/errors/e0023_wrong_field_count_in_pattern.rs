// expect: E0023
// 编译错误博物馆 · E0023 · 元组变体的模式字段数量不对
//
// 【心智模型】
// 模式的形状必须与数据的形状一致。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0023_wrong_field_count_in_pattern.rs
//   diff -u errors/e0023_wrong_field_count_in_pattern.rs errors/fixed/e0023_wrong_field_count_in_pattern.rs      # 对照修复版
//   bash tools/check_errors.sh e0023_wrong_field_count_in_pattern                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0023） =====
pub enum Shape {
    Rect(i32, i32),
}

pub fn width(s: Shape) -> i32 {
    match s {
        Shape::Rect(w) => w,
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0023_wrong_field_count_in_pattern.rs 内容相同）。
pub mod fixed {
    pub enum Shape {
        Rect(i32, i32),
    }

    pub fn width(s: Shape) -> i32 {
        match s {
            Shape::Rect(w, _) => w,
        }
    }
}
