// 修复版：对应 errors/e0515_return_ref_to_local.rs（E0515）。
// 检查：bash tools/check_errors.sh e0515_return_ref_to_local

pub fn first_upper(s: &str) -> String {
    let owned = s.to_uppercase();
    owned[..1].to_string()
}
