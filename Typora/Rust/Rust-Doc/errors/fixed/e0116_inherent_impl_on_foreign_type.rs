// 修复版：对应 errors/e0116_inherent_impl_on_foreign_type.rs（E0116）。
// 检查：bash tools/check_errors.sh e0116_inherent_impl_on_foreign_type

pub trait VecExt {
    fn total(&self) -> i32;
}

impl VecExt for Vec<i32> {
    fn total(&self) -> i32 {
        self.iter().sum()
    }
}
