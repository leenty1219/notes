// expect: msg:cannot find macro
// 编译错误博物馆 · 无错误码 · 找不到这个宏
//
// 【心智模型】
// `macro_rules!` 宏按源码顺序展开：必须先定义，后使用。来自其他 crate 的宏要 `use crate_name::macro_name;`。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/msg_macro_not_found.rs
//   diff -u errors/msg_macro_not_found.rs errors/fixed/msg_macro_not_found.rs      # 对照修复版
//   bash tools/check_errors.sh msg_macro_not_found                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（无错误码，错误信息含 “cannot find macro”） =====
pub fn demo() -> i32 {
    my_macro!()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/msg_macro_not_found.rs 内容相同）。
pub mod fixed {
    macro_rules! my_macro {
        () => {
            1
        };
    }

    pub fn demo() -> i32 {
        my_macro!()
    }
}
