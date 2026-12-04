// 修复版：对应 errors/e0277_refcell_not_sync.rs（E0277）。
// 检查：bash tools/check_errors.sh e0277_refcell_not_sync

use std::sync::{Arc, Mutex};
use std::thread;

pub fn demo() {
    let c = Arc::new(Mutex::new(0));
    let c2 = Arc::clone(&c);
    let h = thread::spawn(move || {
        *c2.lock().unwrap() += 1;
    });
    h.join().unwrap();
}
