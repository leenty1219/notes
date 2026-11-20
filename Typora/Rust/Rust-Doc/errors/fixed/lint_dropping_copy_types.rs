// 修复版：对应 errors/lint_dropping_copy_types.rs（lint dropping_copy_types）。
// 检查：bash tools/check_errors.sh lint_dropping_copy_types

pub fn f() {
    let n = 5;
    println!("{n}");
}
