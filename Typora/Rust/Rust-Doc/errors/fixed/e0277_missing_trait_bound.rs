// 修复版：对应 errors/e0277_missing_trait_bound.rs（E0277）。
// 检查：bash tools/check_errors.sh e0277_missing_trait_bound

pub fn show<T: std::fmt::Display>(x: T) {
    println!("{x}");
}
