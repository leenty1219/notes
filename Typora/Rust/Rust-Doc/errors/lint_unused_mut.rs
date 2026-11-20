// expect: warn:unused_mut
// 编译错误博物馆 · lint unused_mut · 声明了 mut 却没有修改
//
// 【心智模型】
// `mut` 是给读者的信号："这个变量会变"。多余的 mut 会误导。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_unused_mut.rs
//   diff -u errors/lint_unused_mut.rs errors/fixed/lint_unused_mut.rs      # 对照修复版
//   bash tools/check_errors.sh lint_unused_mut                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 rustc 警告 unused_mut =====
pub fn f() -> i32 {
    let mut x = 5;
    x + 1
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_unused_mut.rs 内容相同）。
pub mod fixed {
    pub fn f() -> i32 {
        let x = 5;
        x + 1
    }
}
