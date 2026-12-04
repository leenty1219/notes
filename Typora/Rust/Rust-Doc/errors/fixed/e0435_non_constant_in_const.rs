// 修复版：对应 errors/e0435_non_constant_in_const.rs（E0435）。
// 检查：bash tools/check_errors.sh e0435_non_constant_in_const

pub fn make(n: usize) -> usize {
    let a = vec![0; n];
    a.len()
}
