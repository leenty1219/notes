// expect: E0521
// 编译错误博物馆 · E0521 · 借来的数据逃出了函数
//
// 【心智模型】
// 引用参数只保证在本次调用期间有效，而 spawn 出去的线程需要 `'static`，两个要求冲突。加 `move` 也没用：移动进去的仍然是个引用。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0521_borrowed_data_escapes.rs
//   diff -u errors/e0521_borrowed_data_escapes.rs errors/fixed/e0521_borrowed_data_escapes.rs      # 对照修复版
//   bash tools/check_errors.sh e0521_borrowed_data_escapes                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0521） =====
use std::thread;

pub fn demo(data: &[i32]) {
    thread::spawn(move || println!("{data:?}"));
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0521_borrowed_data_escapes.rs 内容相同）。
pub mod fixed {
    use std::thread;

    pub fn demo(data: &[i32]) {
        let owned = data.to_vec();
        thread::spawn(move || println!("{owned:?}"));
    }
}
