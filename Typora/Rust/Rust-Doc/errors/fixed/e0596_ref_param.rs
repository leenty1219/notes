// 修复版：对应 errors/e0596_ref_param.rs（E0596）。
// 检查：bash tools/check_errors.sh e0596_ref_param

pub fn add(v: &mut Vec<i32>) {
    v.push(1);
}
