// expect: E0382
// 编译错误博物馆 · E0382 · 移进线程闭包后又在原线程使用
//
// 【心智模型】
// `move` 就是所有权转移，规则与普通赋值完全一样。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0382_thread_move.rs
//   diff -u errors/e0382_thread_move.rs errors/fixed/e0382_thread_move.rs      # 对照修复版
//   bash tools/check_errors.sh e0382_thread_move                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0382） =====
use std::thread;

pub fn demo() {
    let v = vec![1, 2, 3];
    let h = thread::spawn(move || println!("{v:?}"));
    println!("{}", v.len());
    h.join().unwrap();
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0382_thread_move.rs 内容相同）。
pub mod fixed {
    use std::thread;

    pub fn demo() {
        let v = vec![1, 2, 3];
        let v2 = v.clone();
        let h = thread::spawn(move || println!("{v2:?}"));
        println!("{}", v.len());
        h.join().unwrap();
    }
}
