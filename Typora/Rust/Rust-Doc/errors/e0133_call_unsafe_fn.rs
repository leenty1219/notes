// expect: E0133
// 编译错误博物馆 · E0133 · 在安全代码里调用 unsafe 函数
//
// 【心智模型】
// unsafe 块是"我担保这里满足编译器无法检查的前提"的签字栏，把风险集中到少数几行。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0133_call_unsafe_fn.rs
//   diff -u errors/e0133_call_unsafe_fn.rs errors/fixed/e0133_call_unsafe_fn.rs      # 对照修复版
//   bash tools/check_errors.sh e0133_call_unsafe_fn                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0133） =====
pub unsafe fn dangerous() -> i32 {
    1
}

pub fn demo() -> i32 {
    dangerous()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0133_call_unsafe_fn.rs 内容相同）。
pub mod fixed {
    /// # Safety
    /// 无前置条件。
    pub unsafe fn dangerous() -> i32 {
        1
    }

    pub fn demo() -> i32 {
        // SAFETY: dangerous 没有任何前置条件。
        unsafe { dangerous() }
    }
}
