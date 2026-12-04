// expect: E0133
// 编译错误博物馆 · E0133 · 访问 static mut
//
// 【心智模型】
// 任何线程随时可能同时读写全局变量，编译器无法保证安全，所以所有访问都被标成 unsafe。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0133_static_mut.rs
//   diff -u errors/e0133_static_mut.rs errors/fixed/e0133_static_mut.rs      # 对照修复版
//   bash tools/check_errors.sh e0133_static_mut                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0133） =====
static mut COUNTER: u32 = 0;

pub fn bump() {
    COUNTER += 1;
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0133_static_mut.rs 内容相同）。
pub mod fixed {
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    pub fn bump() {
        COUNTER.fetch_add(1, Ordering::Relaxed);
    }
}
