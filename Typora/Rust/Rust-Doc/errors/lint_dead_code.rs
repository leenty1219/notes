// expect: warn:dead_code
// 编译错误博物馆 · lint dead_code · 函数/字段从未被使用
//
// 【心智模型】
// 编译器沿着调用关系从公开 API 出发，走不到的私有项就是死代码。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_dead_code.rs
//   diff -u errors/lint_dead_code.rs errors/fixed/lint_dead_code.rs      # 对照修复版
//   bash tools/check_errors.sh lint_dead_code                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 rustc 警告 dead_code =====
fn helper() {}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_dead_code.rs 内容相同）。
pub mod fixed {
    pub fn helper() {}
}
