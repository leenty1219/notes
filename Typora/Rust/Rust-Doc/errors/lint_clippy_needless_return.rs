// expect: clippy:needless_return
// 编译错误博物馆 · clippy needless_return · 函数末尾多余的 return
//
// 【心智模型】
// 表达式语言的惯用写法：`return` 留给提前退出。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_needless_return.rs
//   diff -u errors/lint_clippy_needless_return.rs errors/fixed/lint_clippy_needless_return.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_needless_return                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 needless_return =====
pub fn f() -> i32 {
    return 1;
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_needless_return.rs 内容相同）。
pub mod fixed {
    pub fn f() -> i32 {
        1
    }
}
