// 修复版：对应 errors/e0428_duplicate_definition.rs（E0428）。
// 检查：bash tools/check_errors.sh e0428_duplicate_definition

pub struct A;

pub mod other {
    pub struct A;
}
