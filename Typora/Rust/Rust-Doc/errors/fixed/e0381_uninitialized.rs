// 修复版：对应 errors/e0381_uninitialized.rs（E0381）。
// 检查：bash tools/check_errors.sh e0381_uninitialized

pub fn demo(flag: bool) -> i32 {
    let x = if flag { 1 } else { 0 };
    x
}
