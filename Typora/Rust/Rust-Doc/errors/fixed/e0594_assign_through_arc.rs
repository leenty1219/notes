// 修复版：对应 errors/e0594_assign_through_arc.rs（E0594）。
// 检查：bash tools/check_errors.sh e0594_assign_through_arc

use std::sync::{Arc, Mutex};

pub fn demo() {
    let a = Arc::new(Mutex::new(0));
    *a.lock().unwrap() += 1;
}
