// 修复版：对应 errors/e0038_not_dyn_compatible.rs（E0038）。
// 检查：bash tools/check_errors.sh e0038_not_dyn_compatible

pub trait Cl {
    fn dup(&self) -> Self
    where
        Self: Sized;
}

pub fn f(_x: &dyn Cl) {}
