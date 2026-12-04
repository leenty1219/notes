// 修复版：对应 errors/e0728_await_outside_async.rs（E0728）。
// 检查：bash tools/check_errors.sh e0728_await_outside_async

pub async fn fetch() -> i32 {
    1
}

pub async fn run() -> i32 {
    fetch().await
}
