// 修复版：对应 errors/e0046_missing_trait_items.rs（E0046）。
// 检查：bash tools/check_errors.sh e0046_missing_trait_items

pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
}

pub struct Sq(pub f64);

impl Shape for Sq {
    fn area(&self) -> f64 {
        self.0 * self.0
    }

    fn name(&self) -> String {
        "square".to_string()
    }
}
