// expect: E0040
// 编译错误博物馆 · E0040 · 手动调用了 drop 方法
//
// 【心智模型】
// 编译器会在作用域结束时自动调用 drop。如果允许手动调用，值之后还会被再 drop 一次（double free）。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0040_explicit_drop_call.rs
//   diff -u errors/e0040_explicit_drop_call.rs errors/fixed/e0040_explicit_drop_call.rs      # 对照修复版
//   bash tools/check_errors.sh e0040_explicit_drop_call                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0040） =====
pub struct Res;

impl Drop for Res {
    fn drop(&mut self) {}
}

pub fn demo() {
    let r = Res;
    r.drop();
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0040_explicit_drop_call.rs 内容相同）。
pub mod fixed {
    pub struct Res;

    impl Drop for Res {
        fn drop(&mut self) {}
    }

    pub fn demo() {
        let r = Res;
        drop(r);
    }
}
