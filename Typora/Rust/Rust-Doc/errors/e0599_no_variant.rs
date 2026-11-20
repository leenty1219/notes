// expect: E0599
// 编译错误博物馆 · E0599 · 枚举里没有这个变体
//
// 【心智模型】
// 枚举的变体是它的"关联项"，用 `Enum::Variant` 访问，找不到就按"没有该关联项"报 E0599。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0599_no_variant.rs
//   diff -u errors/e0599_no_variant.rs errors/fixed/e0599_no_variant.rs      # 对照修复版
//   bash tools/check_errors.sh e0599_no_variant                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0599） =====
pub enum Color {
    Red,
    Green,
}

pub fn pick() -> Color {
    Color::Blue
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0599_no_variant.rs 内容相同）。
pub mod fixed {
    pub enum Color {
        Red,
        Green,
        Blue,
    }

    pub fn pick() -> Color {
        Color::Blue
    }
}
