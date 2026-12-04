// 修复版：对应 errors/e0004_non_exhaustive_integer.rs（E0004）。
// 检查：bash tools/check_errors.sh e0004_non_exhaustive_integer

pub fn size(n: u8) -> &'static str {
    match n {
        0..=9 => "digit",
        10..=99 => "two",
        100..=u8::MAX => "three",
    }
}
