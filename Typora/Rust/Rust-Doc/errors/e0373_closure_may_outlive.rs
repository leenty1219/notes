// expect: E0373
// 编译错误博物馆 · E0373 · 闭包可能比它借用的变量活得更久
//
// 【心智模型】
// spawn 出去的线程没有"在函数返回前结束"的保证，所以闭包不能借用局部变量，只能拥有它们（`move`）。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0373_closure_may_outlive.rs
//   diff -u errors/e0373_closure_may_outlive.rs errors/fixed/e0373_closure_may_outlive.rs      # 对照修复版
//   bash tools/check_errors.sh e0373_closure_may_outlive                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0373） =====
use std::thread;

pub fn demo() {
    let v = vec![1, 2, 3];
    let h = thread::spawn(|| println!("{v:?}"));
    h.join().unwrap();
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0373_closure_may_outlive.rs 内容相同）。
pub mod fixed {
    use std::thread;

    pub fn demo() {
        let v = vec![1, 2, 3];
        let h = thread::spawn(move || println!("{v:?}"));
        h.join().unwrap();
    }
}
