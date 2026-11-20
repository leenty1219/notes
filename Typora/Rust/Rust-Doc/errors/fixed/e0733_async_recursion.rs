// 修复版：对应 errors/e0733_async_recursion.rs（E0733）。
// 检查：bash tools/check_errors.sh e0733_async_recursion

pub async fn fact(n: u64) -> u64 {
    if n == 0 {
        1
    } else {
        n * Box::pin(fact(n - 1)).await
    }
}
