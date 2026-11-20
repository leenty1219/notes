// expect: E0593
// 编译错误博物馆 · E0593 · 闭包参数个数与调用方期望的不一致
//
// 【心智模型】
// 迭代器适配器规定了回调的签名，`map` 的回调只接收一个元素。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0593_closure_arg_count.rs
//   diff -u errors/e0593_closure_arg_count.rs errors/fixed/e0593_closure_arg_count.rs      # 对照修复版
//   bash tools/check_errors.sh e0593_closure_arg_count                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0593） =====
pub fn demo(v: &[i32]) -> Vec<i32> {
    v.iter().map(|a, b| a + b).collect()
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0593_closure_arg_count.rs 内容相同）。
pub mod fixed {
    pub fn demo(v: &[i32]) -> Vec<i32> {
        v.windows(2).map(|w| w[0] + w[1]).collect()
    }
}
