// expect: E0284
// 编译错误博物馆 · E0284 · parse 不知道要解析成什么
//
// 【心智模型】
// parse 同样是返回类型多态：`FromStr` 有无数实现。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0284_parse_needs_type.rs
//   diff -u errors/e0284_parse_needs_type.rs errors/fixed/e0284_parse_needs_type.rs      # 对照修复版
//   bash tools/check_errors.sh e0284_parse_needs_type                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0284） =====
pub fn demo() {
    let n = "5".parse().unwrap();
    println!("{n}");
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0284_parse_needs_type.rs 内容相同）。
pub mod fixed {
    pub fn demo() {
        let n: i32 = "5".parse().unwrap();
        println!("{n}");
    }
}
