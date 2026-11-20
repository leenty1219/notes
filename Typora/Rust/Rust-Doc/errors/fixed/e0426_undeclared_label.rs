// 修复版：对应 errors/e0426_undeclared_label.rs（E0426）。
// 检查：bash tools/check_errors.sh e0426_undeclared_label

pub fn f() {
    'outer: loop {
        loop {
            break 'outer;
        }
    }
}
