// expect: clippy:needless_borrow
// 编译错误博物馆 · clippy needless_borrow · 多余的借用
//
// 【心智模型】
// `&s` 产生 `&&str`，编译器再自动解引用，一来一回毫无意义。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_needless_borrow.rs
//   diff -u errors/lint_clippy_needless_borrow.rs errors/fixed/lint_clippy_needless_borrow.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_needless_borrow                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 needless_borrow =====
fn g(s: &str) -> usize {
    s.len()
}

pub fn f(s: &str) -> usize {
    g(&s)
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_needless_borrow.rs 内容相同）。
pub mod fixed {
    fn g(s: &str) -> usize {
        s.len()
    }

    pub fn f(s: &str) -> usize {
        g(s)
    }
}
