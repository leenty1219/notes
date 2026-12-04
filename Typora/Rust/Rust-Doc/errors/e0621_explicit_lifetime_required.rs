// expect: E0621
// 编译错误博物馆 · E0621 · 参数需要显式生命周期
//
// 【心智模型】
// 签名承诺返回值至少活到 'a，而 y 的寿命没有任何保证，编译器不能让它混进返回值。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0621_explicit_lifetime_required.rs
//   diff -u errors/e0621_explicit_lifetime_required.rs errors/fixed/e0621_explicit_lifetime_required.rs      # 对照修复版
//   bash tools/check_errors.sh e0621_explicit_lifetime_required                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0621） =====
pub fn pick<'a>(x: &'a i32, y: &i32) -> &'a i32 {
    if *x > *y { x } else { y }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0621_explicit_lifetime_required.rs 内容相同）。
pub mod fixed {
    pub fn pick<'a>(x: &'a i32, y: &'a i32) -> &'a i32 {
        if *x > *y { x } else { y }
    }
}
