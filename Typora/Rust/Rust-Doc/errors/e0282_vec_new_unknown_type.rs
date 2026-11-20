// expect: E0282
// 编译错误博物馆 · E0282 · 编译器无法推断类型
//
// 【心智模型】
// Rust 的类型推断是"局部且基于使用"的：能从后续使用推出来就不用写，推不出来就要你补上。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0282_vec_new_unknown_type.rs
//   diff -u errors/e0282_vec_new_unknown_type.rs errors/fixed/e0282_vec_new_unknown_type.rs      # 对照修复版
//   bash tools/check_errors.sh e0282_vec_new_unknown_type                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0282） =====
pub fn demo() {
    let v = Vec::new();
    println!("{}", v.len());
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0282_vec_new_unknown_type.rs 内容相同）。
pub mod fixed {
    pub fn demo() {
        let v: Vec<i32> = Vec::new();
        println!("{}", v.len());
    }
}
