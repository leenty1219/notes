// 修复版：对应 errors/e0505_move_out_while_borrowed.rs（E0505）。
// 检查：bash tools/check_errors.sh e0505_move_out_while_borrowed

pub fn demo() {
    let s = String::from("hi");
    let r = &s;
    println!("{r}");
    let t = s;
    println!("{t}");
}
