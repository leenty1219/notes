// expect: E0599
// 编译错误博物馆 · E0599 · 类型上没有这个方法
//
// 【心智模型】
// 方法解析会在类型自身、解引用链和所有在作用域内的 trait 里找名字，找不到才报错。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0599_method_not_found.rs
//   diff -u errors/e0599_method_not_found.rs errors/fixed/e0599_method_not_found.rs      # 对照修复版
//   bash tools/check_errors.sh e0599_method_not_found                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0599） =====
pub fn count(v: Vec<i32>) -> usize {
    v.length()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0599_method_not_found.rs 内容相同）。
pub mod fixed {
    pub fn count(v: Vec<i32>) -> usize {
        v.len()
    }
}
