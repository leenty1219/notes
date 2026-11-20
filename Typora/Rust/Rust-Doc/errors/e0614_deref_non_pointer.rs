// expect: E0614
// 编译错误博物馆 · E0614 · 对不是指针的值解引用
//
// 【心智模型】
// 解引用是"沿着指针找到目标"；x 本身就是目标值。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0614_deref_non_pointer.rs
//   diff -u errors/e0614_deref_non_pointer.rs errors/fixed/e0614_deref_non_pointer.rs      # 对照修复版
//   bash tools/check_errors.sh e0614_deref_non_pointer                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0614） =====
pub fn f(x: u32) -> u32 {
    *x
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0614_deref_non_pointer.rs 内容相同）。
pub mod fixed {
    pub fn f(x: u32) -> u32 {
        x
    }
}
