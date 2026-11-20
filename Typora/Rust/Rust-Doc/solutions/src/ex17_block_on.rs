//! 练习：手写 block_on（Writing a Minimal block_on）
//!
//! 先读：`docs/ch17-async.md` 的 17.0 节（「没有内置运行时」）和 17.1 节（Future 与 async 语法、「用运行时执行 async 函数」）。

use std::pin::pin;
use std::task::{Context, Poll, Waker};

/// 不借助第三方运行时，阻塞当前线程直到 `fut` 完成，然后返回它的输出。
/// 提示：用 `std::pin::pin!` 把 future 固定住，再在循环里反复 `poll`；
/// poll 时传入 `Context::from_waker(Waker::noop())`，这是一个什么也不做的 waker。
pub fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = fut.as_mut().poll(&mut cx) {
            return output;
        }
    }
}

/// 异步加法。这个函数已经写好，用来测试 `block_on`。
pub async fn add_later(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_async_fn_to_completion() {
        assert_eq!(block_on(add_later(2, 3)), 5);
    }

    #[test]
    fn runs_async_block_with_await() {
        assert_eq!(block_on(async { add_later(1, 1).await * 10 }), 20);
    }
}
