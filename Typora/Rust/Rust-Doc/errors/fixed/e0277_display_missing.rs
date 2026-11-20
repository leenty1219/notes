// 修复版：对应 errors/e0277_display_missing.rs（E0277）。
// 检查：bash tools/check_errors.sh e0277_display_missing

use std::fmt;

pub struct P;

impl fmt::Display for P {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "P")
    }
}

pub fn demo() {
    println!("{}", P);
}
