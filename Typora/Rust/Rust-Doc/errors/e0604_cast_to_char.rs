// expect: E0604
// 编译错误博物馆 · E0604 · 只有 u8 可以用 as 转成 char
//
// 【心智模型】
// char 是 Unicode 标量值（0xD800–0xDFFF 的代理区间不合法），任意 u32 可能不是合法字符。u8 的所有取值都合法，所以只有 u8 允许 `as char`。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0604_cast_to_char.rs
//   diff -u errors/e0604_cast_to_char.rs errors/fixed/e0604_cast_to_char.rs      # 对照修复版
//   bash tools/check_errors.sh e0604_cast_to_char                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0604） =====
pub fn to_char(x: u32) -> char {
    x as char
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0604_cast_to_char.rs 内容相同）。
pub mod fixed {
    pub fn to_char(x: u32) -> char {
        char::from_u32(x).unwrap_or('?')
    }
}
