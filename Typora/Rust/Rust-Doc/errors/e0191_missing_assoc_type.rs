// expect: E0191
// 编译错误博物馆 · E0191 · dyn Trait 缺少关联类型
//
// 【心智模型】
// 通过 trait object 调用 `next()` 返回 `Option<Self::Item>`，必须知道 Item 才能确定返回类型。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0191_missing_assoc_type.rs
//   diff -u errors/e0191_missing_assoc_type.rs errors/fixed/e0191_missing_assoc_type.rs      # 对照修复版
//   bash tools/check_errors.sh e0191_missing_assoc_type                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0191） =====
pub fn f(_i: Box<dyn Iterator>) {}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0191_missing_assoc_type.rs 内容相同）。
pub mod fixed {
    pub fn f(_i: Box<dyn Iterator<Item = i32>>) {}
}
