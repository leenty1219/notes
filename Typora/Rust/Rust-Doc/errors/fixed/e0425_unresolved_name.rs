// 修复版：对应 errors/e0425_unresolved_name.rs（E0425）。
// 检查：bash tools/check_errors.sh e0425_unresolved_name

pub fn f() -> i32 {
    let count = 1;
    count + 1
}
