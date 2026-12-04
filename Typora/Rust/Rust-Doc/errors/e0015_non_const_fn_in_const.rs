// expect: E0015
// 编译错误博物馆 · E0015 · 在常量里调用了非 const 函数
//
// 【心智模型】
// 常量由编译器求值并写进二进制。`String::from` 需要堆分配，编译期不允许。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0015_non_const_fn_in_const.rs
//   diff -u errors/e0015_non_const_fn_in_const.rs errors/fixed/e0015_non_const_fn_in_const.rs      # 对照修复版
//   bash tools/check_errors.sh e0015_non_const_fn_in_const                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0015） =====
pub const NAME: String = String::from("x");

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0015_non_const_fn_in_const.rs 内容相同）。
pub mod fixed {
    pub const NAME: &str = "x";
}
