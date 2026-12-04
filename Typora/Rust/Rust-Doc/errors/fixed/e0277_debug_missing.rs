// 修复版：对应 errors/e0277_debug_missing.rs（E0277）。
// 检查：bash tools/check_errors.sh e0277_debug_missing

#[derive(Debug)]
pub struct P {
    pub x: i32,
}

pub fn demo() {
    let p = P { x: 1 };
    println!("{:?}", p);
}
