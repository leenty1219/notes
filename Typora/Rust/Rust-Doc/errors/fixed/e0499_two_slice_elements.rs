// 修复版：对应 errors/e0499_two_slice_elements.rs（E0499）。
// 检查：bash tools/check_errors.sh e0499_two_slice_elements

pub fn demo(v: &mut [i32]) {
    let (left, right) = v.split_at_mut(1);
    std::mem::swap(&mut left[0], &mut right[0]);
}
