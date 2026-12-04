// expect: E0369
// 编译错误博物馆 · E0369 · 泛型 T 不能直接相加
//
// 【心智模型】
// 泛型代码只能使用约束里声明过的能力，这样函数体能在定义处就被完整检查（不像 C++ 模板在实例化时才报错）。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0369_generic_add.rs
//   diff -u errors/e0369_generic_add.rs errors/fixed/e0369_generic_add.rs      # 对照修复版
//   bash tools/check_errors.sh e0369_generic_add                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0369） =====
pub fn add<T>(a: T, b: T) -> T {
    a + b
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0369_generic_add.rs 内容相同）。
pub mod fixed {
    use std::ops::Add;

    pub fn add<T: Add<Output = T>>(a: T, b: T) -> T {
        a + b
    }
}
