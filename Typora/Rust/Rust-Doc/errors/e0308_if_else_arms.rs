// expect: E0308
// 编译错误博物馆 · E0308 · if / else 两个分支类型不一致
//
// 【心智模型】
// 每个表达式在编译期只有一个确定类型。if/else 的结果类型必须能被统一。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0308_if_else_arms.rs
//   diff -u errors/e0308_if_else_arms.rs errors/fixed/e0308_if_else_arms.rs      # 对照修复版
//   bash tools/check_errors.sh e0308_if_else_arms                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0308） =====
pub fn f(c: bool) -> i32 {
    if c { 1 } else { "no" }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0308_if_else_arms.rs 内容相同）。
pub mod fixed {
    pub fn f(c: bool) -> i32 {
        if c { 1 } else { 0 }
    }
}
