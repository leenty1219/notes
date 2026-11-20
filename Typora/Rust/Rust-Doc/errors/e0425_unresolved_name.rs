// expect: E0425
// 编译错误博物馆 · E0425 · 找不到这个变量或函数
//
// 【心智模型】
// 名字只在定义它的块内可见；块结束，名字就消失了。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0425_unresolved_name.rs
//   diff -u errors/e0425_unresolved_name.rs errors/fixed/e0425_unresolved_name.rs      # 对照修复版
//   bash tools/check_errors.sh e0425_unresolved_name                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0425） =====
pub fn f() -> i32 {
    let count = 1;
    cout + 1
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0425_unresolved_name.rs 内容相同）。
pub mod fixed {
    pub fn f() -> i32 {
        let count = 1;
        count + 1
    }
}
