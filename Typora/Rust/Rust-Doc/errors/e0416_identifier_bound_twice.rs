// expect: E0416
// 编译错误博物馆 · E0416 · 同一个模式里同一个名字绑定了两次
//
// 【心智模型】
// 绑定名要对应唯一的值；要表达"两个值相等"请用 match guard。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0416_identifier_bound_twice.rs
//   diff -u errors/e0416_identifier_bound_twice.rs errors/fixed/e0416_identifier_bound_twice.rs      # 对照修复版
//   bash tools/check_errors.sh e0416_identifier_bound_twice                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0416） =====
pub fn f(pair: (i32, i32)) -> i32 {
    let (a, a) = pair;
    a
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0416_identifier_bound_twice.rs 内容相同）。
pub mod fixed {
    pub fn f(pair: (i32, i32)) -> i32 {
        let (a, b) = pair;
        a + b
    }
}
