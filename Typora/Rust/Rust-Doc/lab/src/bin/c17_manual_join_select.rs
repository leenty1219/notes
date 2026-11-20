//! # c17_manual_join_select：手写 `join` / `select` / `timeout`，看懂“并发组合子”到底在做什么
//!
//! 运行：`cargo run -p lab --bin c17_manual_join_select`
//!
//! 一句话：`join`、`select`、`timeout` 都只是“把几个子 future 装进一个更大的 future，
//! 在自己的 `poll` 里依次去 poll 子 future”。没有魔法，也没有额外线程。
//!
//! 观察（输出里的 `[1]`…`[5]`）：
//! - [1] `join2(A, B)`：两个 `Delay`（100ms / 150ms）在同一次 poll 里都被启动，总耗时 ≈ 最长者，不是之和。
//! - [2] `select2(A, B)`：谁先完成就返回 `Either::Left/Right`，另一个 future 在 select2 内部被 **drop**。
//!   慢任务的“等待之后”的代码从未执行，只有它的 `Drop` 输出——这就是 async 里“取消 = drop”。
//! - [3] 两个 future 同时就绪时，手写 `select2` 总是左边赢（“偏向性”，biased）。
//!   `tokio::select!` 默认随机选一个以保证公平，需要偏向时写 `biased;`。
//! - [4] `timeout(fut, dur)`：就是 `select2(fut, Delay::new(dur))` 再把结果翻译成 `Result<_, Elapsed>`。
//!   没超时 => `Ok`；超时 => `Err(Elapsed)`，同时被包住的 future 被丢弃（取消）。
//! - [5] 组合子可以嵌套：`join2(a, join2(b, c))` 得到 `(a, (b, c))`，
//!   `join_all` 只是把它推广到 `Vec`（见 `c17_pin_unpin`）。
//!
//! 为什么要求 `A: Future + Unpin`？见下方 `Join2::poll` 里的注释：
//! 为了不写 `unsafe`，我们要求子 future 是 `Unpin`，这样 `Pin::new(&mut child)` 就合法。
//! 调用者拿到“不是 Unpin 的 async 块”时，用 `Box::pin(...)` 包一下即可（`Pin<Box<F>>` 永远是 `Unpin`）。
//! 真正的库（futures、tokio）用 `pin-project` 或 `unsafe` 的“结构化 Pin 投影”来摆脱这个限制。
//!
//! ## 试着改改
//! 1. 在 [1] 里把 `Box::pin(job("A", 100))` 改成直接传 `job("A", 100)`（不装箱）：
//!    编译错误 E0277（`{async fn body of job()}` cannot be unpinned）。
//! 2. 把 [2] 里两个任务的时长对调（A 用 300，B 用 50）：赢家换成 Right，被取消的变成 A。
//! 3. 把 [4] 第一个 `timeout` 的上限从 300ms 改成 20ms：原本的 `Ok` 变成 `Err(Elapsed)`，并出现取消的 Drop 输出。
//! 4. 把 `Select2::poll` 里先 poll `a` 再 poll `b` 的顺序交换：[3] 的赢家从 Left 变成 Right（偏向性来自 poll 顺序）。
//! 5. 把 `MaybeDone::take` 调用两次（比如在 `Join2::poll` 里）：会 panic（Ready 之后不能再取值）。
//! 6. 把 `Join2` 的 `type Output = (A::Output, B::Output);` 改成 `type Output = A::Output;`：编译错误 E0308（类型不匹配）。

use std::mem::replace;
use std::pin::{Pin, pin};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

// ===========================================================================
// 工具 1：block_on（park/unpark 版，和 c17_mini_executor 里的同款，这里不打印）
// ===========================================================================

struct ThreadWaker {
    thread: Thread,
    woken: AtomicBool,
}

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.woken.store(true, SeqCst);
        self.thread.unpark();
    }
}

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let tw = Arc::new(ThreadWaker {
        thread: thread::current(),
        woken: AtomicBool::new(false),
    });
    let waker = Waker::from(tw.clone());
    let mut cx = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
        while !tw.woken.swap(false, SeqCst) {
            thread::park();
        }
    }
}

// ===========================================================================
// 工具 2：最简单的定时器 —— 每个 Delay 第一次被 poll 时起一个线程去睡觉
// ===========================================================================
// 真实运行时不会“一个 sleep 一个线程”（见 c17_mini_executor 的单线程定时器），
// 这里只为了让代码短。重点是：poll 本身从不阻塞，睡觉发生在别的线程。

struct DelayState {
    done: bool,
    waker: Option<Waker>,
}

struct Delay {
    dur: Duration,
    shared: Option<Arc<Mutex<DelayState>>>,
}

impl Delay {
    fn new(dur: Duration) -> Self {
        Delay { dur, shared: None }
    }
}

fn delay_ms(ms: u64) -> Delay {
    Delay::new(Duration::from_millis(ms))
}

impl Future for Delay {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let dur = self.dur;
        // 第一次 poll：创建共享状态并启动睡觉线程；之后的 poll：复用。
        let shared = self
            .shared
            .get_or_insert_with(|| {
                let shared = Arc::new(Mutex::new(DelayState {
                    done: false,
                    waker: None,
                }));
                let for_thread = shared.clone();
                thread::spawn(move || {
                    thread::sleep(dur);
                    let waker = {
                        let mut st = for_thread.lock().unwrap();
                        st.done = true;
                        st.waker.take()
                    };
                    if let Some(w) = waker {
                        w.wake();
                    }
                });
                shared
            })
            .clone();

        let mut st = shared.lock().unwrap();
        if st.done {
            Poll::Ready(())
        } else {
            // 每次 poll 都要更新为“最新的 waker”：任务可能被移到别的执行器线程，旧 waker 会失效。
            st.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

// ===========================================================================
// 观察“取消”的小道具
// ===========================================================================

/// 活在 async 函数体里的守卫：函数正常结束或 future 被丢弃时，都会触发 Drop。
struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("      Drop: {} 的守卫被析构", self.0);
    }
}

/// 一个“开始 -> 等待 -> 完成”的任务，用打印标出每个阶段。
async fn job(name: &'static str, ms: u64) -> &'static str {
    let _guard = Guard(name); // 局部变量：future 被丢弃时它也会被丢弃
    println!("      {name}：开始（等待 {ms}ms）");
    delay_ms(ms).await;
    println!("      {name}：等待结束，继续往下执行"); // 被取消的任务永远不会打印这一行
    name
}

// ===========================================================================
// join2：等两个 future 都完成，返回元组
// ===========================================================================

/// 每个子 future 的三种状态：还在跑 / 已有结果等着被取走 / 结果已取走。
enum MaybeDone<F: Future> {
    Running(F),
    Done(F::Output),
    Taken,
}

impl<F: Future + Unpin> MaybeDone<F> {
    /// poll 一次子 future（如果还在跑）；返回它现在是否已完成。
    fn poll_step(&mut self, cx: &mut Context<'_>) -> bool {
        if let MaybeDone::Running(f) = self
            && let Poll::Ready(v) = Pin::new(f).poll(cx)
        {
            // 子 future 完成：把它整个替换成结果，future 本身在这里被 drop。
            *self = MaybeDone::Done(v);
        }
        matches!(self, MaybeDone::Done(_))
    }

    fn take(&mut self) -> F::Output {
        match replace(self, MaybeDone::Taken) {
            MaybeDone::Done(v) => v,
            _ => panic!("结果还没准备好，或已经被取走"),
        }
    }
}

struct Join2<A: Future, B: Future> {
    a: MaybeDone<A>,
    b: MaybeDone<B>,
}

// 自动派生的 Unpin 会连 `A::Output` 也要求 Unpin，但我们从不对“结果值”做 Pin，只会把它搬出来，
// 所以只要求两个子 future 本身 Unpin 就够了。Unpin 是安全 trait，手动实现不需要 unsafe。
impl<A: Future + Unpin, B: Future + Unpin> Unpin for Join2<A, B> {}

fn join2<A: Future + Unpin, B: Future + Unpin>(a: A, b: B) -> Join2<A, B> {
    Join2 {
        a: MaybeDone::Running(a),
        b: MaybeDone::Running(b),
    }
}

impl<A: Future + Unpin, B: Future + Unpin> Future for Join2<A, B> {
    type Output = (A::Output, B::Output);

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // 这里的关键：`Join2<A, B>` 里装的是 `A`、`B` 本身。当 A、B 都是 Unpin 时，
        // `Join2` 自动 Unpin，`get_mut()` 安全；子 future 也能用 `Pin::new` 重新“钉”起来。
        // 如果 A 是 !Unpin（比如裸的 async 块），这个“从 Pin<&mut Self> 拿到 &mut A 再重新 Pin”的操作
        // 就必须用 unsafe 保证“A 不会被移动”，这正是 pin-project 帮你生成的“结构化投影”。
        let this = self.get_mut();

        // 两个子 future 都要 poll：先 poll a 再 poll b，即使 a 已经 Pending 也不能短路，
        // 否则 b 永远得不到启动（这就是“并发”：同一次 poll 里把两边都推进一步）。
        let a_done = this.a.poll_step(cx);
        let b_done = this.b.poll_step(cx);

        if a_done && b_done {
            Poll::Ready((this.a.take(), this.b.take()))
        } else {
            Poll::Pending
        }
    }
}

// ===========================================================================
// select2：谁先完成就返回谁，另一个被丢弃（取消）
// ===========================================================================

#[derive(Debug)]
enum Either<L, R> {
    Left(L),
    Right(R),
}

/// 用 `Option` 装子 future：完成后 `= None` 就等于“当场 drop 它”。
struct Select2<A, B> {
    a: Option<A>,
    b: Option<B>,
}

fn select2<A: Future + Unpin, B: Future + Unpin>(a: A, b: B) -> Select2<A, B> {
    Select2 {
        a: Some(a),
        b: Some(b),
    }
}

impl<A: Future + Unpin, B: Future + Unpin> Future for Select2<A, B> {
    type Output = Either<A::Output, B::Output>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();

        // 偏向性：永远先 poll a。两者同时就绪时 a 赢。（交换这两段就变成 b 偏向。）
        let a = this.a.as_mut().expect("Select2 在完成后又被 poll");
        if let Poll::Ready(v) = Pin::new(a).poll(cx) {
            println!("      select2：Left 先完成，丢弃 Right（= 取消它）");
            this.b = None; // <- 输家在这里被 drop；它内部的局部变量（Guard）随之析构
            this.a = None;
            return Poll::Ready(Either::Left(v));
        }

        let b = this.b.as_mut().expect("Select2 在完成后又被 poll");
        if let Poll::Ready(v) = Pin::new(b).poll(cx) {
            println!("      select2：Right 先完成，丢弃 Left（= 取消它）");
            this.a = None;
            this.b = None;
            return Poll::Ready(Either::Right(v));
        }

        Poll::Pending
    }
}

// ===========================================================================
// timeout：select2(原 future, 定时器)
// ===========================================================================

#[derive(Debug, PartialEq)]
struct Elapsed;

/// 超时包装。用 `async fn` 直接复用 `select2`，不用再手写一个 Future。
async fn timeout<F: Future + Unpin>(fut: F, dur: Duration) -> Result<F::Output, Elapsed> {
    match select2(fut, Delay::new(dur)).await {
        Either::Left(v) => Ok(v),
        Either::Right(()) => Err(Elapsed), // 定时器先到：`fut` 已在 select2 里被丢弃
    }
}

fn main() {
    println!("===== c17_manual_join_select =====\n");

    // -----------------------------------------------------------------------
    println!("[1] join2：两个任务同时推进，总耗时 ≈ 最长者");
    let started = Instant::now();
    let (ra, rb) = block_on(join2(Box::pin(job("A", 100)), Box::pin(job("B", 150))));
    let elapsed = started.elapsed();
    println!("    结果 = ({ra}, {rb})");
    println!(
        "    耗时 >= 150ms: {}；< 250ms（100+150 的串行总和）: {}\n",
        elapsed >= Duration::from_millis(150),
        elapsed < Duration::from_millis(250)
    );

    // -----------------------------------------------------------------------
    println!("[2] select2：慢的那个被取消（drop）");
    let r = block_on(select2(
        Box::pin(job("快任务", 50)),
        Box::pin(job("慢任务", 300)),
    ));
    println!("    结果 = {r:?}");
    println!("    （慢任务只有“开始”和 Drop，没有“等待结束”——它被取消了）\n");

    // -----------------------------------------------------------------------
    println!("[3] 两边同时就绪：偏向左边");
    // std::future::ready(v) 是“已经就绪”的 future，且是 Unpin，不用 Box::pin。
    let r = block_on(select2(std::future::ready("左"), std::future::ready("右")));
    println!("    select2(ready(\"左\"), ready(\"右\")) = {r:?}\n");

    // -----------------------------------------------------------------------
    println!("[4a] timeout：来得及 -> Ok");
    let r = block_on(timeout(Box::pin(job("T1", 50)), Duration::from_millis(300)));
    println!("    结果 = {r:?}\n");

    println!("[4b] timeout：来不及 -> Err(Elapsed)，被包住的任务被取消");
    let r = block_on(timeout(
        Box::pin(job("T2", 400)),
        Duration::from_millis(100),
    ));
    println!("    结果 = {r:?}");
    assert_eq!(r, Err(Elapsed));
    println!(
        "    （T2 没有“等待结束”输出；它的 Delay 线程还会睡满 400ms，但没人再听它的唤醒了）\n"
    );

    // -----------------------------------------------------------------------
    println!("[5] 嵌套：join2(a, join2(b, c)) = (a, (b, c))");
    let r = block_on(join2(
        Box::pin(job("X", 30)),
        Box::pin(join2(Box::pin(job("Y", 60)), Box::pin(job("Z", 90)))),
    ));
    println!("    结果 = {r:?}");

    println!("\n===== 完 =====");
}
