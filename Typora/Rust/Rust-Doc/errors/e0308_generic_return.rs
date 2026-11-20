// expect: E0308
// 编译错误博物馆 · E0308 · 泛型函数里返回了具体类型
//
// 【心智模型】
// 泛型函数必须对"所有满足约束的 T"都成立。返回 `0` 只对 T = i32 成立，所以被拒绝。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0308_generic_return.rs
//   diff -u errors/e0308_generic_return.rs errors/fixed/e0308_generic_return.rs      # 对照修复版
//   bash tools/check_errors.sh e0308_generic_return                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0308） =====
pub fn zero<T>() -> T {
    0
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0308_generic_return.rs 内容相同）。
pub mod fixed {
    pub fn zero<T: Default>() -> T {
        T::default()
    }
}
