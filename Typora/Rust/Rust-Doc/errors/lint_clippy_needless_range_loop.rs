// expect: clippy:needless_range_loop
// 编译错误博物馆 · clippy needless_range_loop · 用下标遍历，其实直接遍历元素即可
//
// 【心智模型】
// 下标循环每次都做边界检查，也让读者去猜 i 有没有别的用途。迭代器更短，也更容易被优化。
//
// 【怎么玩】
//   clippy-driver --edition 2024 --crate-type lib --out-dir /tmp errors/lint_clippy_needless_range_loop.rs
//   diff -u errors/lint_clippy_needless_range_loop.rs errors/fixed/lint_clippy_needless_range_loop.rs      # 对照修复版
//   bash tools/check_errors.sh lint_clippy_needless_range_loop                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 clippy 警告 needless_range_loop =====
pub fn total(v: &[i32]) -> i32 {
    let mut s = 0;
    for i in 0..v.len() {
        s += v[i];
    }
    s
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_clippy_needless_range_loop.rs 内容相同）。
pub mod fixed {
    pub fn total(v: &[i32]) -> i32 {
        let mut s = 0;
        for x in v {
            s += *x;
        }
        s
    }
}
