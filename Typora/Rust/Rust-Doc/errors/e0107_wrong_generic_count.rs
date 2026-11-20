// expect: E0107
// 编译错误博物馆 · E0107 · 泛型参数个数不对
//
// 【心智模型】
// `Option<T>` 只有一个类型参数。`Result<T, E>` 有两个，`HashMap<K, V>` 也是两个。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0107_wrong_generic_count.rs
//   diff -u errors/e0107_wrong_generic_count.rs errors/fixed/e0107_wrong_generic_count.rs      # 对照修复版
//   bash tools/check_errors.sh e0107_wrong_generic_count                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0107） =====
pub fn f(_x: Option<i32, i32>) {}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0107_wrong_generic_count.rs 内容相同）。
pub mod fixed {
    pub fn f(_x: Option<i32>) {}
}
