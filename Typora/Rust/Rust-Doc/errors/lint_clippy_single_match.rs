// expect: clippy:single_match
// 编译错误博物馆 · clippy single_match · 只关心一个分支的 match
//
// 【心智模型】
// `if let` 就是只有一个分支的 `match` 的语法糖。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_single_match.rs
//   diff -u errors/lint_clippy_single_match.rs errors/fixed/lint_clippy_single_match.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_single_match                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 single_match =====
pub fn show(o: Option<i32>) {
    match o {
        Some(x) => println!("{x}"),
        _ => (),
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_single_match.rs 内容相同）。
pub mod fixed {
    pub fn show(o: Option<i32>) {
        if let Some(x) = o {
            println!("{x}");
        }
    }
}
