//! # e21 · futures 0.3 组合子：block_on、Stream、join!、FuturesUnordered、unfold
//!
//! 运行：`cargo run -p lab-ext --bin e21_futures_combinators`
//!
//! 观察什么：
//! - 创建 future 不会执行它的函数体，只有被 `.await` 或 `block_on` 轮询时才开始执行（惰性）；
//! - `.await` 逐个执行；`futures::join!` 在同一个任务里交替推进多个 future；
//! - `FuturesUnordered` 按“完成先后”返回结果，而不是按放入的先后；
//! - `Stream` 的 `map`/`filter`/`collect` 和 `Iterator` 类似，但 `then` 的闭包返回 future；
//! - `stream::unfold` 用一个状态和一个返回 future 的闭包，逐步产出元素。
//!
//! 这里不使用 tokio，只用 `futures::executor::block_on` 驱动 future，
//! 所以每一步的先后完全由 poll 的顺序决定，输出稳定。
//!
//! 试着改改：
//! 1. 把 `YieldNow(1)` 改成 `YieldNow(0)`，观察 `join!` 的输出还会不会交替（不让出时会退化成顺序执行）；
//! 2. 在 `FuturesUnordered` 里把 `work("慢", 3)` 的步数改成 1，观察完成顺序怎样变化；
//! 3. 把 `filter` 的条件改成 `future::ready(*x > 5)`，观察 `collect` 的结果；
//! 4. 把 `unfold` 的 `if n == 0` 分支去掉，观察 `collect` 永远不会返回（程序挂起）。

use futures::executor::block_on;
use futures::future::{self, Future};
use futures::stream::{self, FuturesUnordered, StreamExt};
use futures::task::{Context, Poll};
use std::pin::Pin;

/// 手写一个“让出一次”的 future：第一次 poll 返回 Pending 并唤醒自己，
/// 之后再 poll 才返回 Ready。它模拟耗时操作，又不依赖时钟。
struct YieldNow(u32);

impl Future for YieldNow {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 == 0 {
            Poll::Ready(())
        } else {
            self.0 -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

/// 每一步先打印，再让出一次执行权，给其它 future 运行的机会。
async fn work(name: &'static str, steps: u32) -> &'static str {
    for i in 1..=steps {
        println!("  {name} 第 {i} 步");
        YieldNow(1).await;
    }
    name
}

fn step(title: &str) {
    println!("\n── {title} ──");
}

fn main() {
    step("1. 惰性：创建 future 不等于执行");
    let fut = async {
        println!("  future 体开始执行");
        42
    };
    println!("  future 已创建，上面没有任何输出");
    let v = block_on(fut);
    println!("  block_on 返回 {v}");

    step("2. 顺序 await 与 join!");
    block_on(async {
        println!("  顺序 await：");
        let a = work("A", 2).await;
        let b = work("B", 2).await;
        println!("  结果 {a}, {b}");
    });
    block_on(async {
        println!("  join!：");
        let (a, b) = futures::join!(work("A", 2), work("B", 2));
        println!("  结果 {a}, {b}");
    });

    step("3. FuturesUnordered：按完成先后取出");
    block_on(async {
        let mut pool = FuturesUnordered::new();
        pool.push(work("慢", 3));
        pool.push(work("中", 2));
        pool.push(work("快", 1));
        let mut order = Vec::new();
        while let Some(name) = pool.next().await {
            order.push(name);
        }
        println!("  完成顺序：{order:?}");
    });

    step("4. Stream：map / filter / then / collect");
    let out: Vec<i32> = block_on(
        stream::iter(1..=10)
            .map(|x| x * x)
            .filter(|x| future::ready(x % 2 == 0))
            .then(|x| async move { x + 1 })
            .collect(),
    );
    println!("  偶数平方再加一：{out:?}");

    step("5. stream::unfold：由状态驱动的流");
    let countdown = stream::unfold(3u32, |n| async move {
        if n == 0 {
            None
        } else {
            println!("  产出 {n}");
            Some((n, n - 1))
        }
    });
    let items: Vec<u32> = block_on(countdown.collect());
    println!("  收集到 {items:?}");
}
