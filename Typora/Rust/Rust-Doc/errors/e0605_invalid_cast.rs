// expect: E0605
// 编译错误博物馆 · E0605 · 非法的 as 转换
//
// 【心智模型】
// `as` 是编译器内置的"原始转换"，不会调用用户代码。字符串到数字需要解析，可能失败，所以必须走 `parse`。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0605_invalid_cast.rs
//   diff -u errors/e0605_invalid_cast.rs errors/fixed/e0605_invalid_cast.rs      # 对照修复版
//   bash tools/check_errors.sh e0605_invalid_cast                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0605） =====
pub fn to_num(s: String) -> i32 {
    s as i32
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0605_invalid_cast.rs 内容相同）。
pub mod fixed {
    pub fn to_num(s: String) -> i32 {
        s.parse().unwrap_or(0)
    }
}
