// expect: msg:unsafe attribute used without unsafe
// 编译错误博物馆 · 无错误码 · 2024 版 no_mangle 属性必须写成 unsafe(...)
//
// 【心智模型】
// 导出一个不改名的符号可能覆盖别人的同名符号，导致 UB，所以要明确 unsafe。`export_name`、`link_section` 同理。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/msg_unsafe_attribute.rs
//   diff -u errors/msg_unsafe_attribute.rs errors/fixed/msg_unsafe_attribute.rs      # 对照修复版
//   bash tools/check_errors.sh msg_unsafe_attribute                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（无错误码，错误信息含 “unsafe attribute used without unsafe”） =====
#[no_mangle]
pub extern "C" fn exported() {}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/msg_unsafe_attribute.rs 内容相同）。
pub mod fixed {
    #[unsafe(no_mangle)]
    pub extern "C" fn exported() {}
}
