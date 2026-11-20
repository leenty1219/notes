// 修复版：对应 errors/e0277_collect_wrong_item.rs（E0277）。
// 检查：bash tools/check_errors.sh e0277_collect_wrong_item

pub fn demo() -> Vec<String> {
    let v: Vec<String> = (0..3).map(|x| x.to_string()).collect();
    v
}
