// 修复版：对应 errors/e0308_string_vs_str.rs（E0308）。
// 检查：bash tools/check_errors.sh e0308_string_vs_str

pub fn greet(name: &str) -> usize {
    name.len()
}

pub fn demo() -> usize {
    greet("bob")
}
