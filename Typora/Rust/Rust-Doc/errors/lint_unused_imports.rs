// expect: warn:unused_imports
// 编译错误博物馆 · lint unused_imports · 导入了但没有使用
//
// 【心智模型】
// 多余的 use 会误导读者以为依赖了某个东西，也会拖慢阅读。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_unused_imports.rs
//   diff -u errors/lint_unused_imports.rs errors/fixed/lint_unused_imports.rs      # 对照修复版
//   bash tools/check_errors.sh lint_unused_imports                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 rustc 警告 unused_imports =====
use std::collections::HashMap;

pub fn f() -> i32 {
    1
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_unused_imports.rs 内容相同）。
pub mod fixed {
    pub fn f() -> i32 {
        1
    }
}
