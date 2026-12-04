// expect: clippy:unwrap_or_default
// 编译错误博物馆 · clippy unwrap_or_default · 用 unwrap_or_else(T::new) 代替 unwrap_or_default
//
// 【心智模型】
// 标准库为"没有就用默认值"提供了专门的方法。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_unwrap_or_default.rs
//   diff -u errors/lint_clippy_unwrap_or_default.rs errors/fixed/lint_clippy_unwrap_or_default.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_unwrap_or_default                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 unwrap_or_default =====
pub fn name(o: Option<String>) -> String {
    o.unwrap_or_else(String::new)
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_unwrap_or_default.rs 内容相同）。
pub mod fixed {
    pub fn name(o: Option<String>) -> String {
        o.unwrap_or_default()
    }
}
