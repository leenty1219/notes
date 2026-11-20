// expect: E0599
// 编译错误博物馆 · E0599 · 方法存在，但泛型参数不满足它的约束
//
// 【心智模型】
// `impl<T: Clone> Clone for Vec<T>`：方法只在约束成立时才存在，所以不是"签名不对"，而是"这个类型根本没有这个方法"。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0599_trait_bounds_not_satisfied.rs
//   diff -u errors/e0599_trait_bounds_not_satisfied.rs errors/fixed/e0599_trait_bounds_not_satisfied.rs      # 对照修复版
//   bash tools/check_errors.sh e0599_trait_bounds_not_satisfied                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0599） =====
pub struct Item;

pub fn demo() {
    let v = vec![Item];
    let _w = v.clone();
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0599_trait_bounds_not_satisfied.rs 内容相同）。
pub mod fixed {
    #[derive(Clone)]
    pub struct Item;

    pub fn demo() {
        let v = vec![Item];
        let _w = v.clone();
    }
}
