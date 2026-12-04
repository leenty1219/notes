// expect: msg:extern blocks must be unsafe
// 编译错误博物馆 · 无错误码 · 2024 版 extern 块必须写 unsafe
//
// 【心智模型】
// 声明外部函数时，签名是否正确无法被编译器核实，所以"声明"这个动作本身要担保。在块里可以逐项标 `safe`/`unsafe`。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/msg_unsafe_extern_block.rs
//   diff -u errors/msg_unsafe_extern_block.rs errors/fixed/msg_unsafe_extern_block.rs      # 对照修复版
//   bash tools/check_errors.sh msg_unsafe_extern_block                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（无错误码，错误信息含 “extern blocks must be unsafe”） =====
extern "C" {
    pub fn abs(x: i32) -> i32;
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/msg_unsafe_extern_block.rs 内容相同）。
pub mod fixed {
    unsafe extern "C" {
        pub safe fn abs(x: i32) -> i32;
    }
}
