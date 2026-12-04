// expect: E0689
// 编译错误博物馆 · E0689 · 对类型未定的数字字面量调用方法
//
// 【心智模型】
// 字面量的类型默认在最后才定（浮点默认 f64），但方法调用需要立刻知道类型，所以冲突。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0689_ambiguous_numeric.rs
//   diff -u errors/e0689_ambiguous_numeric.rs errors/fixed/e0689_ambiguous_numeric.rs      # 对照修复版
//   bash tools/check_errors.sh e0689_ambiguous_numeric                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0689） =====
pub fn square() -> f64 {
    2.0.powi(2)
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0689_ambiguous_numeric.rs 内容相同）。
pub mod fixed {
    pub fn square() -> f64 {
        2.0_f64.powi(2)
    }
}
