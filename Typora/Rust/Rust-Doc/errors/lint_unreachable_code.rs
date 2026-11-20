// expect: warn:unreachable_code
// 编译错误博物馆 · lint unreachable_code · 永远执行不到的代码
//
// 【心智模型】
// 编译器知道 `return` 的类型是 `!`（never），后面的语句没有任何路径能到达。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_unreachable_code.rs
//   diff -u errors/lint_unreachable_code.rs errors/fixed/lint_unreachable_code.rs      # 对照修复版
//   bash tools/check_errors.sh lint_unreachable_code                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 rustc 警告 unreachable_code =====
pub fn f() -> i32 {
    return 1;
    println!("never");
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_unreachable_code.rs 内容相同）。
pub mod fixed {
    pub fn f() -> i32 {
        println!("once");
        1
    }
}
