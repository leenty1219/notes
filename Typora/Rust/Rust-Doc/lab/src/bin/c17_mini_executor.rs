//! # c17_mini_executor：只用标准库，手写一个能跑的 async 运行时
//!
//! 运行：`cargo run -p lab --bin c17_mini_executor`
//!
//! 这个程序把“tokio 在背后替你做的事”缩小到 ~300 行，每一块都能对上 tokio 里的同名物：
//!
//! | 这里的零件                | tokio 里对应的东西                       |
//! |---------------------------|------------------------------------------|
//! | `block_on`（park/unpark） | `Runtime::block_on`                      |
//! | `Spawner::spawn`          | `tokio::spawn`                           |
//! | `Task` + `impl Wake`      | 任务（Task）与它的 `Waker`               |
//! | 就绪队列（mpsc 通道）     | 调度器的 run queue                       |
//! | `Timer` 线程 + `Sleep`    | `tokio::time` 的时间轮 / `sleep`         |
//! | `JoinHandle`（手写 oneshot）| `tokio::task::JoinHandle`              |
//! | `async_channel`           | `tokio::sync::mpsc`                      |
//! | `yield_now`               | `tokio::task::yield_now`                 |
//!
//! 观察（输出里的 `[1]`…`[4]`）：
//! - [1] `block_on`：poll 返回 `Pending` 后线程 `park` 睡觉（不占 CPU），
//!   定时器线程到点后 `wake` → `unpark`，主线程醒来再 poll，拿到结果。
//! - [2] 三个任务分别睡 300/100/200ms，**完成顺序是 100、200、300**，总耗时约等于最长的那个，
//!   而不是三者之和：`Sleep` 不会阻塞执行器线程，只是把 waker 交给定时器线程。
//! - [3] 两个任务用 `yield_now` 交替执行（A1 B1 A2 B2 …）；
//!   生产者/消费者用手写异步通道通信：消费者在队列空时 `Pending`，被生产者的 `send` 唤醒。
//! - [4] 手写 `JoinHandle`：父任务 spawn 两个子任务并 `.await` 它们的结果。
//!
//! 日志格式：`[executor] poll task N` 是执行器开始 poll 任务 N；
//! `[wake] ...` 是某个 waker 被调用（注意看它是在哪个线程里发生的）；
//! `[task N] ...` 是任务 N 自己打印的。所有事件之间至少相隔数十毫秒，所以每次运行的输出顺序一致
//! （耗时只以“是否落在合理区间”的布尔值打印，不打印具体毫秒数）。
//!
//! ## 试着改改
//! 1. 把 `yield_now` 里的 `cx.waker().wake_by_ref();` 注释掉：任务返回 `Pending` 却没人会再唤醒它，
//!    执行器 5 秒后 panic（“丢失唤醒”，lost wakeup，是手写 Future 最常见的 bug）。
//! 2. 在 [2] 的某个 `async` 块里写 `let rc = std::rc::Rc::new(1); sleep(..).await; drop(rc);`：
//!    编译错误（无错误码）`error: future cannot be sent between threads safely`，
//!    note 里指出 `Rc<i32>` 不是 `Send`——`Spawner::spawn` 要求 `F: Send`，
//!    因为任务可能被别的线程 poll，Rc 跨 await 存活就不 Send。
//! 3. 把 [2] 里三个 `sleep` 时长改成 `Duration::from_millis(0)`，观察 `Sleep` 第一次 poll 就 `Ready`，
//!    不会注册定时器。
//! 4. 把 `Spawner::spawn` 的 `F: ... + 'static` 去掉：编译错误 E0310
//!    （`the parameter type F may not live long enough`：`Box<dyn Future + Send>` 默认 `'static`，
//!    装进去的东西不能借用局部变量）。
//! 5. 在 [2] 里再 spawn 一个 `loop {}`（不含 await 的死循环）任务：
//!    整个单线程执行器被它卡死——这就是“async 里不要做阻塞/长时间计算”的原因。
//!    （改完记得 Ctrl-C；本演示默认不包含它。）

use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};
use std::fmt::Display;
use std::pin::{Pin, pin};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, Once};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

// ===========================================================================
// 0. 日志：让每一步都带上“是哪个任务在说话”
// ===========================================================================

thread_local! {
    /// 当前正在被 poll 的任务 id（0 表示不在任何任务里，比如 block_on 或 main）。
    /// 执行器在 poll 之前设置它，这样 `Sleep`、通道等“深处”的代码也能打印出任务 id，
    /// 就像 tokio 的 `task::id()` 靠线程局部变量一样。
    static CURRENT: Cell<usize> = const { Cell::new(0) };
}

fn log(msg: impl Display) {
    match CURRENT.get() {
        0 => println!("    [main] {msg}"),
        id => println!("    [task {id}] {msg}"),
    }
}

// ===========================================================================
// 1. block_on：用线程 park/unpark 实现“阻塞等一个 future 完成”
// ===========================================================================

/// 唤醒器：被 wake 时 unpark 目标线程。
struct ThreadWaker {
    thread: Thread,
    /// `park` 允许“虚假唤醒”（没人 unpark 也可能返回），所以需要一个标志位记录“真的被唤醒过”。
    woken: AtomicBool,
}

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        println!(
            "    [wake] block_on 的 waker 被调用（线程 {:?}）-> unpark",
            thread::current().name()
        );
        self.woken.store(true, SeqCst);
        self.thread.unpark();
    }
}

/// 最小可用的 `block_on`。与 `c17_future_is_lazy` 里的空 Waker 版本相比，
/// 这个版本在 `Pending` 时真的让线程睡觉，直到有人 wake。
fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let tw = Arc::new(ThreadWaker {
        thread: thread::current(),
        woken: AtomicBool::new(false),
    });
    // `Arc<impl Wake>` 可以直接 `.into()` 成 `Waker`（std::task::Wake 的好处：不用手写 RawWakerVTable）。
    let waker = Waker::from(tw.clone());
    let mut cx = Context::from_waker(&waker);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => {
                println!("    [block_on] poll -> Ready");
                return v;
            }
            Poll::Pending => {
                println!("    [block_on] poll -> Pending，线程 park（睡眠，不占 CPU）");
                // 先看标志位再 park：wake 可能发生在 poll 返回之前，那时 park 会立刻返回（unpark 令牌）。
                while !tw.woken.swap(false, SeqCst) {
                    thread::park();
                }
            }
        }
    }
}

// ===========================================================================
// 2. 定时器：一个后台线程 + 一个按到期时间排序的小顶堆
// ===========================================================================

struct Entry {
    deadline: Instant,
    seq: u64, // 同一时刻到期时按登记先后，保证顺序稳定
    waker: Waker,
}

// BinaryHeap 是大顶堆；把比较反过来，堆顶就是“最早到期”的。
impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .deadline
            .cmp(&self.deadline)
            .then(other.seq.cmp(&self.seq))
    }
}
impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Entry {}

struct TimerState {
    heap: BinaryHeap<Entry>,
    seq: u64,
}

struct Timer {
    state: Mutex<TimerState>,
    cv: Condvar,
}

static TIMER: Timer = Timer {
    state: Mutex::new(TimerState {
        heap: BinaryHeap::new(),
        seq: 0,
    }),
    cv: Condvar::new(),
};
static TIMER_THREAD: Once = Once::new();

impl Timer {
    /// 登记“到 deadline 时请 wake 这个 waker”。第一次调用时懒启动定时器线程。
    fn register(&'static self, deadline: Instant, waker: Waker) {
        TIMER_THREAD.call_once(|| {
            thread::Builder::new()
                .name("mini-timer".into())
                .spawn(|| TIMER.run())
                .expect("启动定时器线程失败");
        });
        let mut st = self.state.lock().unwrap();
        st.seq += 1;
        let seq = st.seq;
        st.heap.push(Entry {
            deadline,
            seq,
            waker,
        });
        drop(st);
        // 新的最早到期时间可能比定时器线程正在等的更早，叫醒它重新计算。
        self.cv.notify_one();
    }

    /// 定时器线程主循环：取出所有到期的 waker 并 wake；否则睡到最近的 deadline。
    fn run(&self) -> ! {
        let mut st = self.state.lock().unwrap();
        loop {
            let now = Instant::now();
            let mut due = Vec::new();
            while st.heap.peek().is_some_and(|e| e.deadline <= now) {
                due.push(st.heap.pop().unwrap().waker);
            }
            if !due.is_empty() {
                // 先放锁再 wake：wake 可能做任意事（排队、打印），别在持锁时做。
                drop(st);
                for w in due {
                    w.wake();
                }
                st = self.state.lock().unwrap();
                continue;
            }
            let wait = st.heap.peek().map(|e| e.deadline - now);
            st = match wait {
                Some(d) => self.cv.wait_timeout(st, d).unwrap().0,
                None => self.cv.wait(st).unwrap(),
            };
        }
    }
}

/// `sleep(d)`：到点才 `Ready` 的 future。**它从不阻塞线程**。
struct Sleep {
    deadline: Instant,
    /// 已经登记过的 waker；同一个任务重复 poll 时用 `will_wake` 避免重复登记。
    registered: Option<Waker>,
}

/// 注意：deadline 在调用 `sleep()` 时就确定（与 tokio 一致），而不是第一次 poll 时。
fn sleep(d: Duration) -> Sleep {
    Sleep {
        deadline: Instant::now() + d,
        registered: None,
    }
}

impl Future for Sleep {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if Instant::now() >= self.deadline {
            return Poll::Ready(());
        }
        // 没到点：把 waker 留给定时器线程，然后返回 Pending。
        // 这就是 Future 的契约：返回 Pending 的同时，必须安排好“将来有人调用 waker”。
        let need_register = match &self.registered {
            Some(w) => !w.will_wake(cx.waker()),
            None => true,
        };
        if need_register {
            log("Sleep: 还没到点，把 waker 交给定时器线程 -> Pending");
            TIMER.register(self.deadline, cx.waker().clone());
            self.registered = Some(cx.waker().clone());
        }
        Poll::Pending
    }
}

/// 让出一次：自己唤醒自己，但排到队尾，让别的任务先跑。
struct YieldNow(bool);

fn yield_now() -> YieldNow {
    YieldNow(false)
}

impl Future for YieldNow {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            cx.waker().wake_by_ref(); // 试着改改 #1：注释掉它试试
            Poll::Pending
        }
    }
}

// ===========================================================================
// 3. 多任务执行器：Task + Wake + 就绪队列 + Spawner
// ===========================================================================

type BoxFuture = Pin<Box<dyn Future<Output = ()> + Send>>;

/// 一个被 spawn 的任务。
struct Task {
    id: usize,
    /// `Option` 让“已完成”可以表示为 `None`；`Mutex` 让 `Task` 满足 `Sync`
    /// （waker 可能在别的线程被调用，需要 `Arc<Task>: Send + Sync`）。
    future: Mutex<Option<BoxFuture>>,
    /// 就绪队列的发送端：wake 就是“把自己（Arc<Task>）再塞回队列”。
    queue: Sender<Arc<Task>>,
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        println!(
            "    [wake] task {} 被放回就绪队列（调用线程: {}）",
            self.id,
            thread::current().name().unwrap_or("?")
        );
        // 接收端已关闭（执行器结束）时 send 会失败；此时唤醒已经没有意义，忽略即可。
        let _ = self.queue.send(self.clone());
    }
}

/// 可以克隆、可以搬进任务里的“发射器”，对应 `tokio::spawn`。
#[derive(Clone)]
struct Spawner {
    queue: Sender<Arc<Task>>,
    /// 还没完成的任务数：降到 0 时执行器退出。
    pending: Arc<AtomicUsize>,
    next_id: Arc<AtomicUsize>,
}

struct Executor {
    ready: Receiver<Arc<Task>>,
    pending: Arc<AtomicUsize>,
}

fn new_executor() -> (Executor, Spawner) {
    let (tx, rx) = channel();
    let pending = Arc::new(AtomicUsize::new(0));
    (
        Executor {
            ready: rx,
            pending: pending.clone(),
        },
        Spawner {
            queue: tx,
            pending,
            next_id: Arc::new(AtomicUsize::new(1)),
        },
    )
}

impl Spawner {
    /// 把 future 装箱后做成任务，放进就绪队列。返回任务 id。
    /// - `Send`：任务可能被其他线程 poll/唤醒；
    /// - `'static`：任务活得比调用者的栈帧久，不能借用局部变量。
    fn spawn<F>(&self, fut: F) -> usize
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let id = self.next_id.fetch_add(1, SeqCst);
        self.pending.fetch_add(1, SeqCst);
        let task = Arc::new(Task {
            id,
            future: Mutex::new(Some(Box::pin(fut))),
            queue: self.queue.clone(),
        });
        println!("    [spawn] 创建 task {id}，放入就绪队列");
        self.queue.send(task).expect("执行器已经退出");
        id
    }

    /// 带返回值的 spawn：future 的结果经由手写的 oneshot 交给 `JoinHandle`。
    fn spawn_with_handle<T, F>(&self, fut: F) -> JoinHandle<T>
    where
        T: Send + 'static,
        F: Future<Output = T> + Send + 'static,
    {
        let slot = Arc::new(Mutex::new(Slot {
            value: None,
            waker: None,
        }));
        let slot2 = slot.clone();
        // 包一层：先 await 原 future，再把结果放进槽位，并唤醒等待者。
        self.spawn(async move {
            let v = fut.await;
            let waiter = {
                let mut s = slot2.lock().unwrap();
                s.value = Some(v);
                s.waker.take()
            };
            if let Some(w) = waiter {
                w.wake();
            }
        });
        JoinHandle { slot }
    }
}

impl Executor {
    /// 主循环：从就绪队列里拿任务 poll，直到所有任务完成。
    fn run(self) {
        while self.pending.load(SeqCst) > 0 {
            // 队列空时线程在这里睡眠，等定时器线程或别的任务 wake。
            // 超时仅用来避免“丢失唤醒”时无限挂死（见“试着改改 #1”）。
            let task = self
                .ready
                .recv_timeout(Duration::from_secs(5))
                .expect("executor 卡死：还有任务没完成，却没有任何唤醒（丢失唤醒？）");

            let mut slot = task.future.lock().unwrap();
            let Some(mut fut) = slot.take() else {
                continue; // 任务已完成后又收到一次迟到的唤醒：忽略
            };
            println!("  [executor] poll task {}", task.id);
            let waker = Waker::from(task.clone());
            let mut cx = Context::from_waker(&waker);
            CURRENT.set(task.id);
            let r = fut.as_mut().poll(&mut cx);
            CURRENT.set(0);
            match r {
                Poll::Pending => *slot = Some(fut), // 放回去，等下一次 wake
                Poll::Ready(()) => {
                    println!("  [executor] task {} 完成（future 被丢弃）", task.id);
                    self.pending.fetch_sub(1, SeqCst);
                }
            }
        }
    }
}

// ===========================================================================
// 4. 手写 JoinHandle（oneshot）
// ===========================================================================

/// 结果槽：子任务写，`JoinHandle` 读。
struct Slot<T> {
    value: Option<T>,
    waker: Option<Waker>, // 等待结果的任务的 waker
}

struct JoinHandle<T> {
    slot: Arc<Mutex<Slot<T>>>,
}

impl<T> Future for JoinHandle<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        let mut s = self.slot.lock().unwrap();
        match s.value.take() {
            Some(v) => Poll::Ready(v),
            None => {
                // 结果还没到：登记自己的 waker，子任务完成时会叫醒我们。
                s.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

// ===========================================================================
// 5. 手写异步 mpsc 通道（无界）
// ===========================================================================

struct Chan<T> {
    queue: VecDeque<T>,
    senders: usize,
    rx_waker: Option<Waker>,
}

struct AsyncTx<T>(Arc<Mutex<Chan<T>>>);
struct AsyncRx<T>(Arc<Mutex<Chan<T>>>);

fn async_channel<T>() -> (AsyncTx<T>, AsyncRx<T>) {
    let chan = Arc::new(Mutex::new(Chan {
        queue: VecDeque::new(),
        senders: 1,
        rx_waker: None,
    }));
    (AsyncTx(chan.clone()), AsyncRx(chan))
}

impl<T> AsyncTx<T> {
    /// 发送不需要 await（无界队列永远放得下），但要唤醒可能在等的接收者。
    fn send(&self, v: T) {
        let waker = {
            let mut c = self.0.lock().unwrap();
            c.queue.push_back(v);
            c.rx_waker.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    }
}

impl<T> Clone for AsyncTx<T> {
    fn clone(&self) -> Self {
        self.0.lock().unwrap().senders += 1;
        AsyncTx(self.0.clone())
    }
}

impl<T> Drop for AsyncTx<T> {
    /// 最后一个发送者被丢弃 = 通道关闭；要叫醒接收者，让它看到 `None`。
    fn drop(&mut self) {
        let waker = {
            let mut c = self.0.lock().unwrap();
            c.senders -= 1;
            if c.senders == 0 {
                c.rx_waker.take()
            } else {
                None
            }
        };
        if let Some(w) = waker {
            w.wake();
        }
    }
}

impl<T> AsyncRx<T> {
    fn recv(&mut self) -> Recv<'_, T> {
        Recv { rx: self }
    }
}

/// `rx.recv()` 返回的 future。借用 `&mut AsyncRx`，所以同一时刻只能有一个等待者。
struct Recv<'a, T> {
    rx: &'a mut AsyncRx<T>,
}

impl<T> Future for Recv<'_, T> {
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<T>> {
        let mut c = self.rx.0.lock().unwrap();
        if let Some(v) = c.queue.pop_front() {
            Poll::Ready(Some(v))
        } else if c.senders == 0 {
            Poll::Ready(None) // 队列空且没有发送者：流结束
        } else {
            c.rx_waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

// ===========================================================================
// 演示
// ===========================================================================

fn main() {
    println!("===== c17_mini_executor =====\n");

    // -----------------------------------------------------------------------
    println!("[1] block_on + Sleep：Pending 后线程 park，定时器线程到点唤醒");
    let started = Instant::now();
    let v = block_on(async {
        sleep(Duration::from_millis(50)).await;
        42
    });
    println!(
        "    结果 = {v}，耗时 >= 50ms: {}\n",
        started.elapsed() >= Duration::from_millis(50)
    );

    // -----------------------------------------------------------------------
    println!("[2] 三个任务并发 sleep（300 / 100 / 200 ms）：完成顺序 = 睡得短的先醒");
    let (ex, sp) = new_executor();
    for (name, ms) in [("A", 300u64), ("B", 100), ("C", 200)] {
        sp.spawn(async move {
            log(format!("{name} 开始，将睡 {ms}ms"));
            sleep(Duration::from_millis(ms)).await;
            log(format!("{name} 睡醒了"));
        });
    }
    let started = Instant::now();
    ex.run();
    let elapsed = started.elapsed();
    println!(
        "    总耗时 >= 300ms（最长者）: {}；< 600ms（三者之和）: {}\n",
        elapsed >= Duration::from_millis(300),
        elapsed < Duration::from_millis(600),
    );

    // -----------------------------------------------------------------------
    println!("[3a] yield_now：两个任务交替执行（单线程协作式调度）");
    let (ex, sp) = new_executor();
    for name in ["A", "B"] {
        sp.spawn(async move {
            for round in 1..=2 {
                log(format!("{name} 第 {round} 轮"));
                yield_now().await; // 让出：自己排到队尾
            }
            log(format!("{name} 结束"));
        });
    }
    ex.run();
    println!();

    println!("[3b] 异步通道：生产者每 40ms 发一个，消费者队列空时 Pending");
    let (ex, sp) = new_executor();
    let (tx, mut rx) = async_channel::<u32>();
    sp.spawn(async move {
        for i in 1..=3 {
            log(format!("生产者发送 {i}"));
            tx.send(i);
            sleep(Duration::from_millis(40)).await;
        }
        log("生产者结束，丢弃 tx -> 通道关闭");
        // tx 在这里被 drop：触发 AsyncTx::drop，唤醒接收者
    });
    sp.spawn(async move {
        while let Some(v) = rx.recv().await {
            log(format!("消费者收到 {v}"));
        }
        log("消费者：通道已关闭，退出循环");
    });
    ex.run();
    println!();

    // -----------------------------------------------------------------------
    println!("[4] JoinHandle：父任务 spawn 两个子任务并 await 它们的返回值");
    let (ex, sp) = new_executor();
    let sp_inner = sp.clone(); // 任务里要 spawn，就得把 Spawner 克隆一份搬进去
    sp.spawn(async move {
        let h1 = sp_inner.spawn_with_handle(async {
            sleep(Duration::from_millis(80)).await;
            10
        });
        let h2 = sp_inner.spawn_with_handle(async {
            sleep(Duration::from_millis(40)).await;
            20
        });
        log("父任务：先 await h1（80ms），h2 其实更早完成，稍后 await 它会立刻 Ready");
        let a = h1.await;
        log(format!("拿到 h1 = {a}"));
        let b = h2.await;
        log(format!("拿到 h2 = {b}，合计 {}", a + b));
    });
    ex.run();

    println!("\n===== 完（所有任务完成，executor 自行退出）=====");
}
