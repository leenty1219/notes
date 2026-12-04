// 修复版：对应 errors/msg_macro_no_rules_matched.rs（无错误码）。
// 检查：bash tools/check_errors.sh msg_macro_no_rules_matched

macro_rules! add {
    ($a:expr, $b:expr) => {
        $a + $b
    };
}

pub fn demo() -> i32 {
    add!(1, 2)
}
