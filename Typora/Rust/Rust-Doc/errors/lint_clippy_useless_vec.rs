// expect: clippy:useless_vec
// 编译错误博物馆 · clippy useless_vec · 用 vec! 创建了其实可以是数组的东西
//
// 【心智模型】
// `vec!` 会在堆上分配，数组在栈上，零分配。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_useless_vec.rs
//   diff -u errors/lint_clippy_useless_vec.rs errors/fixed/lint_clippy_useless_vec.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_useless_vec                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 useless_vec =====
pub fn f() -> i32 {
    let v = vec![1, 2, 3];
    v.iter().sum()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_useless_vec.rs 内容相同）。
pub mod fixed {
    pub fn f() -> i32 {
        let v = [1, 2, 3];
        v.iter().sum()
    }
}
