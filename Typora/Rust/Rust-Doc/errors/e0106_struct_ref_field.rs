// expect: E0106
// 编译错误博物馆 · E0106 · 结构体里的引用字段没有生命周期
//
// 【心智模型】
// 结构体实例不能比它借用的数据活得更久，所以类型里必须带一个生命周期参数，让编译器能追踪这层关系。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0106_struct_ref_field.rs
//   diff -u errors/e0106_struct_ref_field.rs errors/fixed/e0106_struct_ref_field.rs      # 对照修复版
//   bash tools/check_errors.sh e0106_struct_ref_field                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0106） =====
pub struct Parser {
    pub input: &str,
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0106_struct_ref_field.rs 内容相同）。
pub mod fixed {
    pub struct Parser<'a> {
        pub input: &'a str,
    }
}
