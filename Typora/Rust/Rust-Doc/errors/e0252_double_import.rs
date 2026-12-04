// expect: E0252
// 编译错误博物馆 · E0252 · 两个 use 引入了同一个名字
//
// 【心智模型】
// 一个作用域里一个名字只能指向一个东西。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0252_double_import.rs
//   diff -u errors/e0252_double_import.rs errors/fixed/e0252_double_import.rs      # 对照修复版
//   bash tools/check_errors.sh e0252_double_import                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0252） =====
use std::fmt::Result;
use std::io::Result;

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0252_double_import.rs 内容相同）。
pub mod fixed {
    use std::fmt::Result;
    use std::io::Result as IoResult;

    pub fn a() -> Result {
        Ok(())
    }

    pub fn b() -> IoResult<()> {
        Ok(())
    }
}
