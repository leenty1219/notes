// 修复版：对应 errors/e0023_wrong_field_count_in_pattern.rs（E0023）。
// 检查：bash tools/check_errors.sh e0023_wrong_field_count_in_pattern

pub enum Shape {
    Rect(i32, i32),
}

pub fn width(s: Shape) -> i32 {
    match s {
        Shape::Rect(w, _) => w,
    }
}
