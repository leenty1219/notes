// 修复版：对应 errors/e0277_sort_floats.rs（E0277）。
// 检查：bash tools/check_errors.sh e0277_sort_floats

pub fn demo() -> Vec<f64> {
    let mut v: Vec<f64> = vec![2.0, 1.0];
    v.sort_by(|a, b| a.total_cmp(b));
    v
}
