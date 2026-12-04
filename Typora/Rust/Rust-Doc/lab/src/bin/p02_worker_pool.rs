//! # p02_worker_pool：手写线程池（旗舰示例，只用标准库）
//!
//! 运行：`cargo run -p lab --bin p02_worker_pool`
//!
//! 这个程序把第 16 章的零件拼成一个"能干活"的东西：
//!
//! ```text
//!                      ┌────────── Arc<Mutex<Receiver<Job>>> ──────────┐
//!   主线程 ── Job ──►  │ worker-0   worker-1   worker-2   worker-3     │ ──► 结果通道 ──► 主线程汇总
//!   (Sender<Job>)      └───────────────────────────────────────────────┘
//!                         ▲ 共享统计：Arc<Mutex<..>> + AtomicUsize
//! ```
//!
//! 用到的知识点：
//! - `mpsc::channel`：任务队列（多生产者，单消费者）。
//! - `Arc<Mutex<Receiver<_>>>`：把"单消费者"的 Receiver 变成"工人们轮流抢活"。
//! - `Box<dyn FnOnce() + Send + 'static>`：把任意闭包装成统一的任务类型。
//! - `Arc<Mutex<..>>` / `AtomicUsize`：共享统计。
//! - `catch_unwind`：一个任务 panic 不会拖垮整个线程池。
//! - `Drop`：丢掉线程池 = 优雅关闭（关闭通道 → 工人自然退出 → join）。
//! - `thread::Builder`：给线程起名字，调试时一目了然。
//!
//! ## 观察什么
//! 1. 第 [2] 步：20 个"数质数"的分块任务并行执行，汇总结果与单线程结果相同。
//! 2. 第 [3] 步：`submit` 返回一个 Receiver，相当于最简陋的 Future/JoinHandle。
//! 3. 第 [4] 步：某个任务 panic，线程池继续工作，失败数被统计。
//! 4. 第 [5] 步：`drop(pool)` 时，已排队的任务全部做完才退出（优雅关闭）。
//!
//! ## 试着改改
//! 1. 把 `WORKERS` 改成 1，再改成 8，观察"并行耗时"那一行的变化
//!    （debug 模式下差距也很明显；`--release` 更明显）。
//! 2. 在 `ThreadPool::drop` 里把 `drop(self.sender.take())` 这一行注释掉，
//!    程序会永远卡住：工人在 `recv()` 上等新任务，而发送端还活着。
//!    这是线程池最常见的 bug：忘了关闭通道。
//! 3. 把 `Job` 类型里的 `+ Send` 去掉，会得到 E0277
//!    （`dyn FnOnce() cannot be sent between threads safely`）。
//! 4. 去掉 `execute` 里的 `'static` 约束并让闭包借用局部变量，会得到 E0597
//!    （borrowed value does not live long enough）：线程池里的任务活得比调用者久，
//!    需要借用时请改用 `std::thread::scope`。
//! 5. 把 worker 里的 `catch_unwind` 去掉，第 [4] 步的 panic 会杀死一个工人线程
//!    （线程池悄悄少了一个人）；`drop(pool)` 时 join 到它会拿到 `Err`，
//!    被 `let _ =` 吞掉。把任务改成连环 panic，工人全死光后 `execute` 会 panic。

use std::collections::BTreeMap;
use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// 线程数。改成 1 / 8 看看速度变化。
const WORKERS: usize = 4;

/// 任务类型：装箱的、只调用一次的、可跨线程发送的闭包。
type Job = Box<dyn FnOnce() + Send + 'static>;

/// 所有工人共享的统计数据。
#[derive(Default)]
struct Stats {
    /// 已成功完成的任务数（原子计数器，不需要锁）。
    completed: AtomicUsize,
    /// panic 掉的任务数。
    panicked: AtomicUsize,
    /// 每个工人处理了多少任务（需要按名字聚合，所以用 Mutex 包一个 map）。
    per_worker: Mutex<BTreeMap<usize, usize>>,
}

struct Worker {
    id: usize,
    handle: Option<JoinHandle<()>>,
}

struct ThreadPool {
    workers: Vec<Worker>,
    /// `Option` 是为了在 Drop 里能 `take()` 出来并真正 drop 掉发送端。
    sender: Option<Sender<Job>>,
    stats: Arc<Stats>,
}

impl ThreadPool {
    fn new(size: usize) -> ThreadPool {
        assert!(size > 0, "线程池至少要有 1 个工人");
        let (sender, receiver) = mpsc::channel::<Job>();
        // Receiver 不能 Clone（mpsc = multi producer, SINGLE consumer）。
        // 想让多个工人共用它：Arc 共享所有权 + Mutex 保证同一时刻只有一个工人在 recv。
        let receiver = Arc::new(Mutex::new(receiver));
        let stats = Arc::new(Stats::default());

        let workers = (0..size)
            .map(|id| Worker::spawn(id, Arc::clone(&receiver), Arc::clone(&stats)))
            .collect();

        ThreadPool {
            workers,
            sender: Some(sender),
            stats,
        }
    }

    /// 提交一个"不关心返回值"的任务。
    fn execute<F>(&self, job: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.sender
            .as_ref()
            .expect("线程池已关闭")
            .send(Box::new(job))
            .expect("所有工人都已退出，任务无处可去");
    }

    /// 提交一个有返回值的任务，返回一个"取货凭证"（Receiver）。
    /// 这就是最简陋的 JoinHandle / Future：调用者稍后 `recv()` 取结果。
    fn submit<F, T>(&self, job: F) -> Receiver<T>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let (tx, rx) = mpsc::channel();
        self.execute(move || {
            // 对方可能已经不想要结果了（rx 被丢掉），send 失败也无所谓。
            let _ = tx.send(job());
        });
        rx
    }
}

impl Worker {
    fn spawn(id: usize, queue: Arc<Mutex<Receiver<Job>>>, stats: Arc<Stats>) -> Worker {
        let handle = thread::Builder::new()
            .name(format!("worker-{id}"))
            .spawn(move || {
                loop {
                    // 关键：锁只在 recv() 期间持有。
                    // `let job = queue.lock().unwrap().recv();` 这一句结束后，
                    // 临时的 MutexGuard 在分号处就被丢掉了，
                    // 所以别的工人可以在我执行任务时去抢下一个任务。
                    // （如果写成 `while let Ok(job) = queue.lock().unwrap().recv() { job() }`，
                    //  guard 会活到循环体结束，等于所有任务串行执行！）
                    let message = queue.lock().unwrap().recv();
                    match message {
                        Ok(job) => {
                            // 任务 panic 时不让工人线程死掉：捕获并计数。
                            let outcome = panic::catch_unwind(AssertUnwindSafe(job));
                            match outcome {
                                Ok(()) => {
                                    stats.completed.fetch_add(1, Ordering::Relaxed);
                                }
                                Err(_) => {
                                    stats.panicked.fetch_add(1, Ordering::Relaxed);
                                }
                            }
                            *stats.per_worker.lock().unwrap().entry(id).or_insert(0) += 1;
                        }
                        // 所有 Sender 都被丢掉且队列已空 => recv 返回 Err => 收工。
                        Err(_) => break,
                    }
                }
            })
            .expect("创建线程失败");
        Worker {
            id,
            handle: Some(handle),
        }
    }
}

impl Drop for ThreadPool {
    /// 优雅关闭：先关通道，再等工人。
    fn drop(&mut self) {
        // 1. 丢掉发送端。已经在队列里的任务仍会被取完，之后 recv() 返回 Err。
        drop(self.sender.take());
        // 2. 逐个 join，保证"drop 返回时所有任务都已做完"。
        for worker in &mut self.workers {
            if let Some(handle) = worker.handle.take() {
                let _ = handle.join();
                println!("    [shutdown] worker-{} 已退出", worker.id);
            }
        }
    }
}

/// 朴素的质数判断，故意写得"慢一点"，好让并行的收益看得见。
fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n.is_multiple_of(d) {
            return false;
        }
        d += 1;
    }
    true
}

fn count_primes(range: std::ops::Range<u64>) -> usize {
    range.filter(|&n| is_prime(n)).count()
}

fn main() {
    // panic 的默认提示会打到 stderr，把它换成一行安静的说明，输出更好读。
    panic::set_hook(Box::new(|info| {
        let msg = info
            .payload()
            .downcast_ref::<&str>()
            .copied()
            .unwrap_or("<非字符串 panic>");
        // 线程名（worker-N）每次运行可能不同，这里不打印，保持输出稳定。
        println!("    [panic hook] 某个工人线程 panic 了：{msg}");
    }));

    println!("=== [1] 创建线程池：{WORKERS} 个工人 ===");
    let pool = ThreadPool::new(WORKERS);

    // ------------------------------------------------------------------
    println!("\n=== [2] 并行数质数：把 0..400_000 切成 20 块，结果经通道汇总 ===");
    const LIMIT: u64 = 400_000;
    const CHUNKS: u64 = 20;
    let chunk_size = LIMIT / CHUNKS;

    let (result_tx, result_rx) = mpsc::channel::<(u64, usize)>();
    let start = Instant::now();
    for i in 0..CHUNKS {
        // 每个任务拿一个 Sender 的克隆：多生产者。
        let tx = result_tx.clone();
        pool.execute(move || {
            let primes = count_primes(i * chunk_size..(i + 1) * chunk_size);
            tx.send((i, primes)).unwrap();
        });
    }
    // 主线程自己手里那个 Sender 必须丢掉，否则下面的 for 循环永远不会结束！
    drop(result_tx);

    // 结果到达的顺序是不确定的，所以先收进 BTreeMap（按块号排序）再打印，输出才稳定。
    let mut by_chunk = BTreeMap::new();
    for (i, primes) in result_rx {
        by_chunk.insert(i, primes);
    }
    let parallel_time = start.elapsed();
    let total_parallel: usize = by_chunk.values().sum();
    for (i, primes) in by_chunk.iter().take(3) {
        println!("  块 {i:>2}: {primes} 个质数");
    }
    println!("  ...（共 {} 块）", by_chunk.len());
    println!("  并行汇总：400000 以内质数共 {total_parallel} 个");

    let start = Instant::now();
    let total_serial = count_primes(0..LIMIT);
    let serial_time = start.elapsed();
    println!("  单线程结果：{total_serial} 个");
    assert_eq!(total_parallel, total_serial, "并行与串行结果必须一致");
    println!("  ✔ 两种算法结果一致");
    println!(
        "  耗时（每次运行会略有不同）：单线程 {:?}，线程池 {:?}",
        serial_time, parallel_time
    );

    // ------------------------------------------------------------------
    println!("\n=== [3] submit：提交任务并拿回\"取货凭证\" ===");
    let tickets: Vec<(u64, Receiver<u64>)> = (1..=5)
        .map(|n| (n, pool.submit(move || (1..=n).product::<u64>())))
        .collect();
    for (n, ticket) in tickets {
        // recv() 会阻塞到对应任务算完；按提交顺序取，所以输出顺序固定。
        println!("  {n}! = {}", ticket.recv().unwrap());
    }

    // ------------------------------------------------------------------
    println!("\n=== [4] 任务 panic：线程池不受影响 ===");
    pool.execute(|| panic!("这个任务故意失败"));
    let after = pool.submit(|| "panic 之后线程池依然能干活");
    println!("  {}", after.recv().unwrap());

    // ------------------------------------------------------------------
    println!("\n=== [5] 优雅关闭：先塞 8 个慢任务，再立刻 drop(pool) ===");
    let slow_done = Arc::new(AtomicUsize::new(0));
    for _ in 0..8 {
        let slow_done = Arc::clone(&slow_done);
        pool.execute(move || {
            thread::sleep(Duration::from_millis(30));
            slow_done.fetch_add(1, Ordering::SeqCst);
        });
    }
    let stats = Arc::clone(&pool.stats);
    println!("  调用 drop(pool)，它会等所有已排队任务做完……");
    drop(pool);
    println!(
        "  drop 返回后，慢任务完成数 = {}（应为 8：关闭不丢任务）",
        slow_done.load(Ordering::SeqCst)
    );

    // ------------------------------------------------------------------
    println!("\n=== [6] 统计 ===");
    let completed = stats.completed.load(Ordering::Relaxed);
    let panicked = stats.panicked.load(Ordering::Relaxed);
    let per_worker = stats.per_worker.lock().unwrap();
    let handled: usize = per_worker.values().sum();
    // 成功的任务：20 个分块 + 5 个阶乘 + 1 个 "panic 之后" + 8 个慢任务 = 34；另有 1 个 panic 的任务
    println!("  成功 {completed}，panic {panicked}，各工人处理总数 {handled}");
    println!("  （每个工人具体处理了几个任务每次运行都不同，这正是并行调度的样子）");
    assert_eq!(completed, 20 + 5 + 1 + 8);
    assert_eq!(panicked, 1);
    assert_eq!(handled, completed + panicked);
    println!("  ✔ 统计与预期一致");
}
