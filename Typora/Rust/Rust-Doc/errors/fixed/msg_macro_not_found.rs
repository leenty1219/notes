// 修复版：对应 errors/msg_macro_not_found.rs（无错误码）。
// 检查：bash tools/check_errors.sh msg_macro_not_found

macro_rules! my_macro {
    () => {
        1
    };
}

pub fn demo() -> i32 {
    my_macro!()
}
