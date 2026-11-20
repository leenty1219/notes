// 修复版：对应 errors/e0404_not_a_trait.rs（E0404）。
// 检查：bash tools/check_errors.sh e0404_not_a_trait

pub trait Foo {}
pub struct Bar;

impl Foo for Bar {}
