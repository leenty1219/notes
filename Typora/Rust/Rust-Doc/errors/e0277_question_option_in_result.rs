// expect: E0277
// 编译错误博物馆 · E0277 · 在返回 Result 的函数里对 Option 使用 ?
//
// 【心智模型】
// Option 的 `?` 只能在返回 Option 的函数里用；Result 的 `?` 只能在返回 Result 的函数里用。两者之间需要显式转换。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0277_question_option_in_result.rs
//   diff -u errors/e0277_question_option_in_result.rs errors/fixed/e0277_question_option_in_result.rs      # 对照修复版
//   bash tools/check_errors.sh e0277_question_option_in_result                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0277） =====
pub fn head(v: &[i32]) -> Result<i32, String> {
    let x = v.first()?;
    Ok(*x)
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0277_question_option_in_result.rs 内容相同）。
pub mod fixed {
    pub fn head(v: &[i32]) -> Result<i32, String> {
        let x = v.first().ok_or("empty".to_string())?;
        Ok(*x)
    }
}
