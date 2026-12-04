//! 练习：手动实现 Future（Implementing Future by Hand）
//!
//! 先读：`docs/ch17-async.md` 的 17.1 节「Future：一个“现在可能还没好，将来会好”的值」。

use std::pin::Pin;
use std::task::{Context, Poll};

/// 倒计时 future。每次 `poll` 时：计数大于 0 就减 1，调用 `cx.waker().wake_by_ref()`，然后返回 `Pending`；
/// 计数已经是 0 时返回 `Ready("done")`。
pub struct Countdown {
    remaining: u32,
}

impl Countdown {
    /// 创建一个需要先返回 `polls` 次 `Pending` 的 future。
    pub fn new(polls: u32) -> Self {
        Countdown { remaining: polls }
    }
}

impl Future for Countdown {
    type Output = &'static str;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if this.remaining == 0 {
            Poll::Ready("done")
        } else {
            this.remaining -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::task::Waker;

    #[test]
    fn pends_then_completes() {
        let mut c = Countdown::new(2);
        let mut cx = Context::from_waker(Waker::noop());
        assert_eq!(Pin::new(&mut c).poll(&mut cx), Poll::Pending);
        assert_eq!(Pin::new(&mut c).poll(&mut cx), Poll::Pending);
        assert_eq!(Pin::new(&mut c).poll(&mut cx), Poll::Ready("done"));
    }

    #[test]
    fn block_on_drives_countdown() {
        use crate::ex17_block_on::block_on;
        assert_eq!(block_on(Countdown::new(3)), "done");
    }
}
