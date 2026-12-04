// expect: E0369
// 编译错误博物馆 · E0369 · 自定义类型不能直接用 ==、+ 等运算符
//
// 【心智模型】
// `a == b` 展开为 `PartialEq::eq(&a, &b)`，`a + b` 展开为 `Add::add(a, b)`。没有 impl 就没有运算符。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0369_binary_op_missing.rs
//   diff -u errors/e0369_binary_op_missing.rs errors/fixed/e0369_binary_op_missing.rs      # 对照修复版
//   bash tools/check_errors.sh e0369_binary_op_missing                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0369） =====
pub struct P {
    pub x: i32,
}

pub fn same(a: &P, b: &P) -> bool {
    a == b
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0369_binary_op_missing.rs 内容相同）。
pub mod fixed {
    #[derive(PartialEq)]
    pub struct P {
        pub x: i32,
    }

    pub fn same(a: &P, b: &P) -> bool {
        a == b
    }
}
