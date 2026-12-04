// expect: warn:dropping_copy_types
// 编译错误博物馆 · lint dropping_copy_types · 对 Copy 类型调用 drop
//
// 【心智模型】
// `drop(x)` 把 x 移进函数。对 Copy 类型来说移动就是拷贝，原变量仍然可用，什么也没释放。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_dropping_copy_types.rs
//   diff -u errors/lint_dropping_copy_types.rs errors/fixed/lint_dropping_copy_types.rs      # 对照修复版
//   bash tools/check_errors.sh lint_dropping_copy_types                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 rustc 警告 dropping_copy_types =====
pub fn f() {
    let n = 5;
    drop(n);
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_dropping_copy_types.rs 内容相同）。
pub mod fixed {
    pub fn f() {
        let n = 5;
        println!("{n}");
    }
}
