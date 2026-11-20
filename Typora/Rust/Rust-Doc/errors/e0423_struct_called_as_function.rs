// expect: E0423
// 编译错误博物馆 · E0423 · 把有名字段的结构体当函数或值使用
//
// 【心智模型】
// 结构体有三种形态：具名字段 `P { x }`、元组 `P(i32)`、单元 `P`，构造语法各不相同。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0423_struct_called_as_function.rs
//   diff -u errors/e0423_struct_called_as_function.rs errors/fixed/e0423_struct_called_as_function.rs      # 对照修复版
//   bash tools/check_errors.sh e0423_struct_called_as_function                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0423） =====
pub struct P {
    pub x: i32,
}

pub fn make() -> P {
    P(1)
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0423_struct_called_as_function.rs 内容相同）。
pub mod fixed {
    pub struct P {
        pub x: i32,
    }

    pub fn make() -> P {
        P { x: 1 }
    }
}
