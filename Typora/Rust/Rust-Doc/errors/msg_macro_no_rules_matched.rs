// expect: msg:unexpected end of macro invocation
// 编译错误博物馆 · 无错误码 · 宏调用与所有规则都不匹配
//
// 【心智模型】
// 宏接收的是 token 流，匹配发生在展开前，错误信息会直接指向宏定义里期望的下一个 token。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/msg_macro_no_rules_matched.rs
//   diff -u errors/msg_macro_no_rules_matched.rs errors/fixed/msg_macro_no_rules_matched.rs      # 对照修复版
//   bash tools/check_errors.sh msg_macro_no_rules_matched                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（无错误码，错误信息含 “unexpected end of macro invocation”） =====
macro_rules! add {
    ($a:expr, $b:expr) => {
        $a + $b
    };
}

pub fn demo() -> i32 {
    add!(1)
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/msg_macro_no_rules_matched.rs 内容相同）。
pub mod fixed {
    macro_rules! add {
        ($a:expr, $b:expr) => {
            $a + $b
        };
    }

    pub fn demo() -> i32 {
        add!(1, 2)
    }
}
