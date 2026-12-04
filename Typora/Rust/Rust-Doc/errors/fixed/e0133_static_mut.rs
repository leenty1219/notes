// 修复版：对应 errors/e0133_static_mut.rs（E0133）。
// 检查：bash tools/check_errors.sh e0133_static_mut

use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);

pub fn bump() {
    COUNTER.fetch_add(1, Ordering::Relaxed);
}
