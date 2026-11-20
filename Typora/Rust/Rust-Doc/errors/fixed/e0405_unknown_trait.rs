// 修复版：对应 errors/e0405_unknown_trait.rs（E0405）。
// 检查：bash tools/check_errors.sh e0405_unknown_trait

use std::fmt::Display;

pub fn show<T: Display>(_x: T) {}
