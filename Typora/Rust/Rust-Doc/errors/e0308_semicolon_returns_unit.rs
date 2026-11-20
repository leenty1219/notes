// expect: E0308
// 编译错误博物馆 · E0308 · 末尾多了一个分号，函数返回了 ()
//
// 【心智模型】
// Rust 是"表达式语言"：块的值是最后一个没有分号的表达式。加了分号这句变成语句，块的值就成了 `()`。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0308_semicolon_returns_unit.rs
//   diff -u errors/e0308_semicolon_returns_unit.rs errors/fixed/e0308_semicolon_returns_unit.rs      # 对照修复版
//   bash tools/check_errors.sh e0308_semicolon_returns_unit                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0308） =====
pub fn add(a: i32, b: i32) -> i32 {
    a + b;
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0308_semicolon_returns_unit.rs 内容相同）。
pub mod fixed {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }
}
