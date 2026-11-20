// 修复版：对应 errors/e0596_borrow_immutable_as_mut.rs（E0596）。
// 检查：bash tools/check_errors.sh e0596_borrow_immutable_as_mut

pub fn demo() -> Vec<i32> {
    let mut v = Vec::new();
    v.push(1);
    v
}
