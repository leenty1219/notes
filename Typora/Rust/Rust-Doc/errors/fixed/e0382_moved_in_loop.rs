// 修复版：对应 errors/e0382_moved_in_loop.rs（E0382）。
// 检查：bash tools/check_errors.sh e0382_moved_in_loop

fn consume(s: &str) -> usize {
    s.len()
}

pub fn demo() -> usize {
    let name = String::from("rust");
    let mut total = 0;
    for _ in 0..3 {
        total += consume(&name);
    }
    total
}
