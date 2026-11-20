// expect: E0262
// 编译错误博物馆 · E0262 · 生命周期参数起了保留名字
//
// 【心智模型】
// `'static` 是语言内置的"整个程序运行期间"的生命周期，不能被重新声明。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0262_invalid_lifetime_name.rs
//   diff -u errors/e0262_invalid_lifetime_name.rs errors/fixed/e0262_invalid_lifetime_name.rs      # 对照修复版
//   bash tools/check_errors.sh e0262_invalid_lifetime_name                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0262） =====
pub fn show<'static>(x: &'static str) -> usize {
    x.len()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0262_invalid_lifetime_name.rs 内容相同）。
pub mod fixed {
    pub fn show(x: &'static str) -> usize {
        x.len()
    }
}
