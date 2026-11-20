// 修复版：对应 errors/e0506_assign_to_borrowed.rs（E0506）。
// 检查：bash tools/check_errors.sh e0506_assign_to_borrowed

pub fn demo() {
    let mut x = 5;
    let r = &x;
    println!("{r}");
    x = 6;
    println!("{x}");
}
