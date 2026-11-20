// expect: E0277
// 编译错误博物馆 · E0277 · Rc 不能跨线程发送
//
// 【心智模型】
// Rc 的计数器是普通整数。两个线程同时 clone/drop 会让计数错乱（数据竞争）。`Send` 是编译器用来拦住这类类型的"标记 trait"。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0277_rc_not_send.rs
//   diff -u errors/e0277_rc_not_send.rs errors/fixed/e0277_rc_not_send.rs      # 对照修复版
//   bash tools/check_errors.sh e0277_rc_not_send                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0277） =====
use std::rc::Rc;
use std::thread;

pub fn demo() {
    let rc = Rc::new(1);
    let h = thread::spawn(move || println!("{rc}"));
    h.join().unwrap();
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0277_rc_not_send.rs 内容相同）。
pub mod fixed {
    use std::sync::Arc;
    use std::thread;

    pub fn demo() {
        let arc = Arc::new(1);
        let h = thread::spawn(move || println!("{arc}"));
        h.join().unwrap();
    }
}
