// expect: warn:unused_must_use
// 编译错误博物馆 · lint unused_must_use · 调用了 async 函数却没有 .await
//
// 【心智模型】
// 调用 `async fn` 只是创建了一个状态机对象，什么都还没发生。必须 `.await`（或交给执行器）才会运行。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/lint_unused_must_use_future.rs
//   diff -u errors/lint_unused_must_use_future.rs errors/fixed/lint_unused_must_use_future.rs      # 对照修复版
//   bash tools/check_errors.sh lint_unused_must_use_future                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码能编译通过，但会收到 rustc 警告 unused_must_use =====
pub async fn a() {}

pub async fn b() {
    a();
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/lint_unused_must_use_future.rs 内容相同）。
pub mod fixed {
    pub async fn a() {}

    pub async fn b() {
        a().await;
    }
}
