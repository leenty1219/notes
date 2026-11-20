// 修复版：对应 errors/e0502_push_while_borrowed.rs（E0502）。
// 检查：bash tools/check_errors.sh e0502_push_while_borrowed

pub fn demo() {
    let mut v = vec![1, 2, 3];
    let first = v[0];
    v.push(4);
    println!("{first}");
}
