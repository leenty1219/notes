// 修复版：对应 errors/e0408_variable_not_bound_in_all_patterns.rs（E0408）。
// 检查：bash tools/check_errors.sh e0408_variable_not_bound_in_all_patterns

pub enum E {
    A(i32),
    B(i32),
}

pub fn get(e: E) -> i32 {
    match e {
        E::A(x) | E::B(x) => x,
    }
}
