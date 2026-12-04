// 修复版：对应 errors/e0005_refutable_pattern_in_let.rs（E0005）。
// 检查：bash tools/check_errors.sh e0005_refutable_pattern_in_let

pub fn get(opt: Option<i32>) -> i32 {
    let Some(x) = opt else {
        return 0;
    };
    x
}
