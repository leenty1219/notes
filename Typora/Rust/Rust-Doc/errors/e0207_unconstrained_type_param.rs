// expect: E0207
// 编译错误博物馆 · E0207 · impl 的泛型参数没有被用到
//
// 【心智模型】
// 编译器必须能根据 impl 头 `S` 反推出 T 是什么，否则调用方法时不知道该用哪个 T。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0207_unconstrained_type_param.rs
//   diff -u errors/e0207_unconstrained_type_param.rs errors/fixed/e0207_unconstrained_type_param.rs      # 对照修复版
//   bash tools/check_errors.sh e0207_unconstrained_type_param                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0207） =====
pub struct S;

impl<T: Default> S {
    pub fn make() -> i32 {
        0
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0207_unconstrained_type_param.rs 内容相同）。
pub mod fixed {
    pub struct S;

    impl S {
        pub fn make<T: Default>() -> T {
            T::default()
        }
    }
}
