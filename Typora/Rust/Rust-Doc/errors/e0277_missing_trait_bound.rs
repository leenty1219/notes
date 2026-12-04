// expect: E0277
// 编译错误博物馆 · E0277 · 泛型函数缺少 trait 约束
//
// 【心智模型】
// 泛型函数在定义处就被完整类型检查。T 能做什么，全靠 where/尖括号里的约束。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0277_missing_trait_bound.rs
//   diff -u errors/e0277_missing_trait_bound.rs errors/fixed/e0277_missing_trait_bound.rs      # 对照修复版
//   bash tools/check_errors.sh e0277_missing_trait_bound                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0277） =====
pub fn show<T>(x: T) {
    println!("{x}");
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0277_missing_trait_bound.rs 内容相同）。
pub mod fixed {
    pub fn show<T: std::fmt::Display>(x: T) {
        println!("{x}");
    }
}
