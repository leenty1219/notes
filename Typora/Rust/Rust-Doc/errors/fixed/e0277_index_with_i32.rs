// 修复版：对应 errors/e0277_index_with_i32.rs（E0277）。
// 检查：bash tools/check_errors.sh e0277_index_with_i32

pub fn at(v: &[i32], i: usize) -> i32 {
    v[i]
}
