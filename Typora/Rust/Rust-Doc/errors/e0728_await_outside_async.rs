// expect: E0728
// 编译错误博物馆 · E0728 · 在非 async 函数里使用 .await
//
// 【心智模型】
// `.await` 意味着"在这里暂停，把控制权还给执行器"。普通函数没有可暂停的状态机，所以不能 await。
//
// 【怎么玩】
//   rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0728_await_outside_async.rs
//   diff -u errors/e0728_await_outside_async.rs errors/fixed/e0728_await_outside_async.rs      # 对照修复版
//   bash tools/check_errors.sh e0728_await_outside_async                    # 自检：坏版本按预期失败，修复版干净通过
//
// ===== 错误代码：下面这段代码会让编译失败（错误码 E0728） =====
pub async fn fetch() -> i32 {
    1
}

pub fn run() -> i32 {
    fetch().await
}

// ===== 修复 =====
// 下面的 mod fixed 是修好的版本（与 errors/fixed/e0728_await_outside_async.rs 内容相同）。
pub mod fixed {
    pub async fn fetch() -> i32 {
        1
    }

    pub async fn run() -> i32 {
        fetch().await
    }
}
