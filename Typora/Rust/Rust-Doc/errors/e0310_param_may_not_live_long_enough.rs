// expect: E0310
// 编译错误博物馆 · E0310 · 泛型参数 T 可能活得不够久
//
// 【心智模型】
// `Box<dyn Debug>` 默认等价于 `Box<dyn Debug + 'static>`。而一个泛型 T 可能是 `&'tmp str` 之类的短命类型，装进去会悬空。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0310_param_may_not_live_long_enough.rs
//   diff -u errors/e0310_param_may_not_live_long_enough.rs errors/fixed/e0310_param_may_not_live_long_enough.rs      # 对照修复版
//   bash tools/check_errors.sh e0310_param_may_not_live_long_enough                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0310） =====
use std::fmt::Debug;

pub fn boxed<T: Debug>(x: T) -> Box<dyn Debug> {
    Box::new(x)
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0310_param_may_not_live_long_enough.rs 内容相同）。
pub mod fixed {
    use std::fmt::Debug;

    pub fn boxed<T: Debug + 'static>(x: T) -> Box<dyn Debug> {
        Box::new(x)
    }
}
