// expect: warn:unused_must_use
// 编译错误博物馆 · lint unused_must_use · 忽略了必须处理的返回值（Result）
//
// 【心智模型】
// 错误是返回值，而不是异常。如果调用后什么也不做，错误就悄悄消失了，所以 `Result` 带上了 must_use。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_unused_must_use.rs
//   diff -u errors/lint_unused_must_use.rs errors/fixed/lint_unused_must_use.rs      # 对照修复版
//   bash tools/check_errors.sh lint_unused_must_use                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 rustc 警告 unused_must_use =====
pub fn demo() {
    "5".parse::<i32>();
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_unused_must_use.rs 内容相同）。
pub mod fixed {
    pub fn demo() -> i32 {
        "5".parse::<i32>().unwrap_or(0)
    }
}
