// 修复版：对应 errors/e0119_conflicting_impls.rs（E0119）。
// 检查：bash tools/check_errors.sh e0119_conflicting_impls

pub trait Hello {}

impl Hello for i32 {}

impl Hello for String {}
