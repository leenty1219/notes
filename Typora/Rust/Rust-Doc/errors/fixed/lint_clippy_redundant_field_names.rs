// 修复版：对应 errors/lint_clippy_redundant_field_names.rs（clippy redundant_field_names）。
// 检查：bash tools/check_errors.sh lint_clippy_redundant_field_names

pub struct P {
    pub x: i32,
}

pub fn make(x: i32) -> P {
    P { x }
}
