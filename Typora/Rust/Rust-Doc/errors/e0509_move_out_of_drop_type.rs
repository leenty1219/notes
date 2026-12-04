// expect: E0509
// 编译错误博物馆 · E0509 · 不能从实现了 Drop 的值里搬出字段
//
// 【心智模型】
// Drop::drop 默认假设所有字段都还在。搬走一个字段再运行 drop 会访问到已移动的数据，所以干脆禁止。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0509_move_out_of_drop_type.rs
//   diff -u errors/e0509_move_out_of_drop_type.rs errors/fixed/e0509_move_out_of_drop_type.rs      # 对照修复版
//   bash tools/check_errors.sh e0509_move_out_of_drop_type                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0509） =====
pub struct Guard {
    pub name: String,
}

impl Drop for Guard {
    fn drop(&mut self) {}
}

pub fn into_name(g: Guard) -> String {
    g.name
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0509_move_out_of_drop_type.rs 内容相同）。
pub mod fixed {
    pub struct Guard {
        pub name: String,
    }

    impl Drop for Guard {
        fn drop(&mut self) {}
    }

    pub fn into_name(mut g: Guard) -> String {
        std::mem::take(&mut g.name)
    }
}
