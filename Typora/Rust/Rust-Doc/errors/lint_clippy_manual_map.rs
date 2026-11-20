// expect: clippy:manual_map
// 编译错误博物馆 · clippy manual_map · 手写了 Option::map
//
// 【心智模型】
// Option/Result 的组合子（map、and_then、ok_or、unwrap_or…）能代替绝大多数样板 match。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_manual_map.rs
//   diff -u errors/lint_clippy_manual_map.rs errors/fixed/lint_clippy_manual_map.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_manual_map                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 manual_map =====
pub fn inc(o: Option<i32>) -> Option<i32> {
    match o {
        Some(x) => Some(x + 1),
        None => None,
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_manual_map.rs 内容相同）。
pub mod fixed {
    pub fn inc(o: Option<i32>) -> Option<i32> {
        o.map(|x| x + 1)
    }
}
