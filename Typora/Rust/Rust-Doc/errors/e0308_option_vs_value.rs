// expect: E0308
// 编译错误博物馆 · E0308 · 把 Option<T> 当成 T 用
//
// 【心智模型】
// Rust 没有 null。"可能没有"是类型的一部分，你不处理 None 就拿不到里面的值。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0308_option_vs_value.rs
//   diff -u errors/e0308_option_vs_value.rs errors/fixed/e0308_option_vs_value.rs      # 对照修复版
//   bash tools/check_errors.sh e0308_option_vs_value                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0308） =====
pub fn first(v: &[i32]) -> i32 {
    v.first()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0308_option_vs_value.rs 内容相同）。
pub mod fixed {
    pub fn first(v: &[i32]) -> i32 {
        v.first().copied().unwrap_or(0)
    }
}
