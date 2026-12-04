// 修复版：对应 errors/e0599_no_variant.rs（E0599）。
// 检查：bash tools/check_errors.sh e0599_no_variant

pub enum Color {
    Red,
    Green,
    Blue,
}

pub fn pick() -> Color {
    Color::Blue
}
