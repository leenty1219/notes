// 修复版：对应 errors/e0599_generic_method.rs（E0599）。
// 检查：bash tools/check_errors.sh e0599_generic_method

pub fn show<T: std::fmt::Display>(x: T) -> String {
    x.to_string()
}
