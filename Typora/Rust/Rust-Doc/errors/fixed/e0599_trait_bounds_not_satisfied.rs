// 修复版：对应 errors/e0599_trait_bounds_not_satisfied.rs（E0599）。
// 检查：bash tools/check_errors.sh e0599_trait_bounds_not_satisfied

#[derive(Clone)]
pub struct Item;

pub fn demo() {
    let v = vec![Item];
    let _w = v.clone();
}
