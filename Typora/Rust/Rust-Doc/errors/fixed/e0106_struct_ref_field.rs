// 修复版：对应 errors/e0106_struct_ref_field.rs（E0106）。
// 检查：bash tools/check_errors.sh e0106_struct_ref_field

pub struct Parser<'a> {
    pub input: &'a str,
}
