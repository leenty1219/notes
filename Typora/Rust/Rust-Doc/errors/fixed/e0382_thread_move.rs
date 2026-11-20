// 修复版：对应 errors/e0382_thread_move.rs（E0382）。
// 检查：bash tools/check_errors.sh e0382_thread_move

use std::thread;

pub fn demo() {
    let v = vec![1, 2, 3];
    let v2 = v.clone();
    let h = thread::spawn(move || println!("{v2:?}"));
    println!("{}", v.len());
    h.join().unwrap();
}
