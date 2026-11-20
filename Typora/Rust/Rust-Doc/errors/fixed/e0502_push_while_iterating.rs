// 修复版：对应 errors/e0502_push_while_iterating.rs（E0502）。
// 检查：bash tools/check_errors.sh e0502_push_while_iterating

pub fn demo() {
    let mut v = vec![1, 2, 3];
    let mut extra = Vec::new();
    for x in &v {
        if *x == 2 {
            extra.push(4);
        }
    }
    v.extend(extra);
}
