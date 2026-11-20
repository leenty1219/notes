// expect: E0381
// 编译错误博物馆 · E0381 · 使用了可能未初始化的变量
//
// 【心智模型】
// Rust 没有"默认零值"。变量必须在所有可能的控制流路径上都先赋值再读取，编译器做的是流分析。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0381_uninitialized.rs
//   diff -u errors/e0381_uninitialized.rs errors/fixed/e0381_uninitialized.rs      # 对照修复版
//   bash tools/check_errors.sh e0381_uninitialized                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0381） =====
pub fn demo(flag: bool) -> i32 {
    let x: i32;
    if flag {
        x = 1;
    }
    x
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0381_uninitialized.rs 内容相同）。
pub mod fixed {
    pub fn demo(flag: bool) -> i32 {
        let x = if flag { 1 } else { 0 };
        x
    }
}
