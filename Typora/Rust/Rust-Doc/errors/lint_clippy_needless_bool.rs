// expect: clippy:needless_bool
// 编译错误博物馆 · clippy needless_bool · if 条件返回 true/false
//
// 【心智模型】
// 条件本身就是 bool。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_needless_bool.rs
//   diff -u errors/lint_clippy_needless_bool.rs errors/fixed/lint_clippy_needless_bool.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_needless_bool                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 needless_bool =====
pub fn big(x: i32) -> bool {
    if x > 1 { true } else { false }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_needless_bool.rs 内容相同）。
pub mod fixed {
    pub fn big(x: i32) -> bool {
        x > 1
    }
}
