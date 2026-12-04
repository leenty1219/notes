// expect: E0308
// 编译错误博物馆 · E0308 · 需要 String 却给了 &str
//
// 【心智模型】
// 字符串字面量 `"bob"` 是 `&'static str`，只是借用；`String` 要拥有堆上的一份数据，两者之间需要显式转换（会分配内存）。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0308_string_vs_str.rs
//   diff -u errors/e0308_string_vs_str.rs errors/fixed/e0308_string_vs_str.rs      # 对照修复版
//   bash tools/check_errors.sh e0308_string_vs_str                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0308） =====
pub fn greet(name: String) -> usize {
    name.len()
}

pub fn demo() -> usize {
    greet("bob")
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0308_string_vs_str.rs 内容相同）。
pub mod fixed {
    pub fn greet(name: &str) -> usize {
        name.len()
    }

    pub fn demo() -> usize {
        greet("bob")
    }
}
