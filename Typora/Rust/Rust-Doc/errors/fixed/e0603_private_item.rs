// 修复版：对应 errors/e0603_private_item.rs（E0603）。
// 检查：bash tools/check_errors.sh e0603_private_item

pub mod m {
    pub fn secret() {}
}

pub fn call() {
    m::secret();
}
