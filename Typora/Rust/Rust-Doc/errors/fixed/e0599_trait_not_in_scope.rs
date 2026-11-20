// 修复版：对应 errors/e0599_trait_not_in_scope.rs（E0599）。
// 检查：bash tools/check_errors.sh e0599_trait_not_in_scope

use std::io::Write;

pub fn demo(buf: &mut Vec<u8>) {
    buf.write_all(b"x").unwrap();
}
