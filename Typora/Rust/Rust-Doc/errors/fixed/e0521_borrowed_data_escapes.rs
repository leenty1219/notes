// 修复版：对应 errors/e0521_borrowed_data_escapes.rs（E0521）。
// 检查：bash tools/check_errors.sh e0521_borrowed_data_escapes

use std::thread;

pub fn demo(data: &[i32]) {
    let owned = data.to_vec();
    thread::spawn(move || println!("{owned:?}"));
}
