// expect: E0609
// 编译错误博物馆 · E0609 · 结构体没有这个字段
//
// 【心智模型】
// 字段在编译期完全确定，访问不存在的字段是静态错误（不像 JS 得到 undefined）。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0609_no_field.rs
//   diff -u errors/e0609_no_field.rs errors/fixed/e0609_no_field.rs      # 对照修复版
//   bash tools/check_errors.sh e0609_no_field                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0609） =====
pub struct P {
    pub x: i32,
}

pub fn get(p: &P) -> i32 {
    p.y
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0609_no_field.rs 内容相同）。
pub mod fixed {
    pub struct P {
        pub x: i32,
    }

    pub fn get(p: &P) -> i32 {
        p.x
    }
}
