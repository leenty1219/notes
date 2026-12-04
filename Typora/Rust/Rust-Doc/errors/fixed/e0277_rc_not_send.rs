// 修复版：对应 errors/e0277_rc_not_send.rs（E0277）。
// 检查：bash tools/check_errors.sh e0277_rc_not_send

use std::sync::Arc;
use std::thread;

pub fn demo() {
    let arc = Arc::new(1);
    let h = thread::spawn(move || println!("{arc}"));
    h.join().unwrap();
}
