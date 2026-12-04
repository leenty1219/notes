// 修复版：对应 errors/e0117_orphan_rule.rs（E0117）。
// 检查：bash tools/check_errors.sh e0117_orphan_rule

use std::fmt;

pub struct Wrapper(pub Vec<i32>);

impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{} items]", self.0.len())
    }
}
