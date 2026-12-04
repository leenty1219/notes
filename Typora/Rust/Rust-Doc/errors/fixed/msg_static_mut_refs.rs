// 修复版：对应 errors/msg_static_mut_refs.rs（无错误码）。
// 检查：bash tools/check_errors.sh msg_static_mut_refs

use std::sync::Mutex;

static V: Mutex<Vec<i32>> = Mutex::new(Vec::new());

pub fn add() {
    V.lock().unwrap().push(1);
}
