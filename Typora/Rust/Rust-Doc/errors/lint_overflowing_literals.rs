// expect: msg:literal out of range
// 编译错误博物馆 · 无错误码 · 字面量超出类型范围
//
// 【心智模型】
// 字面量在编译期就知道，超范围必然是 bug，所以默认直接报错（`#[deny(overflowing_literals)]`）。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_overflowing_literals.rs
//   diff -u errors/lint_overflowing_literals.rs errors/fixed/lint_overflowing_literals.rs      # 对照修复版
//   bash tools/check_errors.sh lint_overflowing_literals                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（无错误码，错误信息含 “literal out of range”） =====
pub fn f() -> u8 {
    256
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_overflowing_literals.rs 内容相同）。
pub mod fixed {
    pub fn f() -> u16 {
        256
    }
}
