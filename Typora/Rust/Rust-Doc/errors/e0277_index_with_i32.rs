// expect: E0277
// 编译错误博物馆 · E0277 · 用 i32 做下标
//
// 【心智模型】
// 下标是内存偏移量，不可能为负。Rust 用 usize 表示"能装下内存地址的无符号数"，不会替你转换。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0277_index_with_i32.rs
//   diff -u errors/e0277_index_with_i32.rs errors/fixed/e0277_index_with_i32.rs      # 对照修复版
//   bash tools/check_errors.sh e0277_index_with_i32                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0277） =====
pub fn at(v: &[i32], i: i32) -> i32 {
    v[i]
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0277_index_with_i32.rs 内容相同）。
pub mod fixed {
    pub fn at(v: &[i32], i: usize) -> i32 {
        v[i]
    }
}
