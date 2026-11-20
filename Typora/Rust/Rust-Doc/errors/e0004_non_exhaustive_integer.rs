// expect: E0004
// 编译错误博物馆 · E0004 · 对整数 match 却没有兜底
//
// 【心智模型】
// 编译器会算出 u8 的全部取值范围，缺的区间会被明确报告。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0004_non_exhaustive_integer.rs
//   diff -u errors/e0004_non_exhaustive_integer.rs errors/fixed/e0004_non_exhaustive_integer.rs      # 对照修复版
//   bash tools/check_errors.sh e0004_non_exhaustive_integer                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0004） =====
pub fn size(n: u8) -> &'static str {
    match n {
        0..=9 => "digit",
        10..=99 => "two",
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0004_non_exhaustive_integer.rs 内容相同）。
pub mod fixed {
    pub fn size(n: u8) -> &'static str {
        match n {
            0..=9 => "digit",
            10..=99 => "two",
            100..=u8::MAX => "three",
        }
    }
}
