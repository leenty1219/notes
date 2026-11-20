// 修复版：对应 errors/lint_clippy_map_clone.rs（clippy map_clone）。
// 检查：bash tools/check_errors.sh lint_clippy_map_clone

pub fn numbered(v: &[String]) -> Vec<String> {
    v.iter()
        .cloned()
        .enumerate()
        .map(|(i, s)| format!("{i}:{s}"))
        .collect()
}
