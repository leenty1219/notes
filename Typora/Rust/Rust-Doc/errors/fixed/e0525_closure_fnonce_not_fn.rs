// 修复版：对应 errors/e0525_closure_fnonce_not_fn.rs（E0525）。
// 检查：bash tools/check_errors.sh e0525_closure_fnonce_not_fn

pub fn call_once<F: FnOnce()>(f: F) {
    f();
}

pub fn demo() {
    let s = String::from("a");
    call_once(move || drop(s));
}
