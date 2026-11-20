// 修复版：对应 errors/e0689_ambiguous_numeric.rs（E0689）。
// 检查：bash tools/check_errors.sh e0689_ambiguous_numeric

pub fn square() -> f64 {
    2.0_f64.powi(2)
}
