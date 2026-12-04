// expect: E0507
// 编译错误博物馆 · E0507 · 不能从引用里把值搬出来
//
// 【心智模型】
// `&self` 只是借来的。如果允许把 self.name 搬走，调用者手里的 User 就缺了一块，却还会在原处被继续使用/释放。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0507_move_out_of_borrow.rs
//   diff -u errors/e0507_move_out_of_borrow.rs errors/fixed/e0507_move_out_of_borrow.rs      # 对照修复版
//   bash tools/check_errors.sh e0507_move_out_of_borrow                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0507） =====
pub struct User {
    pub name: String,
}

impl User {
    pub fn name(&self) -> String {
        self.name
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0507_move_out_of_borrow.rs 内容相同）。
pub mod fixed {
    pub struct User {
        pub name: String,
    }

    impl User {
        pub fn name(&self) -> &str {
            &self.name
        }

        pub fn name_owned(&self) -> String {
            self.name.clone()
        }
    }
}
