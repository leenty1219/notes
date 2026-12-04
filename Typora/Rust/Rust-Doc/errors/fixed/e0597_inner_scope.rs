// 修复版：对应 errors/e0597_inner_scope.rs（E0597）。
// 检查：bash tools/check_errors.sh e0597_inner_scope

pub fn demo() {
    let x = 5;
    let r = &x;
    println!("{r}");
}
