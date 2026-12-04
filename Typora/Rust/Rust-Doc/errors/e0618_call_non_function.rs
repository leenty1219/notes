// expect: E0618
// 编译错误博物馆 · E0618 · 把不是函数的东西当函数调用
//
// 【心智模型】
// 调用 `f()` 需要 f 实现 `Fn*` 系列 trait。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0618_call_non_function.rs
//   diff -u errors/e0618_call_non_function.rs errors/fixed/e0618_call_non_function.rs      # 对照修复版
//   bash tools/check_errors.sh e0618_call_non_function                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0618） =====
pub fn demo() {
    let x = 1;
    x();
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0618_call_non_function.rs 内容相同）。
pub mod fixed {
    pub fn demo() -> i32 {
        let x = || 1;
        x()
    }
}
