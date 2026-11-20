// expect: E0594
// 编译错误博物馆 · E0594 · 不能通过 Arc 修改内部数据
//
// 【心智模型】
// Arc 的意义就是"很多个所有者"，而多个所有者同时可变就是数据竞争，所以 Arc 只实现 `Deref`，不实现 `DerefMut`。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0594_assign_through_arc.rs
//   diff -u errors/e0594_assign_through_arc.rs errors/fixed/e0594_assign_through_arc.rs      # 对照修复版
//   bash tools/check_errors.sh e0594_assign_through_arc                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0594） =====
use std::sync::Arc;

pub fn demo() {
    let a = Arc::new(0);
    *a += 1;
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0594_assign_through_arc.rs 内容相同）。
pub mod fixed {
    use std::sync::{Arc, Mutex};

    pub fn demo() {
        let a = Arc::new(Mutex::new(0));
        *a.lock().unwrap() += 1;
    }
}
