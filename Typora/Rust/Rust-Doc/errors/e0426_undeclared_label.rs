// expect: E0426
// 编译错误博物馆 · E0426 · break/continue 的标签不存在
//
// 【心智模型】
// 标签是循环的名字，用来跳出多层循环。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0426_undeclared_label.rs
//   diff -u errors/e0426_undeclared_label.rs errors/fixed/e0426_undeclared_label.rs      # 对照修复版
//   bash tools/check_errors.sh e0426_undeclared_label                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0426） =====
pub fn f() {
    loop {
        break 'outer;
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0426_undeclared_label.rs 内容相同）。
pub mod fixed {
    pub fn f() {
        'outer: loop {
            loop {
                break 'outer;
            }
        }
    }
}
