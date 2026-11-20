// expect: E0586
// 编译错误博物馆 · E0586 · 闭区间 `..=` 缺少右端点
//
// 【心智模型】
// `a..` 表示"到末尾"，`a..=b` 表示"包含 b"；"包含到无穷"没有意义。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0586_inclusive_range_no_end.rs
//   diff -u errors/e0586_inclusive_range_no_end.rs errors/fixed/e0586_inclusive_range_no_end.rs      # 对照修复版
//   bash tools/check_errors.sh e0586_inclusive_range_no_end                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0586） =====
pub fn tail(v: &[i32]) -> &[i32] {
    &v[1..=]
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0586_inclusive_range_no_end.rs 内容相同）。
pub mod fixed {
    pub fn tail(v: &[i32]) -> &[i32] {
        &v[1..]
    }
}
