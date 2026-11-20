// expect: msg:lifetime may not live long enough
// 编译错误博物馆 · 无错误码 · lifetime may not live long enough
//
// 【心智模型】
// 'a 和 'b 是两个互不相关的寿命，把 'b 的引用当成 'a 的返回，等于承诺 'b 至少和 'a 一样长，签名里却没有这条保证。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/msg_lifetime_may_not_live_long_enough.rs
//   diff -u errors/msg_lifetime_may_not_live_long_enough.rs errors/fixed/msg_lifetime_may_not_live_long_enough.rs      # 对照修复版
//   bash tools/check_errors.sh msg_lifetime_may_not_live_long_enough                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（无错误码，错误信息含 “lifetime may not live long enough”） =====
pub fn pick<'a, 'b>(x: &'a str, y: &'b str) -> &'a str {
    if x.is_empty() { y } else { x }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/msg_lifetime_may_not_live_long_enough.rs 内容相同）。
pub mod fixed {
    pub fn pick<'a, 'b: 'a>(x: &'a str, y: &'b str) -> &'a str {
        if x.is_empty() { y } else { x }
    }
}
