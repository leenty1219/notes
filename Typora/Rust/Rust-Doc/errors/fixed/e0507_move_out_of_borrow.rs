// 修复版：对应 errors/e0507_move_out_of_borrow.rs（E0507）。
// 检查：bash tools/check_errors.sh e0507_move_out_of_borrow

pub struct User {
    pub name: String,
}

impl User {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn name_owned(&self) -> String {
        self.name.clone()
    }
}
