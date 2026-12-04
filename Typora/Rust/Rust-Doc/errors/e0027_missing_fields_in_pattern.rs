// expect: E0027
// 编译错误博物馆 · E0027 · 结构体模式没有写全字段
//
// 【心智模型】
// 加 `..` 明确表示"我知道还有别的字段，只是不关心"，之后给结构体加字段也不会让这里出错。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0027_missing_fields_in_pattern.rs
//   diff -u errors/e0027_missing_fields_in_pattern.rs errors/fixed/e0027_missing_fields_in_pattern.rs      # 对照修复版
//   bash tools/check_errors.sh e0027_missing_fields_in_pattern                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0027） =====
pub struct P {
    pub x: i32,
    pub y: i32,
}

pub fn get(p: P) -> i32 {
    let P { x } = p;
    x
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0027_missing_fields_in_pattern.rs 内容相同）。
pub mod fixed {
    pub struct P {
        pub x: i32,
        pub y: i32,
    }

    pub fn get(p: P) -> i32 {
        let P { x, .. } = p;
        x
    }
}
