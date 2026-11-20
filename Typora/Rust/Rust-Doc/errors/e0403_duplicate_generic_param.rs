// expect: E0403
// 编译错误博物馆 · E0403 · 泛型参数重名
//
// 【心智模型】
// 泛型参数名就是类型变量名，需要唯一。旧版本里生命周期重名是 E0263，现在也归入 E0403。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0403_duplicate_generic_param.rs
//   diff -u errors/e0403_duplicate_generic_param.rs errors/fixed/e0403_duplicate_generic_param.rs      # 对照修复版
//   bash tools/check_errors.sh e0403_duplicate_generic_param                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0403） =====
pub fn pair<T, T>(_a: T, _b: T) {}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0403_duplicate_generic_param.rs 内容相同）。
pub mod fixed {
    pub fn pair<T, U>(_a: T, _b: U) {}
}
