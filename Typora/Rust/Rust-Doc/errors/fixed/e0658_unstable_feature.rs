// 修复版：对应 errors/e0658_unstable_feature.rs（E0658）。
// 检查：bash tools/check_errors.sh e0658_unstable_feature

pub type Never = std::convert::Infallible;
