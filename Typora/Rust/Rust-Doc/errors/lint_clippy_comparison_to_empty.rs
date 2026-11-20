// expect: clippy:comparison_to_empty
// 编译错误博物馆 · clippy comparison_to_empty · 与空字符串比较
//
// 【心智模型】
// `is_empty` 直接检查长度，不需要构造字符串比较。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_comparison_to_empty.rs
//   diff -u errors/lint_clippy_comparison_to_empty.rs errors/fixed/lint_clippy_comparison_to_empty.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_comparison_to_empty                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 comparison_to_empty =====
pub fn blank(s: &str) -> bool {
    s == ""
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_comparison_to_empty.rs 内容相同）。
pub mod fixed {
    pub fn blank(s: &str) -> bool {
        s.is_empty()
    }
}
