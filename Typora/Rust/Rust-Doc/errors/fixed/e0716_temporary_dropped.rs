// 修复版：对应 errors/e0716_temporary_dropped.rs（E0716）。
// 检查：bash tools/check_errors.sh e0716_temporary_dropped

pub fn demo() {
    let owned = String::from("hello");
    let s: &str = owned.as_str();
    println!("{s}");
}
