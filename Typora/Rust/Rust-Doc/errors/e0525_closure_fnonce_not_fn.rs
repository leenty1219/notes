// expect: E0525
// 编译错误博物馆 · E0525 · 闭包只能调用一次，却被要求可以多次调用
//
// 【心智模型】
// 闭包有三档：`Fn`（只读）⊂ `FnMut`（可改）⊂ `FnOnce`（可消耗）。闭包体做了什么，决定它实现哪几档。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0525_closure_fnonce_not_fn.rs
//   diff -u errors/e0525_closure_fnonce_not_fn.rs errors/fixed/e0525_closure_fnonce_not_fn.rs      # 对照修复版
//   bash tools/check_errors.sh e0525_closure_fnonce_not_fn                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0525） =====
pub fn call_twice<F: Fn()>(f: F) {
    f();
    f();
}

pub fn demo() {
    let s = String::from("a");
    let c = move || drop(s);
    call_twice(c);
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0525_closure_fnonce_not_fn.rs 内容相同）。
pub mod fixed {
    pub fn call_once<F: FnOnce()>(f: F) {
        f();
    }

    pub fn demo() {
        let s = String::from("a");
        call_once(move || drop(s));
    }
}
