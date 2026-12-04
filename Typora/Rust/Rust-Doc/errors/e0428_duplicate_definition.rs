// expect: E0428
// 编译错误博物馆 · E0428 · 同一个作用域里重复定义同名项
//
// 【心智模型】
// 同一模块里，类型命名空间的名字必须唯一。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0428_duplicate_definition.rs
//   diff -u errors/e0428_duplicate_definition.rs errors/fixed/e0428_duplicate_definition.rs      # 对照修复版
//   bash tools/check_errors.sh e0428_duplicate_definition                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0428） =====
pub struct A;
pub struct A;

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0428_duplicate_definition.rs 内容相同）。
pub mod fixed {
    pub struct A;

    pub mod other {
        pub struct A;
    }
}
