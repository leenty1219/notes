// expect: E0308
// 编译错误博物馆 · E0308 · 不同整数类型之间不会隐式转换
//
// 【心智模型】
// Rust 不做隐式数值转换，防止 C 里 int/unsigned 混用造成的静默溢出、符号错误。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0308_integer_widths.rs
//   diff -u errors/e0308_integer_widths.rs errors/fixed/e0308_integer_widths.rs      # 对照修复版
//   bash tools/check_errors.sh e0308_integer_widths                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0308） =====
pub fn widen(a: i32) -> i64 {
    let b: i64 = a;
    b
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0308_integer_widths.rs 内容相同）。
pub mod fixed {
    pub fn widen(a: i32) -> i64 {
        let b: i64 = i64::from(a);
        b
    }
}
