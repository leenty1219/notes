// expect: clippy:clone_on_copy
// 编译错误博物馆 · clippy clone_on_copy · 对 Copy 类型调用 clone
//
// 【心智模型】
// Copy 类型赋值时本来就会拷贝，`clone()` 只是多此一举。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_clone_on_copy.rs
//   diff -u errors/lint_clippy_clone_on_copy.rs errors/fixed/lint_clippy_clone_on_copy.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_clone_on_copy                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 clone_on_copy =====
pub fn f(x: i32) -> i32 {
    x.clone()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_clone_on_copy.rs 内容相同）。
pub mod fixed {
    pub fn f(x: i32) -> i32 {
        x
    }
}
