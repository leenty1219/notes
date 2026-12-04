// expect: E0277
// 编译错误博物馆 · E0277 · RefCell 不能被多线程共享
//
// 【心智模型】
// RefCell 的借用检查是运行时的、非原子的。两个线程同时 `borrow_mut()` 会产生数据竞争，所以它不是 Sync。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0277_refcell_not_sync.rs
//   diff -u errors/e0277_refcell_not_sync.rs errors/fixed/e0277_refcell_not_sync.rs      # 对照修复版
//   bash tools/check_errors.sh e0277_refcell_not_sync                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0277） =====
use std::cell::RefCell;
use std::sync::Arc;
use std::thread;

pub fn demo() {
    let c = Arc::new(RefCell::new(0));
    let c2 = Arc::clone(&c);
    let h = thread::spawn(move || {
        *c2.borrow_mut() += 1;
    });
    h.join().unwrap();
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0277_refcell_not_sync.rs 内容相同）。
pub mod fixed {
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
}
