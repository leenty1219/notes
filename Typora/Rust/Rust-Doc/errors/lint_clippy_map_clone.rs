// expect: clippy:map_clone
// 编译错误博物馆 · clippy map_clone · 用 map 手写了 cloned
//
// 【心智模型】
// 标准库为最常见的模式提供了更短的适配器。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_map_clone.rs
//   diff -u errors/lint_clippy_map_clone.rs errors/fixed/lint_clippy_map_clone.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_map_clone                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 map_clone =====
pub fn numbered(v: &[String]) -> Vec<String> {
    v.iter()
        .map(|s| s.clone())
        .enumerate()
        .map(|(i, s)| format!("{i}:{s}"))
        .collect()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_map_clone.rs 内容相同）。
pub mod fixed {
    pub fn numbered(v: &[String]) -> Vec<String> {
        v.iter()
            .cloned()
            .enumerate()
            .map(|(i, s)| format!("{i}:{s}"))
            .collect()
    }
}
