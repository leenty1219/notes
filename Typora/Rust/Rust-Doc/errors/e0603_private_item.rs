// expect: E0603
// 编译错误博物馆 · E0603 · 访问了私有的函数/类型
//
// 【心智模型】
// Rust 的可见性默认"向内封闭"：子模块的内容，父模块不能直接访问；而子模块可以访问祖先的私有项。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0603_private_item.rs
//   diff -u errors/e0603_private_item.rs errors/fixed/e0603_private_item.rs      # 对照修复版
//   bash tools/check_errors.sh e0603_private_item                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0603） =====
pub mod m {
    fn secret() {}
}

pub fn call() {
    m::secret();
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0603_private_item.rs 内容相同）。
pub mod fixed {
    pub mod m {
        pub fn secret() {}
    }

    pub fn call() {
        m::secret();
    }
}
