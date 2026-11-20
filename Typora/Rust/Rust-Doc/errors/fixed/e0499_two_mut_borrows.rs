// 修复版：对应 errors/e0499_two_mut_borrows.rs（E0499）。
// 检查：bash tools/check_errors.sh e0499_two_mut_borrows

pub fn demo() {
    let mut s = String::from("a");
    let r1 = &mut s;
    r1.push('x');
    let r2 = &mut s;
    r2.push('y');
}
