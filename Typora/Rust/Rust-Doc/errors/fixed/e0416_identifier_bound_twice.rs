// 修复版：对应 errors/e0416_identifier_bound_twice.rs（E0416）。
// 检查：bash tools/check_errors.sh e0416_identifier_bound_twice

pub fn f(pair: (i32, i32)) -> i32 {
    let (a, b) = pair;
    a + b
}
