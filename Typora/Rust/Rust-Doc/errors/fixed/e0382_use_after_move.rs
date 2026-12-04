// 修复版：对应 errors/e0382_use_after_move.rs（E0382）。
// 检查：bash tools/check_errors.sh e0382_use_after_move

pub fn demo() {
    let s = String::from("hello");
    let t = s.clone();
    println!("{s} {t}");
}
