// 修复版：对应 errors/e0277_not_iterator.rs（E0277）。
// 检查：bash tools/check_errors.sh e0277_not_iterator

pub fn demo() {
    for i in 0..5 {
        println!("{i}");
    }
}
