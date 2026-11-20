// 修复版：对应 errors/e0277_question_in_unit_fn.rs（E0277）。
// 检查：bash tools/check_errors.sh e0277_question_in_unit_fn

pub fn demo() -> Result<(), std::num::ParseIntError> {
    let n: i32 = "5".parse()?;
    println!("{n}");
    Ok(())
}
