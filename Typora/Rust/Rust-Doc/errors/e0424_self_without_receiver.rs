// expect: E0424
// 编译错误博物馆 · E0424 · 关联函数里使用了 self
//
// 【心智模型】
// Rust 的方法与关联函数的区别就是第一个参数是否是 self。没有 self 就是"静态函数"。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0424_self_without_receiver.rs
//   diff -u errors/e0424_self_without_receiver.rs errors/fixed/e0424_self_without_receiver.rs      # 对照修复版
//   bash tools/check_errors.sh e0424_self_without_receiver                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0424） =====
pub struct C {
    pub n: i32,
}

impl C {
    pub fn get() -> i32 {
        self.n
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0424_self_without_receiver.rs 内容相同）。
pub mod fixed {
    pub struct C {
        pub n: i32,
    }

    impl C {
        pub fn get(&self) -> i32 {
            self.n
        }
    }
}
