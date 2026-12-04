// expect: E0204
// 编译错误博物馆 · E0204 · 含非 Copy 字段的类型不能 derive Copy
//
// 【心智模型】
// Copy 表示"按位拷贝就是完整拷贝"。String 内部有堆指针，按位拷贝会产生两个主人，所以含 String 的类型不可能是 Copy。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0204_copy_non_copy_field.rs
//   diff -u errors/e0204_copy_non_copy_field.rs errors/fixed/e0204_copy_non_copy_field.rs      # 对照修复版
//   bash tools/check_errors.sh e0204_copy_non_copy_field                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0204） =====
#[derive(Clone, Copy)]
pub struct Person {
    pub name: String,
    pub age: u32,
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0204_copy_non_copy_field.rs 内容相同）。
pub mod fixed {
    #[derive(Clone)]
    pub struct Person {
        pub name: String,
        pub age: u32,
    }
}
