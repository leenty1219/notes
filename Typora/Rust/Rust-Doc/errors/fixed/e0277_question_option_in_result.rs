// 修复版：对应 errors/e0277_question_option_in_result.rs（E0277）。
// 检查：bash tools/check_errors.sh e0277_question_option_in_result

pub fn head(v: &[i32]) -> Result<i32, String> {
    let x = v.first().ok_or("empty".to_string())?;
    Ok(*x)
}
