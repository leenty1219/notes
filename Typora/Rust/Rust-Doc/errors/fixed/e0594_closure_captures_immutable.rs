// 修复版：对应 errors/e0594_closure_captures_immutable.rs（E0594）。
// 检查：bash tools/check_errors.sh e0594_closure_captures_immutable

pub fn demo() -> i32 {
    let mut count = 0;
    let mut inc = || count += 1;
    inc();
    count
}
