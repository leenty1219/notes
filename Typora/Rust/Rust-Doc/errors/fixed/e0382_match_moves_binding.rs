// 修复版：对应 errors/e0382_match_moves_binding.rs（E0382）。
// 检查：bash tools/check_errors.sh e0382_match_moves_binding

pub fn demo() {
    let opt = Some(String::from("hi"));
    match &opt {
        Some(s) => println!("{s}"),
        None => {}
    }
    println!("{opt:?}");
}
