// 修复版：对应 errors/e0594_assign_through_shared_ref.rs（E0594）。
// 检查：bash tools/check_errors.sh e0594_assign_through_shared_ref

pub struct Point {
    pub x: i32,
}

pub fn reset(p: &mut Point) {
    p.x = 0;
}
