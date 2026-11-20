//! # a17 · 在 async 里“阻塞”的代价：一个任务卡住，整条线程上的任务全卡住
//!
//! 运行：`cargo run -p lab-ext --bin a17_blocking`
//!
//! 核心事实：async 是**协作式**调度。任务只有在遇到 `.await`（而且那个 future 返回 Pending）时才会让出线程。
//! 两个 `.await` 之间的代码是普通同步代码：
//! `std::thread::sleep`、大循环、同步文件/网络 IO、`std::sync::Mutex` 的长时间持有……
//! 都会把运行时的工作线程牢牢占住。
//!
//! 本程序用 **current_thread 运行时（只有一根线程）** 把这件事放到最大：
//! 一个“心跳”任务每 20ms 打一次点，记录相邻两次心跳的最大间隔。
//! 另一个任务用不同方式“干活”，我们看心跳被拖慢多少。
//!
//! 观察什么：
//! - [1] 用 `std::thread::sleep(200ms)` 干活：心跳间隔 >= 200ms（被卡死）；
//! - [2] 换成 `tokio::time::sleep`：心跳间隔几乎还是 20ms；
//! - [3] 必须做同步的重活：丢进 `spawn_blocking`（专用线程池），心跳恢复；
//! - [4] 纯 CPU 循环没有 await：卡；每隔一会儿 `yield_now().await` 让出：不卡；
//! - [5] `spawn_blocking` 一旦开始运行就**无法被 abort**；
//! - [6] 多线程运行时里的 `block_in_place`。
//!
//! 输出里只打印“是否被卡住”这样的布尔判断，避免因机器忙闲而抖动。
//!
//! 试着改改：
//! 1. 把 [1] 的 200ms 改成 50ms，观察卡顿时间随之变化；
//! 2. 把 `flavor = "current_thread"` 改成默认的多线程，再看 [1]：心跳任务会被调度到另一个 worker，几乎不受影响
//!    （但如果阻塞任务数量 >= worker 数量，一样会卡死——可以自己开 N 个阻塞任务试）；
//! 3. 在 [4] 里去掉 `yield_now`，观察“不让出”那一版的心跳间隔；
//! 4. 在 [6] 里把 `block_in_place` 放进 current_thread 运行时，观察 panic：
//!    `can call blocking only when running on the multi-threaded runtime`；
//! 5. 在 [3] 里把 `spawn_blocking` 换成 `tokio::spawn(async { std::thread::sleep(..) })`，
//!    观察它不起作用（线程依旧被占）。

use std::time::{Duration, Instant};
use tokio::task::{self, JoinHandle};
use tokio::time::sleep;

/// 启动一个“心跳”任务：每 20ms 记一次时间，收到停止信号后返回“相邻心跳最大间隔”。
fn start_heartbeat() -> (JoinHandle<Duration>, tokio::sync::oneshot::Sender<()>) {
    let (stop_tx, mut stop_rx) = tokio::sync::oneshot::channel::<()>();
    let h = tokio::spawn(async move {
        let mut last = Instant::now();
        let mut max_gap = Duration::ZERO;
        loop {
            tokio::select! {
                _ = &mut stop_rx => break,
                _ = sleep(Duration::from_millis(20)) => {
                    let now = Instant::now();
                    max_gap = max_gap.max(now - last);
                    last = now;
                }
            }
        }
        // 收尾：把“最后一次心跳到现在”的间隔也算上
        max_gap.max(last.elapsed())
    });
    (h, stop_tx)
}

/// 停止心跳并返回最大间隔。
async fn stop_heartbeat(
    h: JoinHandle<Duration>,
    stop: tokio::sync::oneshot::Sender<()>,
) -> Duration {
    let _ = stop.send(());
    h.await.unwrap()
}

/// 一个纯 CPU 的小“重活”：忙等 ms 毫秒，中间没有任何 await。
fn busy_for(ms: u64) {
    let end = Instant::now() + Duration::from_millis(ms);
    let mut x = 0u64;
    while Instant::now() < end {
        x = x.wrapping_add(1);
        std::hint::black_box(x);
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    // ---------- [1] 在 async 里阻塞线程 ----------
    println!("[1] 错误示范：async 任务里 std::thread::sleep(200ms)");
    let (hb, stop) = start_heartbeat();
    sleep(Duration::from_millis(5)).await; // 让心跳任务先跑起来
    let worker = tokio::spawn(async {
        std::thread::sleep(Duration::from_millis(200)); // 阻塞整个线程！
    });
    worker.await.unwrap();
    let gap = stop_heartbeat(hb, stop).await;
    println!(
        "    心跳最大间隔 >= 200ms（被卡死了）？ {}",
        gap >= Duration::from_millis(200)
    );

    // ---------- [2] 换成 tokio::time::sleep ----------
    println!("[2] 正确做法：tokio::time::sleep(200ms)");
    let (hb, stop) = start_heartbeat();
    sleep(Duration::from_millis(5)).await;
    let worker = tokio::spawn(async {
        sleep(Duration::from_millis(200)).await; // 挂起任务，让出线程
    });
    worker.await.unwrap();
    let gap = stop_heartbeat(hb, stop).await;
    println!(
        "    心跳最大间隔 < 100ms（几乎没受影响）？ {}",
        gap < Duration::from_millis(100)
    );

    // ---------- [3] spawn_blocking ----------
    println!("[3] 必须调用同步重活：spawn_blocking 把它交给专用线程池");
    let (hb, stop) = start_heartbeat();
    sleep(Duration::from_millis(5)).await;
    let t0 = Instant::now();
    let result = task::spawn_blocking(|| {
        // 这里可以随便阻塞：同步文件 IO、压缩、哈希、调用不支持 async 的老库……
        std::thread::sleep(Duration::from_millis(200));
        6 * 7
    })
    .await // 注意：spawn_blocking 返回 JoinHandle，.await 它不会阻塞 async 线程
    .unwrap();
    let gap = stop_heartbeat(hb, stop).await;
    println!(
        "    spawn_blocking 的结果 = {result}，耗时 >= 200ms：{}",
        t0.elapsed() >= Duration::from_millis(200)
    );
    println!(
        "    心跳最大间隔 < 100ms（运行时线程没被占住）？ {}",
        gap < Duration::from_millis(100)
    );

    // ---------- [4] CPU 循环 + yield_now ----------
    println!("[4] 纯 CPU 循环：没有 await 就没有让出");
    let (hb, stop) = start_heartbeat();
    sleep(Duration::from_millis(5)).await;
    let worker = tokio::spawn(async {
        busy_for(150); // 一口气算 150ms，期间别的任务一动不动
    });
    worker.await.unwrap();
    let gap = stop_heartbeat(hb, stop).await;
    println!(
        "    不让出：心跳最大间隔 >= 150ms？ {}",
        gap >= Duration::from_millis(150)
    );

    let (hb, stop) = start_heartbeat();
    sleep(Duration::from_millis(5)).await;
    let worker = tokio::spawn(async {
        for _ in 0..15 {
            busy_for(10); // 一小块 10ms 的计算
            task::yield_now().await; // 主动让出：把自己排到队尾，别的任务有机会跑
        }
    });
    worker.await.unwrap();
    let gap = stop_heartbeat(hb, stop).await;
    // 每 10ms 让出一次；心跳 20ms 的定时器到期后最迟在下一个让出点被执行
    println!(
        "    每 10ms 让出一次：心跳最大间隔 < 100ms？ {}",
        gap < Duration::from_millis(100)
    );

    // ---------- [5] spawn_blocking 无法 abort ----------
    println!("[5] spawn_blocking 一旦开始运行，abort 不起作用");
    let h = task::spawn_blocking(|| {
        std::thread::sleep(Duration::from_millis(100));
        "阻塞任务照样跑完了"
    });
    sleep(Duration::from_millis(20)).await; // 确保它已经在线程池里开始运行
    h.abort();
    println!("    abort 之后 await：{:?}", h.await);

    // ---------- [6] block_in_place（只能在多线程运行时） ----------
    println!("[6] 多线程运行时：block_in_place（在当前 worker 上阻塞，同时把别的任务迁走）");
    // 另起一个多线程运行时来演示。注意：在一个运行时的线程里再 block_on 另一个运行时会 panic，
    // 所以把它放到普通 std 线程里去做。
    let t = std::thread::spawn(|| {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let h = tokio::spawn(async {
                // block_in_place 要求在多线程运行时的 worker 线程上调用，所以包在 spawn 里
                task::block_in_place(|| {
                    std::thread::sleep(Duration::from_millis(30));
                    "block_in_place 里同步阻塞了 30ms"
                })
            });
            h.await.unwrap()
        })
    });
    println!("    {}", t.join().unwrap());

    println!("完成。");
}
