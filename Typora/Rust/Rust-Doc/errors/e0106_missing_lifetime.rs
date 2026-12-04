// expect: E0106
// 编译错误博物馆 · E0106 · 返回引用却没有说明借自哪个参数
//
// 【心智模型】
// 返回的引用必须借自某处。只有一个入参引用时编译器能自动推断（生命周期省略规则）；两个以上就得你亲口说明"返回值活得不能比谁更久"。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0106_missing_lifetime.rs
//   diff -u errors/e0106_missing_lifetime.rs errors/fixed/e0106_missing_lifetime.rs      # 对照修复版
//   bash tools/check_errors.sh e0106_missing_lifetime                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0106） =====
pub fn longest(a: &str, b: &str) -> &str {
    if a.len() > b.len() { a } else { b }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0106_missing_lifetime.rs 内容相同）。
pub mod fixed {
    pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
        if a.len() > b.len() { a } else { b }
    }
}
