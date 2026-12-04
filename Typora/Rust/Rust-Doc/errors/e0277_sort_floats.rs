// expect: E0277
// 编译错误博物馆 · E0277 · 对 f64 调用 sort
//
// 【心智模型】
// NaN 不等于自己，也不大于/小于任何数，所以浮点数不满足排序要求的"全序"。`sort` 要求 `Ord`，拒绝 f64。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0277_sort_floats.rs
//   diff -u errors/e0277_sort_floats.rs errors/fixed/e0277_sort_floats.rs      # 对照修复版
//   bash tools/check_errors.sh e0277_sort_floats                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0277） =====
pub fn demo() -> Vec<f64> {
    let mut v: Vec<f64> = vec![2.0, 1.0];
    v.sort();
    v
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0277_sort_floats.rs 内容相同）。
pub mod fixed {
    pub fn demo() -> Vec<f64> {
        let mut v: Vec<f64> = vec![2.0, 1.0];
        v.sort_by(|a, b| a.total_cmp(b));
        v
    }
}
