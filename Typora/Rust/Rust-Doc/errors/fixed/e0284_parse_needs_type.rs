// 修复版：对应 errors/e0284_parse_needs_type.rs（E0284）。
// 检查：bash tools/check_errors.sh e0284_parse_needs_type

pub fn demo() {
    let n: i32 = "5".parse().unwrap();
    println!("{n}");
}
