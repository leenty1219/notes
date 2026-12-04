// expect: clippy:redundant_closure
// 编译错误博物馆 · clippy redundant_closure · 多余的闭包
//
// 【心智模型】
// 函数本身就是可调用的值，不需要再包一层闭包。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_redundant_closure.rs
//   diff -u errors/lint_clippy_redundant_closure.rs errors/fixed/lint_clippy_redundant_closure.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_redundant_closure                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 redundant_closure =====
fn double(x: i32) -> i32 {
    x * 2
}

pub fn f() -> Vec<i32> {
    (0..3).map(|x| double(x)).collect()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_redundant_closure.rs 内容相同）。
pub mod fixed {
    fn double(x: i32) -> i32 {
        x * 2
    }

    pub fn f() -> Vec<i32> {
        (0..3).map(double).collect()
    }
}
