// expect: E0435
// 编译错误博物馆 · E0435 · 数组长度必须是编译期常量
//
// 【心智模型】
// 数组类型 `[T; N]` 的 N 是类型的一部分，必须在编译期已知，才能在栈上布局。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0435_non_constant_in_const.rs
//   diff -u errors/e0435_non_constant_in_const.rs errors/fixed/e0435_non_constant_in_const.rs      # 对照修复版
//   bash tools/check_errors.sh e0435_non_constant_in_const                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0435） =====
pub fn make(n: usize) -> usize {
    let a = [0; n];
    a.len()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0435_non_constant_in_const.rs 内容相同）。
pub mod fixed {
    pub fn make(n: usize) -> usize {
        let a = vec![0; n];
        a.len()
    }
}
