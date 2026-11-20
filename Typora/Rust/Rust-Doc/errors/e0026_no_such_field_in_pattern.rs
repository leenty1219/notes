// expect: E0026
// 编译错误博物馆 · E0026 · 模式里引用了不存在的字段
//
// 【心智模型】
// 与 E0609 同类，只是出现在模式里。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0026_no_such_field_in_pattern.rs
//   diff -u errors/e0026_no_such_field_in_pattern.rs errors/fixed/e0026_no_such_field_in_pattern.rs      # 对照修复版
//   bash tools/check_errors.sh e0026_no_such_field_in_pattern                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0026） =====
pub struct P {
    pub x: i32,
}

pub fn get(p: P) -> i32 {
    let P { z, .. } = p;
    z
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0026_no_such_field_in_pattern.rs 内容相同）。
pub mod fixed {
    pub struct P {
        pub x: i32,
    }

    pub fn get(p: P) -> i32 {
        let P { x } = p;
        x
    }
}
