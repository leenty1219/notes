// expect: E0277
// 编译错误博物馆 · E0277 · 整数和浮点数不能直接相加
//
// 【心智模型】
// Rust 不做隐式数值转换，因为 int → float 可能丢精度（i64 → f64），选择权交给你。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0277_add_int_float.rs
//   diff -u errors/e0277_add_int_float.rs errors/fixed/e0277_add_int_float.rs      # 对照修复版
//   bash tools/check_errors.sh e0277_add_int_float                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0277） =====
pub fn mix() -> f64 {
    let a: i32 = 1;
    let b: f64 = 2.0;
    a + b
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0277_add_int_float.rs 内容相同）。
pub mod fixed {
    pub fn mix() -> f64 {
        let a: i32 = 1;
        let b: f64 = 2.0;
        f64::from(a) + b
    }
}
