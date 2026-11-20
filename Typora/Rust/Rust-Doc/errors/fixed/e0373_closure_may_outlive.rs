// 修复版：对应 errors/e0373_closure_may_outlive.rs（E0373）。
// 检查：bash tools/check_errors.sh e0373_closure_may_outlive

use std::thread;

pub fn demo() {
    let v = vec![1, 2, 3];
    let h = thread::spawn(move || println!("{v:?}"));
    h.join().unwrap();
}
