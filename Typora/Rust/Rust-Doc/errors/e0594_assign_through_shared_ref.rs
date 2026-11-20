// expect: E0594
// 编译错误博物馆 · E0594 · 通过 & 引用给字段赋值
//
// 【心智模型】
// 与 E0596 同一条规则，只是这里是"赋值"而不是"调用方法"。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0594_assign_through_shared_ref.rs
//   diff -u errors/e0594_assign_through_shared_ref.rs errors/fixed/e0594_assign_through_shared_ref.rs      # 对照修复版
//   bash tools/check_errors.sh e0594_assign_through_shared_ref                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0594） =====
pub struct Point {
    pub x: i32,
}

pub fn reset(p: &Point) {
    p.x = 0;
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0594_assign_through_shared_ref.rs 内容相同）。
pub mod fixed {
    pub struct Point {
        pub x: i32,
    }

    pub fn reset(p: &mut Point) {
        p.x = 0;
    }
}
