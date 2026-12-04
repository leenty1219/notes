// 修复版：对应 errors/e0207_unconstrained_type_param.rs（E0207）。
// 检查：bash tools/check_errors.sh e0207_unconstrained_type_param

pub struct S;

impl S {
    pub fn make<T: Default>() -> T {
        T::default()
    }
}
