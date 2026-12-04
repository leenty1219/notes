// expect: E0733
// 编译错误博物馆 · E0733 · async 函数递归需要装箱
//
// 【心智模型】
// async fn 会被编译成一个状态机结构体，递归调用意味着结构体里包含它自己，大小无限。装进堆上的 Box 就是固定大小的指针了。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0733_async_recursion.rs
//   diff -u errors/e0733_async_recursion.rs errors/fixed/e0733_async_recursion.rs      # 对照修复版
//   bash tools/check_errors.sh e0733_async_recursion                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0733） =====
pub async fn fact(n: u64) -> u64 {
    if n == 0 {
        1
    } else {
        n * fact(n - 1).await
    }
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0733_async_recursion.rs 内容相同）。
pub mod fixed {
    pub async fn fact(n: u64) -> u64 {
        if n == 0 {
            1
        } else {
            n * Box::pin(fact(n - 1)).await
        }
    }
}
