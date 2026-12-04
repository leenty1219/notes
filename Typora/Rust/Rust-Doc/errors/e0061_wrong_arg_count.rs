// expect: E0061
// 编译错误博物馆 · E0061 · 函数调用的参数个数不对
//
// 【心智模型】
// Rust 没有重载，也没有默认参数。每个函数有且仅有一种签名。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0061_wrong_arg_count.rs
//   diff -u errors/e0061_wrong_arg_count.rs errors/fixed/e0061_wrong_arg_count.rs      # 对照修复版
//   bash tools/check_errors.sh e0061_wrong_arg_count                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0061） =====
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn demo() -> i32 {
    add(1)
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0061_wrong_arg_count.rs 内容相同）。
pub mod fixed {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn demo() -> i32 {
        add(1, 2)
    }
}
