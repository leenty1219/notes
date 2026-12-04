// 修复版：对应 errors/e0252_double_import.rs（E0252）。
// 检查：bash tools/check_errors.sh e0252_double_import

use std::fmt::Result;
use std::io::Result as IoResult;

pub fn a() -> Result {
    Ok(())
}

pub fn b() -> IoResult<()> {
    Ok(())
}
