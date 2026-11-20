// expect: E0502
// 编译错误博物馆 · E0502 · 遍历时修改同一个集合
//
// 【心智模型】
// 迭代器内部保存着指向 v 的指针。循环中 push 会让这个指针失效（C++ 的"迭代器失效"）。Rust 在编译期杜绝它。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0502_push_while_iterating.rs
//   diff -u errors/e0502_push_while_iterating.rs errors/fixed/e0502_push_while_iterating.rs      # 对照修复版
//   bash tools/check_errors.sh e0502_push_while_iterating                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0502） =====
pub fn demo() {
    let mut v = vec![1, 2, 3];
    for x in &v {
        if *x == 2 {
            v.push(4);
        }
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0502_push_while_iterating.rs 内容相同）。
pub mod fixed {
    pub fn demo() {
        let mut v = vec![1, 2, 3];
        let mut extra = Vec::new();
        for x in &v {
            if *x == 2 {
                extra.push(4);
            }
        }
        v.extend(extra);
    }
}
