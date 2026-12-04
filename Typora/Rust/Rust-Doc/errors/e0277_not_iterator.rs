// expect: E0277
// 编译错误博物馆 · E0277 · for 循环里放了一个不是迭代器的东西
//
// 【心智模型】
// for 循环就是在对 `IntoIterator::into_iter(expr)` 反复调用 next。单个整数不是"一串东西"。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0277_not_iterator.rs
//   diff -u errors/e0277_not_iterator.rs errors/fixed/e0277_not_iterator.rs      # 对照修复版
//   bash tools/check_errors.sh e0277_not_iterator                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0277） =====
pub fn demo() {
    for i in 5 {
        println!("{i}");
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0277_not_iterator.rs 内容相同）。
pub mod fixed {
    pub fn demo() {
        for i in 0..5 {
            println!("{i}");
        }
    }
}
