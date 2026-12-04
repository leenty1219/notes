// 修复版：对应 errors/e0369_generic_add.rs（E0369）。
// 检查：bash tools/check_errors.sh e0369_generic_add

use std::ops::Add;

pub fn add<T: Add<Output = T>>(a: T, b: T) -> T {
    a + b
}
