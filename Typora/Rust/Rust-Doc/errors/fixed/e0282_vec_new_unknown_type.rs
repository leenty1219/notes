// 修复版：对应 errors/e0282_vec_new_unknown_type.rs（E0282）。
// 检查：bash tools/check_errors.sh e0282_vec_new_unknown_type

pub fn demo() {
    let v: Vec<i32> = Vec::new();
    println!("{}", v.len());
}
