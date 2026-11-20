// expect: warn:while_true
// 编译错误博物馆 · lint while_true · 用 while true 代替 loop
//
// 【心智模型】
// `loop` 表达式的类型可以是 `!`，也可以通过 `break value` 产生值；编译器因此能做更准确的流程分析（例如初始化检查）。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_while_true.rs
//   diff -u errors/lint_while_true.rs errors/fixed/lint_while_true.rs      # 对照修复版
//   bash tools/check_errors.sh lint_while_true                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 rustc 警告 while_true =====
pub fn f() -> i32 {
    let mut n = 0;
    while true {
        n += 1;
        if n > 3 {
            break;
        }
    }
    n
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_while_true.rs 内容相同）。
pub mod fixed {
    pub fn f() -> i32 {
        let mut n = 0;
        loop {
            n += 1;
            if n > 3 {
                break;
            }
        }
        n
    }
}
