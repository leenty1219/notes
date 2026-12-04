// expect: E0502
// 编译错误博物馆 · E0502 · 遍历 self 的字段时调用 &mut self 方法
//
// 【心智模型】
// 借用检查器能看见"字段级别"的不相交（`self.items` 与 `self.total`），但看不进方法体。`self.add(..)` 的签名是 `&mut self`，就等于借走了整个 self。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0502_self_method_while_iterating.rs
//   diff -u errors/e0502_self_method_while_iterating.rs errors/fixed/e0502_self_method_while_iterating.rs      # 对照修复版
//   bash tools/check_errors.sh e0502_self_method_while_iterating                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0502） =====
pub struct Bag {
    pub items: Vec<i32>,
    pub total: i32,
}

impl Bag {
    fn add(&mut self, x: i32) {
        self.total += x;
    }

    pub fn sum(&mut self) {
        for x in self.items.iter() {
            self.add(*x);
        }
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0502_self_method_while_iterating.rs 内容相同）。
pub mod fixed {
    pub struct Bag {
        pub items: Vec<i32>,
        pub total: i32,
    }

    impl Bag {
        pub fn sum(&mut self) {
            for x in self.items.iter() {
                self.total += *x;
            }
        }
    }
}
