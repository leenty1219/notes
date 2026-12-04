// expect: E0261
// 编译错误博物馆 · E0261 · 使用了没有声明的生命周期
//
// 【心智模型】
// 生命周期和泛型类型参数一样，是需要声明的名字。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0261_undeclared_lifetime.rs
//   diff -u errors/e0261_undeclared_lifetime.rs errors/fixed/e0261_undeclared_lifetime.rs      # 对照修复版
//   bash tools/check_errors.sh e0261_undeclared_lifetime                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0261） =====
pub fn first(x: &'a str) -> &'a str {
    x
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0261_undeclared_lifetime.rs 内容相同）。
pub mod fixed {
    pub fn first<'a>(x: &'a str) -> &'a str {
        x
    }
}
