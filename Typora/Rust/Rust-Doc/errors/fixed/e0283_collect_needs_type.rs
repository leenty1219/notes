// 修复版：对应 errors/e0283_collect_needs_type.rs（E0283）。
// 检查：bash tools/check_errors.sh e0283_collect_needs_type

pub fn demo() {
    let v: Vec<i32> = (0..3).collect();
    drop(v);
}
