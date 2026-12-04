// 修复版：对应 errors/e0621_explicit_lifetime_required.rs（E0621）。
// 检查：bash tools/check_errors.sh e0621_explicit_lifetime_required

pub fn pick<'a>(x: &'a i32, y: &'a i32) -> &'a i32 {
    if *x > *y { x } else { y }
}
