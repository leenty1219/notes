// expect: msg:format argument must be a string literal
// 编译错误博物馆 · 无错误码 · println! 的第一个参数必须是字符串字面量
//
// 【心智模型】
// 如果允许变量当格式串，用户输入里的 `{}` 就能破坏程序（格式化字符串漏洞）。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/msg_format_not_literal.rs
//   diff -u errors/msg_format_not_literal.rs errors/fixed/msg_format_not_literal.rs      # 对照修复版
//   bash tools/check_errors.sh msg_format_not_literal                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（无错误码，错误信息含 “format argument must be a string literal”） =====
pub fn demo(s: &str) {
    println!(s);
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/msg_format_not_literal.rs 内容相同）。
pub mod fixed {
    pub fn demo(s: &str) {
        println!("{s}");
    }
}
