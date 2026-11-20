// 修复版：对应 errors/e0507_move_out_of_vec_index.rs（E0507）。
// 检查：bash tools/check_errors.sh e0507_move_out_of_vec_index

pub fn demo() {
    let v = vec![String::from("a"), String::from("b")];
    let first = &v[0];
    println!("{first}");
}
