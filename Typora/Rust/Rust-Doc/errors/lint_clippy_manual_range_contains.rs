// expect: clippy:manual_range_contains
// 编译错误博物馆 · clippy manual_range_contains · 手写区间判断
//
// 【心智模型】
// 手写两个比较容易写错边界，`contains` 一眼就能看出开闭区间。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_manual_range_contains.rs
//   diff -u errors/lint_clippy_manual_range_contains.rs errors/fixed/lint_clippy_manual_range_contains.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_manual_range_contains                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 manual_range_contains =====
pub fn in_range(x: i32) -> bool {
    x >= 1 && x <= 10
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_manual_range_contains.rs 内容相同）。
pub mod fixed {
    pub fn in_range(x: i32) -> bool {
        (1..=10).contains(&x)
    }
}
