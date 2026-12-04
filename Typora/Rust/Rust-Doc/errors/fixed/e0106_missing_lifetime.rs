// 修复版：对应 errors/e0106_missing_lifetime.rs（E0106）。
// 检查：bash tools/check_errors.sh e0106_missing_lifetime

pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}
