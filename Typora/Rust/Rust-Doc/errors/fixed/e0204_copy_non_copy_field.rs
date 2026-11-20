// 修复版：对应 errors/e0204_copy_non_copy_field.rs（E0204）。
// 检查：bash tools/check_errors.sh e0204_copy_non_copy_field

#[derive(Clone)]
pub struct Person {
    pub name: String,
    pub age: u32,
}
