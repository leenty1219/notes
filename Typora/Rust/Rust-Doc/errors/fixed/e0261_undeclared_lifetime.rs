// 修复版：对应 errors/e0261_undeclared_lifetime.rs（E0261）。
// 检查：bash tools/check_errors.sh e0261_undeclared_lifetime

pub fn first<'a>(x: &'a str) -> &'a str {
    x
}
