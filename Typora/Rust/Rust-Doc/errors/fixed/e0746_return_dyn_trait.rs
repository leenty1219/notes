// 修复版：对应 errors/e0746_return_dyn_trait.rs（E0746）。
// 检查：bash tools/check_errors.sh e0746_return_dyn_trait

pub trait Animal {
    fn name(&self) -> String;
}

pub struct Dog;

impl Animal for Dog {
    fn name(&self) -> String {
        "dog".to_string()
    }
}

pub fn make() -> Box<dyn Animal> {
    Box::new(Dog)
}
