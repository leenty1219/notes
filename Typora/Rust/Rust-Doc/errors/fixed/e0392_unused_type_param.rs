// 修复版：对应 errors/e0392_unused_type_param.rs（E0392）。
// 检查：bash tools/check_errors.sh e0392_unused_type_param

use std::marker::PhantomData;

pub struct Wrapper<T> {
    pub n: i32,
    pub _marker: PhantomData<T>,
}
