// expect: msg:unclosed delimiter
// 编译错误博物馆 · 无错误码 · 括号没有闭合
//
// 【心智模型】
// 括号不匹配时，编译器无法知道每个项到哪里结束，错误常常出现在文件最末尾。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/msg_unclosed_delimiter.rs
//   diff -u errors/msg_unclosed_delimiter.rs errors/fixed/msg_unclosed_delimiter.rs      # 对照修复版
//   bash tools/check_errors.sh msg_unclosed_delimiter                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（无错误码，错误信息含 “unclosed delimiter”） =====
pub fn f() -> i32 {
    if true {
        1
    } else {
        2
    }

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/msg_unclosed_delimiter.rs 内容相同）。
pub mod fixed {
    pub fn f() -> i32 {
        if true { 1 } else { 2 }
    }
}
