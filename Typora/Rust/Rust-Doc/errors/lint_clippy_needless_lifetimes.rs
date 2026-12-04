// expect: clippy:needless_lifetimes
// 编译错误博物馆 · clippy needless_lifetimes · 可以省略的生命周期标注
//
// 【心智模型】
// 只有一个输入引用时，输出引用自动与它绑定（省略规则第二条）；标注只在歧义时才需要。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_needless_lifetimes.rs
//   diff -u errors/lint_clippy_needless_lifetimes.rs errors/fixed/lint_clippy_needless_lifetimes.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_needless_lifetimes                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 needless_lifetimes =====
pub fn first<'a>(x: &'a str) -> &'a str {
    &x[..1]
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_needless_lifetimes.rs 内容相同）。
pub mod fixed {
    pub fn first(x: &str) -> &str {
        &x[..1]
    }
}
