// expect: clippy:let_and_return
// 编译错误博物馆 · clippy let_and_return · 先 let 再立刻返回
//
// 【心智模型】
// 中间变量没有携带任何信息。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_let_and_return.rs
//   diff -u errors/lint_clippy_let_and_return.rs errors/fixed/lint_clippy_let_and_return.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_let_and_return                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 let_and_return =====
pub fn f(a: i32) -> i32 {
    let r = a + 1;
    r
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_let_and_return.rs 内容相同）。
pub mod fixed {
    pub fn f(a: i32) -> i32 {
        a + 1
    }
}
