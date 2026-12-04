// 修复版：对应 errors/e0225_multiple_non_auto_traits.rs（E0225）。
// 检查：bash tools/check_errors.sh e0225_multiple_non_auto_traits

use std::fmt::{Debug, Display};

pub trait Both: Display + Debug {}

impl<T: Display + Debug> Both for T {}

pub fn show(_x: Box<dyn Both>) {}
