// expect: E0117
// 编译错误博物馆 · E0117 · 孤儿规则：不能给外部类型实现外部 trait
//
// 【心智模型】
// 如果两个不同的库都为 `Vec<i32>` 实现了 `Display`，链接到一起就冲突了。孤儿规则保证"一个 (trait, 类型) 组合只能有一个出处"。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0117_orphan_rule.rs
//   diff -u errors/e0117_orphan_rule.rs errors/fixed/e0117_orphan_rule.rs      # 对照修复版
//   bash tools/check_errors.sh e0117_orphan_rule                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0117） =====
use std::fmt;

impl fmt::Display for Vec<i32> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "vec")
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0117_orphan_rule.rs 内容相同）。
pub mod fixed {
    use std::fmt;

    pub struct Wrapper(pub Vec<i32>);

    impl fmt::Display for Wrapper {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "[{} items]", self.0.len())
        }
    }
}
