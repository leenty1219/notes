// 修复版：对应 errors/e0382_for_consumes_vec.rs（E0382）。
// 检查：bash tools/check_errors.sh e0382_for_consumes_vec

pub fn demo() -> usize {
    let v = vec![1, 2, 3];
    for x in &v {
        println!("{x}");
    }
    v.len()
}
