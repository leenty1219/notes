// expect: E0425
// 编译错误博物馆 · E0425 · 内联格式参数引用了不存在的变量
//
// 【心智模型】
// 内联捕获是 `format!` 在编译期把 `{x}` 展开成 `x = x`，名字解析与普通代码相同。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0425_format_inline_unknown_ident.rs
//   diff -u errors/e0425_format_inline_unknown_ident.rs errors/fixed/e0425_format_inline_unknown_ident.rs      # 对照修复版
//   bash tools/check_errors.sh e0425_format_inline_unknown_ident                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0425） =====
pub fn demo() {
    let name = "rust";
    println!("hello {nme}");
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0425_format_inline_unknown_ident.rs 内容相同）。
pub mod fixed {
    pub fn demo() {
        let name = "rust";
        println!("hello {name}");
    }
}
