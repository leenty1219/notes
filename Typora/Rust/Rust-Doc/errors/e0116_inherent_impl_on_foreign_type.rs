// expect: E0116
// 编译错误博物馆 · E0116 · 不能给外部类型写固有 impl
//
// 【心智模型】
// 固有方法只有类型的"主人"能加。其他 crate 如果也能加，就会出现方法名冲突。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0116_inherent_impl_on_foreign_type.rs
//   diff -u errors/e0116_inherent_impl_on_foreign_type.rs errors/fixed/e0116_inherent_impl_on_foreign_type.rs      # 对照修复版
//   bash tools/check_errors.sh e0116_inherent_impl_on_foreign_type                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0116） =====
impl Vec<i32> {
    pub fn total(&self) -> i32 {
        self.iter().sum()
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0116_inherent_impl_on_foreign_type.rs 内容相同）。
pub mod fixed {
    pub trait VecExt {
        fn total(&self) -> i32;
    }

    impl VecExt for Vec<i32> {
        fn total(&self) -> i32 {
            self.iter().sum()
        }
    }
}
