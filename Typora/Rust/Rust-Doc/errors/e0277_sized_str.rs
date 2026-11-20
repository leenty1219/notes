// expect: E0277
// 编译错误博物馆 · E0277 · 把大小未知的类型放在栈上
//
// 【心智模型】
// 栈帧布局在编译期确定，每个局部变量需要固定大小。`str` 和 `[T]` 是"动态大小类型"(DST)，只能通过指针（`&`、`Box`、`Rc`）使用。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0277_sized_str.rs
//   diff -u errors/e0277_sized_str.rs errors/fixed/e0277_sized_str.rs      # 对照修复版
//   bash tools/check_errors.sh e0277_sized_str                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0277） =====
pub fn show(s: str) -> usize {
    s.len()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0277_sized_str.rs 内容相同）。
pub mod fixed {
    pub fn show(s: &str) -> usize {
        s.len()
    }
}
