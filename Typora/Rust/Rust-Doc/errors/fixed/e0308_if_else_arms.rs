// 修复版：对应 errors/e0308_if_else_arms.rs（E0308）。
// 检查：bash tools/check_errors.sh e0308_if_else_arms

pub fn f(c: bool) -> i32 {
    if c { 1 } else { 0 }
}
