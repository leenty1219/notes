// expect: clippy:len_zero
// 编译错误博物馆 · clippy len_zero · 用 len() == 0 判断空
//
// 【心智模型】
// `is_empty` 表达意图更清楚，对某些集合（如链表）也更快。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_len_zero.rs
//   diff -u errors/lint_clippy_len_zero.rs errors/fixed/lint_clippy_len_zero.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_len_zero                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 len_zero =====
pub fn empty(v: &[i32]) -> bool {
    v.len() == 0
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_len_zero.rs 内容相同）。
pub mod fixed {
    pub fn empty(v: &[i32]) -> bool {
        v.is_empty()
    }
}
