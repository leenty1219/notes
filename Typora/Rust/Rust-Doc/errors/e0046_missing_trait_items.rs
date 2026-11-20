// expect: E0046
// 编译错误博物馆 · E0046 · impl 漏掉了 trait 的必需方法
//
// 【心智模型】
// trait 是一份契约。没有默认实现的方法就是"必填项"，缺一个整个 impl 都不成立。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0046_missing_trait_items.rs
//   diff -u errors/e0046_missing_trait_items.rs errors/fixed/e0046_missing_trait_items.rs      # 对照修复版
//   bash tools/check_errors.sh e0046_missing_trait_items                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0046） =====
pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
}

pub struct Sq(pub f64);

impl Shape for Sq {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0046_missing_trait_items.rs 内容相同）。
pub mod fixed {
    pub trait Shape {
        fn area(&self) -> f64;
        fn name(&self) -> String;
    }

    pub struct Sq(pub f64);

    impl Shape for Sq {
        fn area(&self) -> f64 {
            self.0 * self.0
        }

        fn name(&self) -> String {
            "square".to_string()
        }
    }
}
