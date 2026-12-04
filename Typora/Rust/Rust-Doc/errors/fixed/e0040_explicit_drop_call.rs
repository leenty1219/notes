// 修复版：对应 errors/e0040_explicit_drop_call.rs（E0040）。
// 检查：bash tools/check_errors.sh e0040_explicit_drop_call

pub struct Res;

impl Drop for Res {
    fn drop(&mut self) {}
}

pub fn demo() {
    let r = Res;
    drop(r);
}
