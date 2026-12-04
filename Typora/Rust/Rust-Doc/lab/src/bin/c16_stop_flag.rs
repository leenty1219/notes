//! # c16_stop_flag：优雅停止后台线程（Arc<AtomicBool>、recv_timeout、park、Drop 守卫）
//!
//! 运行：`cargo run -p lab --bin c16_stop_flag`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「停止标志与优雅关闭」
//!
//! ## 观察什么
//! - Rust 没有「强行杀死线程」的 API（那会跳过 drop，留下半截状态）。停止线程是**协作式**的：
//!   线程自己定期检查一个信号，看到就收工。
//! - `Arc<AtomicBool>` 是最小的停止信号；`Relaxed` 就够（这个标志本身是唯一要传达的信息）。
//! - 工作循环里如果在 `sleep` 很久，停止就会被拖慢；改用 `recv_timeout` 或 `park_timeout` 可以「随时被叫醒」。
//! - 把「停止并 join」写进 `Drop`，就得到 RAII 式的后台任务句柄：句柄一丢，后台线程自动收尾。
//!
//! ## 试着改改
//! 1. 步骤 2：把 A 线程的 `sleep(300ms)` 改成 `sleep(1000ms)`，看停止延迟变成秒级。
//! 2. 步骤 4：把 `Drop for Ticker` 里的 `join` 注释掉，句柄 drop 后线程被「分离」，主线程不再等它。
//! 3. 步骤 3：把 `Arc<AtomicBool>` 换成 `thread::scope` 里借用 `&AtomicBool`，对比哪种更省事（步骤 3 已经是借用版）。
//! 4. 给停止标志加一个 `Ordering::Relaxed` → `Ordering::SeqCst`，行为不变；想想为什么这里两者都对。

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 一个 RAII 的后台「滴答」任务：丢掉句柄 = 停止并等它结束
struct Ticker {
    stop: Arc<AtomicBool>,
    ticks: Arc<AtomicU64>,
    handle: Option<JoinHandle<()>>,
}

impl Ticker {
    fn start(period: Duration) -> Ticker {
        let stop = Arc::new(AtomicBool::new(false));
        let ticks = Arc::new(AtomicU64::new(0));
        let handle = {
            let (stop, ticks) = (Arc::clone(&stop), Arc::clone(&ticks));
            thread::spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    ticks.fetch_add(1, Ordering::Relaxed);
                    thread::park_timeout(period); // 可被 unpark 立刻叫醒的「睡眠」
                }
            })
        };
        Ticker {
            stop,
            ticks,
            handle: Some(handle),
        }
    }

    fn ticks(&self) -> u64 {
        self.ticks.load(Ordering::Relaxed)
    }
}

impl Drop for Ticker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            h.thread().unpark(); // 叫醒它，别让它把剩下的 park_timeout 睡完
            h.join().unwrap();
            println!("  [Ticker::drop] 后台线程已停止并回收");
        }
    }
}

fn main() {
    step(1, "最基本的：Arc<AtomicBool> 停止标志");
    let stop = Arc::new(AtomicBool::new(false));
    let worker = {
        let stop = Arc::clone(&stop);
        thread::spawn(move || {
            let mut n = 0u64;
            while !stop.load(Ordering::Relaxed) {
                n += 1;
                thread::sleep(Duration::from_millis(5));
            }
            n // 返回「干了多少轮」
        })
    };
    thread::sleep(Duration::from_millis(60));
    stop.store(true, Ordering::Relaxed); // 发出停止信号
    let rounds = worker.join().unwrap();
    println!("  worker 已停止，干过活（rounds > 0）? {}", rounds > 0);

    step(2, "停止延迟：sleep 循环 vs recv_timeout");
    // A：每轮睡 300ms，期间看不到标志
    let stop_a = Arc::new(AtomicBool::new(false));
    let a = {
        let stop = Arc::clone(&stop_a);
        thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(300));
            }
        })
    };
    // B：用 channel 当停止信号，recv_timeout 既是「睡眠」也是「可被打断」
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let b = thread::spawn(move || {
        // 超时 = 到点了，干一轮活；收到信号或发送端 drop = 退出循环
        while let Err(mpsc::RecvTimeoutError::Timeout) =
            stop_rx.recv_timeout(Duration::from_millis(300))
        {
            // 这里是「周期性工作」
        }
    });
    thread::sleep(Duration::from_millis(50)); // 让两边都进入各自的「等待」
    let t = Instant::now();
    stop_a.store(true, Ordering::Relaxed);
    a.join().unwrap();
    let delay_a = t.elapsed();
    let t = Instant::now();
    drop(stop_tx); // 发送端 drop 本身就是停止信号（也可以 send(())）
    b.join().unwrap();
    let delay_b = t.elapsed();
    println!(
        "  sleep 循环：停止延迟 ≥ 100ms ? {}",
        delay_a >= Duration::from_millis(100)
    );
    println!(
        "  recv_timeout：停止延迟 < 100ms ? {}",
        delay_b < Duration::from_millis(100)
    );

    step(3, "多个 worker 共用一个标志（scope 里借用，不需要 Arc）");
    let stop = AtomicBool::new(false);
    let total = AtomicU64::new(0);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                while !stop.load(Ordering::Relaxed) {
                    total.fetch_add(1, Ordering::Relaxed);
                    thread::sleep(Duration::from_millis(2));
                }
            });
        }
        thread::sleep(Duration::from_millis(40));
        stop.store(true, Ordering::Relaxed); // 一次 store，四个线程都能看到
    }); // scope 结束时自动 join 全部
    println!(
        "  4 个 worker 都已停止，总共干活（total > 0）? {}",
        total.load(Ordering::Relaxed) > 0
    );

    step(
        4,
        "RAII：句柄 drop 时自动停止并 join（park_timeout + unpark，几乎立即响应）",
    );
    {
        let ticker = Ticker::start(Duration::from_secs(10)); // 周期很长：如果不能被叫醒，drop 会等 10 秒
        thread::sleep(Duration::from_millis(50));
        println!(
            "  后台已经滴答过 {} 次（≥ 1）? {}",
            ticker.ticks(),
            ticker.ticks() >= 1
        );
        let t = Instant::now();
        drop(ticker); // 显式 drop 只是为了计时；离开作用域效果相同
        println!(
            "  Ticker 周期 10 秒，但停止只花了不到 1 秒 ? {}",
            t.elapsed() < Duration::from_secs(1)
        );
    }

    step(5, "为什么 Relaxed 就够？什么时候不够？");
    println!("  只传达「该停了」这一个事实：Relaxed 足够，读到 true 就收工。");
    println!(
        "  如果停止之后还要读取别的线程「在停止前写好的数据」，请用 Release 写 + Acquire 读（见 c16_atomics_ordering）。"
    );
    println!("  异步世界里的同类物：tokio_util::sync::CancellationToken（见 ch17-async.md）。");
}
