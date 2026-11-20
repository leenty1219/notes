// expect: E0434
// 编译错误博物馆 · E0434 · 内部 fn 不能捕获外层变量
//
// 【心智模型】
// `fn` 是独立的、顶层级别的项，只是恰好写在函数里。能捕获环境的是闭包。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0434_fn_cannot_capture.rs
//   diff -u errors/e0434_fn_cannot_capture.rs errors/fixed/e0434_fn_cannot_capture.rs      # 对照修复版
//   bash tools/check_errors.sh e0434_fn_cannot_capture                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0434） =====
pub fn outer() -> i32 {
    let x = 1;
    fn inner() -> i32 {
        x
    }
    inner()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0434_fn_cannot_capture.rs 内容相同）。
pub mod fixed {
    pub fn outer() -> i32 {
        let x = 1;
        let inner = || x;
        inner()
    }
}
