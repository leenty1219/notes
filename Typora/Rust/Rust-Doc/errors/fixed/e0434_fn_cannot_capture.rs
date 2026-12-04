// 修复版：对应 errors/e0434_fn_cannot_capture.rs（E0434）。
// 检查：bash tools/check_errors.sh e0434_fn_cannot_capture

pub fn outer() -> i32 {
    let x = 1;
    let inner = || x;
    inner()
}
