// 修复版：对应 errors/e0277_str_index.rs（E0277）。
// 检查：bash tools/check_errors.sh e0277_str_index

pub fn first_char(s: &str) -> Option<char> {
    s.chars().next()
}
