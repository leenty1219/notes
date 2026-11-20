// 修复版：对应 errors/e0502_self_method_while_iterating.rs（E0502）。
// 检查：bash tools/check_errors.sh e0502_self_method_while_iterating

pub struct Bag {
    pub items: Vec<i32>,
    pub total: i32,
}

impl Bag {
    pub fn sum(&mut self) {
        for x in self.items.iter() {
            self.total += *x;
        }
    }
}
