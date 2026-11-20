// expect: E0596
// 编译错误博物馆 · E0596 · 在 &self 方法里修改字段
//
// 【心智模型】
// `&self` 是共享引用，可能同时有很多个。让每个持有者都能改，就回到了数据竞争。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0596_self_not_mut.rs
//   diff -u errors/e0596_self_not_mut.rs errors/fixed/e0596_self_not_mut.rs      # 对照修复版
//   bash tools/check_errors.sh e0596_self_not_mut                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0596） =====
pub struct Stack {
    pub items: Vec<i32>,
}

impl Stack {
    pub fn push(&self, x: i32) {
        self.items.push(x);
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0596_self_not_mut.rs 内容相同）。
pub mod fixed {
    pub struct Stack {
        pub items: Vec<i32>,
    }

    impl Stack {
        pub fn push(&mut self, x: i32) {
            self.items.push(x);
        }
    }
}
