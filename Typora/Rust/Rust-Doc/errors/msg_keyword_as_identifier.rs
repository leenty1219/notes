// expect: msg:expected identifier, found keyword
// 编译错误博物馆 · 无错误码 · 把关键字当变量名
//
// 【心智模型】
// 保留字不能当标识符；Rust 提供 `r#` 前缀给"必须用同名"的场景（例如生成 FFI/serde 字段）。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/msg_keyword_as_identifier.rs
//   diff -u errors/msg_keyword_as_identifier.rs errors/fixed/msg_keyword_as_identifier.rs      # 对照修复版
//   bash tools/check_errors.sh msg_keyword_as_identifier                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（无错误码，错误信息含 “expected identifier, found keyword”） =====
pub fn f() -> i32 {
    let type = 1;
    0
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/msg_keyword_as_identifier.rs 内容相同）。
pub mod fixed {
    pub fn f() -> i32 {
        let kind = 1;
        kind + 1
    }
}
