// 修复版：对应 errors/e0596_self_not_mut.rs（E0596）。
// 检查：bash tools/check_errors.sh e0596_self_not_mut

pub struct Stack {
    pub items: Vec<i32>,
}

impl Stack {
    pub fn push(&mut self, x: i32) {
        self.items.push(x);
    }
}
