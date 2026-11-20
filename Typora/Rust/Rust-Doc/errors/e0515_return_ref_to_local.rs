// expect: E0515
// 编译错误博物馆 · E0515 · 返回了指向局部变量的引用
//
// 【心智模型】
// 局部变量在函数返回时被释放，引用指向的内存立刻失效。C/C++ 里这是经典的悬空指针，Rust 直接拒绝。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0515_return_ref_to_local.rs
//   diff -u errors/e0515_return_ref_to_local.rs errors/fixed/e0515_return_ref_to_local.rs      # 对照修复版
//   bash tools/check_errors.sh e0515_return_ref_to_local                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0515） =====
pub fn first_upper(s: &str) -> &str {
    let owned = s.to_uppercase();
    &owned[..1]
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0515_return_ref_to_local.rs 内容相同）。
pub mod fixed {
    pub fn first_upper(s: &str) -> String {
        let owned = s.to_uppercase();
        owned[..1].to_string()
    }
}
