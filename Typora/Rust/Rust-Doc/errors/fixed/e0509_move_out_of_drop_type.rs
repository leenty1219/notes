// 修复版：对应 errors/e0509_move_out_of_drop_type.rs（E0509）。
// 检查：bash tools/check_errors.sh e0509_move_out_of_drop_type

pub struct Guard {
    pub name: String,
}

impl Drop for Guard {
    fn drop(&mut self) {}
}

pub fn into_name(mut g: Guard) -> String {
    std::mem::take(&mut g.name)
}
