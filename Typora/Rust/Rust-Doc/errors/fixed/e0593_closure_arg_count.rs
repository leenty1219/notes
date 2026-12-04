// 修复版：对应 errors/e0593_closure_arg_count.rs（E0593）。
// 检查：bash tools/check_errors.sh e0593_closure_arg_count

pub fn demo(v: &[i32]) -> Vec<i32> {
    v.windows(2).map(|w| w[0] + w[1]).collect()
}
