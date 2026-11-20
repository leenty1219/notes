// expect: clippy:new_without_default
// 编译错误博物馆 · clippy new_without_default · 有无参 new() 却没有 Default
//
// 【心智模型】
// 许多泛型代码（`unwrap_or_default`、`..Default::default()`、`#[derive(Default)]` 的外层结构体）依赖 Default。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_new_without_default.rs
//   diff -u errors/lint_clippy_new_without_default.rs errors/fixed/lint_clippy_new_without_default.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_new_without_default                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 new_without_default =====
pub struct S {
    pub n: i32,
}

impl S {
    pub fn new() -> S {
        S { n: 0 }
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_new_without_default.rs 内容相同）。
pub mod fixed {
    #[derive(Default)]
    pub struct S {
        pub n: i32,
    }

    impl S {
        pub fn new() -> S {
            S::default()
        }
    }
}
