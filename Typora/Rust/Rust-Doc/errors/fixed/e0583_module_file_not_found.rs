// 修复版：对应 errors/e0583_module_file_not_found.rs（E0583）。
// 检查：bash tools/check_errors.sh e0583_module_file_not_found

pub mod missing_module_file {
    pub fn hello() {}
}
