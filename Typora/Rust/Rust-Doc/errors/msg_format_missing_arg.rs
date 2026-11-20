// expect: msg:positional argument
// 编译错误博物馆 · 无错误码 · 格式化字符串的占位符比参数多
//
// 【心智模型】
// 格式化宏在编译期解析格式字符串，数量对不上就是编译错误，而不是运行时输出乱码（C 的 printf 会）。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/msg_format_missing_arg.rs
//   diff -u errors/msg_format_missing_arg.rs errors/fixed/msg_format_missing_arg.rs      # 对照修复版
//   bash tools/check_errors.sh msg_format_missing_arg                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（无错误码，错误信息含 “positional argument”） =====
pub fn demo() {
    println!("{} {}", 1);
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/msg_format_missing_arg.rs 内容相同）。
pub mod fixed {
    pub fn demo() {
        println!("{} {}", 1, 2);
    }
}
