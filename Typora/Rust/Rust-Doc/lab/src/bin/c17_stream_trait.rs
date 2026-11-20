//! # c17_stream_trait：自己实现 `Stream`（异步版 `Iterator`）和 `StreamExt` 适配器
//!
//! 运行：`cargo run -p lab --bin c17_stream_trait`
//!
//! `Iterator::next` 返回 `Option<Item>`；`Stream::poll_next` 返回 `Poll<Option<Item>>`：
//! 多出来的 `Pending` 就是“现在还没有，等会儿有了我会叫你（wake）”。
//! 本文件镜像 `futures_core::Stream` / `futures::StreamExt` 的核心，只用标准库。
//!
//! 观察（输出里的 `[1]`…`[6]`）：
//! - [1] `while let Some(x) = s.next().await`：消费一个由迭代器转成的 stream。
//! - [2] 适配器链 `filter -> map -> take`，并且 `take` 在够数之后 **不再去 poll** 上游（惰性）。
//!   在一个“无限”的 stream 上也能安全结束。
//! - [3] `Logged` 适配器把每一次 `poll_next` 的结果都打印出来：
//!   `Pending`（定时器线程还没到点）→ 被唤醒 → `Ready(Some(n))` ……最后 `Ready(None)` 表示流结束。
//! - [4] `zip`（两条流凑成对，其中一条结束则整体结束）和 `chain`（先耗尽 a 再 b）。
//! - [5] `Box<dyn Stream + Unpin>`：不同来源的 stream 统一成同一类型。
//! - [6] 手写一个“有状态”的 stream（斐波那契），说明 `async-stream` 宏背后的东西。
//!
//! 标准库里其实有 `std::async_iter::AsyncIterator`（形状几乎一样，方法也叫 `poll_next`），
//! 但至今 **不稳定**。我在 rustc 1.97.1 上实测：
//! ```text
//! use std::async_iter::AsyncIterator;
//! error[E0658]: use of unstable library feature `async_iterator`
//!   = note: see issue #79024 <https://github.com/rust-lang/rust/issues/79024> for more information
//! ```
//! 所以实际项目里用 `futures::Stream`（`futures-core`）或 `tokio-stream`。
//!
//! ## 试着改改
//! 1. 把 [2] 里的 `.take(3)` 改成 `.take(5)`，观察 filter 看到的元素更多；
//!    把 `iter(1..)` 的 `.take(..)` 整个删掉：程序永不结束（无限流），Ctrl-C 退出。
//! 2. 把 `Map` 的 `impl Stream` 里 `S: Stream + Unpin` 的 `+ Unpin` 去掉：编译错误 E0277
//!    （`get_mut` 要求 `Map<S, F>: Unpin`）。
//! 3. 在文件顶部加一行 `use std::async_iter::AsyncIterator;`：编译错误 E0658（unstable library feature）。
//! 4. 把 [4] 里 `zip` 的两个参数换个位置：看谁先结束、谁被多取了一个元素（`Zip::queued` 的作用）。
//! 5. 把 `Ticker::new(3, ..)` 的间隔改成 0ms：poll_next 第一次就可能直接 `Ready`，`Pending` 变少。
//! 6. 在 `Take::poll_next` 里把开头“remaining == 0 就直接返回 None”那段删掉：
//!    够数之后 `collect_vec` 还会再 poll 一次，这次会继续去 poll 上游（filter 多看到 7、8），
//!    并在 `remaining -= 1` 处 panic（usize 下溢，debug 构建）——体会 `take` 为什么要先判断再 poll。

use std::collections::VecDeque;
use std::fmt::Debug;
use std::pin::{Pin, pin};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::Duration;

// ===========================================================================
// 0. block_on（park/unpark 版，细节见 c17_mini_executor）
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
// 1. Stream trait（镜像 futures_core::Stream）
// ===========================================================================

trait Stream {
    type Item;

    /// 三种返回：
    /// - `Ready(Some(x))`：又来了一个元素；
    /// - `Ready(None)`：流结束，之后不要再 poll；
    /// - `Pending`：暂时没有，已安排好 wake。
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>>;
}

/// `Box<S>` 也是 Stream：这样 `Box<dyn Stream<Item = T> + Unpin>` 才能当 stream 用。
impl<S: Stream + Unpin + ?Sized> Stream for Box<S> {
    type Item = S::Item;
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<S::Item>> {
        Pin::new(&mut **self).poll_next(cx)
    }
}

// ---------------------------------------------------------------------------
// StreamExt：给所有 Stream 免费加上 next / map / filter / take / zip / chain / collect_vec
// ---------------------------------------------------------------------------

trait StreamExt: Stream {
    /// 返回一个 Future，完成时给出下一个元素（`None` = 结束）。
    /// 这就是 `while let Some(x) = s.next().await` 的来源。
    fn next(&mut self) -> Next<'_, Self>
    where
        Self: Unpin,
    {
        Next { stream: self }
    }

    fn map<T, F: FnMut(Self::Item) -> T>(self, f: F) -> Map<Self, F>
    where
        Self: Sized,
    {
        Map { stream: self, f }
    }

    fn filter<P: FnMut(&Self::Item) -> bool>(self, pred: P) -> Filter<Self, P>
    where
        Self: Sized,
    {
        Filter { stream: self, pred }
    }

    fn take(self, n: usize) -> Take<Self>
    where
        Self: Sized,
    {
        Take {
            stream: self,
            remaining: n,
        }
    }

    fn zip<B: Stream>(self, other: B) -> Zip<Self, B>
    where
        Self: Sized,
    {
        Zip {
            a: self,
            b: other,
            queued: None,
        }
    }

    fn chain<B: Stream<Item = Self::Item>>(self, other: B) -> Chain<Self, B>
    where
        Self: Sized,
    {
        Chain {
            a: Some(self),
            b: other,
        }
    }

    fn logged(self, label: &'static str) -> Logged<Self>
    where
        Self: Sized,
    {
        Logged {
            stream: self,
            label,
        }
    }

    /// 异步版 `collect::<Vec<_>>()`：trait 里的 async fn（默认实现）。
    async fn collect_vec(mut self) -> Vec<Self::Item>
    where
        Self: Sized + Unpin,
    {
        let mut out = Vec::new();
        while let Some(x) = self.next().await {
            out.push(x);
        }
        out
    }
}

impl<S: Stream + ?Sized> StreamExt for S {}

/// `next()` 返回的 future。借用 `&mut S`，因此是 Unpin。
struct Next<'a, S: ?Sized> {
    stream: &'a mut S,
}

impl<S: Stream + Unpin + ?Sized> Future for Next<'_, S> {
    type Output = Option<S::Item>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        Pin::new(&mut *self.stream).poll_next(cx)
    }
}

// ===========================================================================
// 2. 适配器（为了不写 unsafe，一律要求内部 stream 是 Unpin；真实库用 pin-project）
// ===========================================================================

struct Map<S, F> {
    stream: S,
    f: F,
}

impl<S, F, T> Stream for Map<S, F>
where
    S: Stream + Unpin,
    F: FnMut(S::Item) -> T + Unpin,
{
    type Item = T;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<T>> {
        let this = self.get_mut(); // Map<S, F>: Unpin（字段都是 Unpin），所以可以拆 Pin
        Pin::new(&mut this.stream)
            .poll_next(cx)
            .map(|o| o.map(|x| (this.f)(x)))
    }
}

struct Filter<S, P> {
    stream: S,
    pred: P,
}

impl<S, P> Stream for Filter<S, P>
where
    S: Stream + Unpin,
    P: FnMut(&S::Item) -> bool + Unpin,
{
    type Item = S::Item;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<S::Item>> {
        let this = self.get_mut();
        // 循环：被过滤掉的元素要继续取下一个；只有上游 Pending / 结束才返回。
        loop {
            match Pin::new(&mut this.stream).poll_next(cx) {
                Poll::Ready(Some(x)) => {
                    if (this.pred)(&x) {
                        return Poll::Ready(Some(x));
                    }
                    // 不满足：丢掉，接着取
                }
                other => return other,
            }
        }
    }
}

struct Take<S> {
    stream: S,
    remaining: usize,
}

impl<S: Stream + Unpin> Stream for Take<S> {
    type Item = S::Item;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<S::Item>> {
        let this = self.get_mut();
        if this.remaining == 0 {
            // 够数了：直接结束，**不再 poll 上游**（所以 take 能安全地作用在无限流上）。
            return Poll::Ready(None);
        }
        match Pin::new(&mut this.stream).poll_next(cx) {
            Poll::Ready(Some(x)) => {
                this.remaining -= 1;
                Poll::Ready(Some(x))
            }
            Poll::Ready(None) => {
                this.remaining = 0;
                Poll::Ready(None)
            }
            Poll::Pending => Poll::Pending,
        }
    }
}

/// `queued` 存放“a 已经给出但 b 还没给出”的那个元素：
/// 因为 a 的元素一旦取出就不能放回去，b 返回 Pending 时只能先存着。
struct Zip<A: Stream, B> {
    a: A,
    b: B,
    queued: Option<A::Item>,
}

// 自动推导的 Unpin 会要求 `A::Item: Unpin`；但我们从不 pin 这个元素，只是把它搬进搬出，
// 所以手动声明：只要 a、b 本身 Unpin，Zip 就 Unpin。（Unpin 是安全 trait，不需要 unsafe。）
impl<A: Stream + Unpin, B: Unpin> Unpin for Zip<A, B> {}

impl<A: Stream + Unpin, B: Stream + Unpin> Stream for Zip<A, B> {
    type Item = (A::Item, B::Item);

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        if this.queued.is_none() {
            match Pin::new(&mut this.a).poll_next(cx) {
                Poll::Ready(Some(x)) => this.queued = Some(x),
                Poll::Ready(None) => return Poll::Ready(None),
                Poll::Pending => return Poll::Pending,
            }
        }
        match Pin::new(&mut this.b).poll_next(cx) {
            Poll::Ready(Some(y)) => {
                let x = this.queued.take().expect("上面刚存进去");
                Poll::Ready(Some((x, y)))
            }
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending, // x 留在 queued 里，下次直接用
        }
    }
}

struct Chain<A, B> {
    a: Option<A>, // 耗尽后置 None，之后只 poll b
    b: B,
}

impl<A, B> Stream for Chain<A, B>
where
    A: Stream + Unpin,
    B: Stream<Item = A::Item> + Unpin,
{
    type Item = A::Item;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<A::Item>> {
        let this = self.get_mut();
        if let Some(a) = &mut this.a {
            match Pin::new(a).poll_next(cx) {
                Poll::Ready(Some(x)) => return Poll::Ready(Some(x)),
                Poll::Ready(None) => this.a = None, // a 结束了，转去 b
                Poll::Pending => return Poll::Pending,
            }
        }
        Pin::new(&mut this.b).poll_next(cx)
    }
}

/// 调试用：打印每一次 `poll_next` 的结果。让你亲眼看到 Pending / Ready(Some) / Ready(None)。
struct Logged<S> {
    stream: S,
    label: &'static str,
}

impl<S> Stream for Logged<S>
where
    S: Stream + Unpin,
    S::Item: Debug,
{
    type Item = S::Item;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<S::Item>> {
        let this = self.get_mut();
        let r = Pin::new(&mut this.stream).poll_next(cx);
        match &r {
            Poll::Pending => println!("      [{}] poll_next -> Pending", this.label),
            Poll::Ready(Some(x)) => {
                println!("      [{}] poll_next -> Ready(Some({x:?}))", this.label)
            }
            Poll::Ready(None) => println!("      [{}] poll_next -> Ready(None)", this.label),
        }
        r
    }
}

// ===========================================================================
// 3. 几个 stream 来源
// ===========================================================================

/// 把任意迭代器变成 stream：永远立刻 Ready，从不 Pending。（futures::stream::iter）
struct Iter<I> {
    iter: I,
}

fn iter<I: IntoIterator>(i: I) -> Iter<I::IntoIter> {
    Iter {
        iter: i.into_iter(),
    }
}

impl<I: Iterator + Unpin> Stream for Iter<I> {
    type Item = I::Item;
    fn poll_next(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<I::Item>> {
        Poll::Ready(self.get_mut().iter.next())
    }
}

struct TickerState {
    ready: VecDeque<u32>,
    done: bool,
    waker: Option<Waker>,
}

/// 定时 stream：后台线程每隔 `interval` 产生一个 tick（1, 2, 3, ...），共 n 个。
/// 与 `tokio::time::interval` 同类，只是用线程实现。
struct Ticker {
    shared: Arc<Mutex<TickerState>>,
}

impl Ticker {
    fn new(n: u32, interval: Duration) -> Self {
        let shared = Arc::new(Mutex::new(TickerState {
            ready: VecDeque::new(),
            done: false,
            waker: None,
        }));
        let producer = shared.clone();
        thread::spawn(move || {
            for i in 1..=n {
                thread::sleep(interval);
                let waker = {
                    let mut st = producer.lock().unwrap();
                    st.ready.push_back(i);
                    st.waker.take()
                };
                if let Some(w) = waker {
                    w.wake(); // 通知消费者：有新元素了
                }
            }
            let waker = {
                let mut st = producer.lock().unwrap();
                st.done = true;
                st.waker.take()
            };
            if let Some(w) = waker {
                w.wake(); // 通知消费者：流结束了（它需要看到 None）
            }
        });
        Ticker { shared }
    }
}

impl Stream for Ticker {
    type Item = u32;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<u32>> {
        let mut st = self.shared.lock().unwrap();
        if let Some(v) = st.ready.pop_front() {
            Poll::Ready(Some(v))
        } else if st.done {
            Poll::Ready(None)
        } else {
            st.waker = Some(cx.waker().clone()); // 登记（每次 poll 都更新为最新的 waker）
            Poll::Pending
        }
    }
}

/// 手写有状态 stream：斐波那契。无需任何异步 IO，永不 Pending。
/// `async-stream` 宏的 `stream! { yield x; }` 会为你生成类似的状态机。
struct Fib {
    cur: u64,
    next: u64,
}

impl Stream for Fib {
    type Item = u64;
    fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<u64>> {
        let out = self.cur;
        self.cur = self.next;
        self.next += out;
        Poll::Ready(Some(out))
    }
}

fn main() {
    println!("===== c17_stream_trait =====\n");

    // -----------------------------------------------------------------------
    println!("[1] 把迭代器变成 stream，用 while let + next().await 消费");
    block_on(async {
        let mut s = iter(["苹果", "香蕉", "橙子"]);
        while let Some(fruit) = s.next().await {
            println!("    收到：{fruit}");
        }
        println!("    next() 返回 None => 流结束");
    });
    println!();

    // -----------------------------------------------------------------------
    println!("[2] 适配器链：iter(1..) 无限流 -> filter(偶数) -> map(平方) -> take(3)");
    let squares = block_on(
        iter(1..)
            .filter(|x| {
                println!("      filter 看到 {x}");
                x % 2 == 0
            })
            .map(|x| x * x)
            .take(3)
            .collect_vec(),
    );
    println!("    结果 = {squares:?}");
    println!(
        "    （filter 只看到 1..=6：take(3) 拿够 4、16、36 就不再 poll 上游，无限流也能结束）\n"
    );

    // -----------------------------------------------------------------------
    println!("[3] Ticker 定时流 + Logged：亲眼看 Pending / Ready 交替");
    block_on(async {
        let mut ticks = Ticker::new(3, Duration::from_millis(60)).logged("ticker");
        while let Some(n) = ticks.next().await {
            println!("    while let 收到 tick {n}");
        }
        println!("    循环结束（ticker 发完 3 个后返回 None）");
    });
    println!();

    // -----------------------------------------------------------------------
    println!("[4a] zip：ticker（3 个）配对 iter 的 4 个字符串，任意一边结束整体就结束");
    let pairs = block_on(
        Ticker::new(3, Duration::from_millis(40))
            .zip(iter(["a", "b", "c", "d"]))
            .collect_vec(),
    );
    println!("    结果 = {pairs:?}（\"d\" 没有配对对象，被丢弃）");

    println!("[4b] chain：先 iter(100, 200)，再 ticker 的 1, 2");
    let chained = block_on(
        iter([100u32, 200])
            .chain(Ticker::new(2, Duration::from_millis(40)))
            .collect_vec(),
    );
    println!("    结果 = {chained:?}\n");

    // -----------------------------------------------------------------------
    println!("[5] Box<dyn Stream + Unpin>：不同来源统一成一种类型");
    let mut sources: Vec<(&str, Box<dyn Stream<Item = u32> + Unpin>)> = vec![
        ("iter", Box::new(iter([7u32, 8, 9]))),
        (
            "ticker",
            Box::new(Ticker::new(2, Duration::from_millis(30))),
        ),
        (
            "fib.map",
            Box::new(Fib { cur: 0, next: 1 }.take(5).map(|x| x as u32)),
        ),
    ];
    for (name, s) in sources.iter_mut() {
        let items = block_on(async {
            let mut v = Vec::new();
            while let Some(x) = s.next().await {
                v.push(x);
            }
            v
        });
        println!("    {name:<8} => {items:?}");
    }
    println!();

    // -----------------------------------------------------------------------
    println!("[6] 手写有状态 stream：Fib 取前 10 个");
    let fibs = block_on(Fib { cur: 0, next: 1 }.take(10).collect_vec());
    println!("    {fibs:?}");

    println!("\n===== 完 =====");
}
