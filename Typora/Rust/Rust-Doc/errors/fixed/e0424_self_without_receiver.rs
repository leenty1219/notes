// 修复版：对应 errors/e0424_self_without_receiver.rs（E0424）。
// 检查：bash tools/check_errors.sh e0424_self_without_receiver

pub struct C {
    pub n: i32,
}

impl C {
    pub fn get(&self) -> i32 {
        self.n
    }
}
