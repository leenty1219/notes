// expect: clippy:redundant_clone
// 编译错误博物馆 · clippy redundant_clone · 多余的 clone
//
// 【心智模型】
// clone 会分配内存并拷贝数据。如果原值随后就被丢弃，不如直接把它移走。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_redundant_clone.rs
//   diff -u errors/lint_clippy_redundant_clone.rs errors/fixed/lint_clippy_redundant_clone.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_redundant_clone                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 redundant_clone =====
#![warn(clippy::redundant_clone)]

pub fn f() -> usize {
    let s = String::from("abc");
    let t = s.clone();
    t.len()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_redundant_clone.rs 内容相同）。
pub mod fixed {
    #![warn(clippy::redundant_clone)]

    pub fn f() -> usize {
        let s = String::from("abc");
        s.len()
    }
}
