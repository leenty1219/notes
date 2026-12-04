//! # a17 · tokio::time：sleep / timeout / interval / Instant
//!
//! 运行：`cargo run -p lab-ext --bin a17_timeout_interval`
//!
//! 观察什么：
//! - `sleep` 只挂起当前 future，不阻塞线程；`std::thread::sleep` 才会阻塞线程；
//! - `timeout(d, fut)` 返回 `Result<T, Elapsed>`；超时后 `fut` 被 drop（取消）；
//! - `interval` 的**第一次 `tick()` 立刻返回**，之后每隔一个周期返回一次；
//! - 如果处理一个 tick 的时间比周期还长，错过的 tick 怎么办由 `MissedTickBehavior` 决定：
//!   `Burst`（默认，连续补发）、`Delay`（推迟，重新计时）、`Skip`（跳过，对齐原网格）；
//! - 计时用的是 `tokio::time::Instant`（和 `std::time::Instant` 几乎一样，但能配合测试时钟）；
//! - 为了让输出稳定，本程序只打印“是否 >= 预期”这样的布尔值或四舍五入后的毫秒。
//!
//! 试着改改：
//! 1. 把 [3] 里的 `MissedTickBehavior::Delay` 换成 `Burst` 或 `Skip`，观察“慢处理之后”的间隔变化；
//! 2. 把 [1] 的 `tokio::time::sleep` 换成 `std::thread::sleep`，观察三个“并发”任务变成串行；
//! 3. 把 `timeout` 的时长改成 5ms，观察 `Err(Elapsed)`；再试 `Duration::ZERO`；
//! 4. 在 `interval(Duration::ZERO)` 处观察 panic：`period must be non-zero`；
//! 5. 去掉 `main` 上的 `#[tokio::main]` 但仍保留 `async fn main`，观察 E0752。

use std::time::Duration;
use tokio::time::{self, Instant, MissedTickBehavior, sleep, sleep_until, timeout, timeout_at};

/// 四舍五入到 10ms 的整数倍，避免输出因为调度抖动而变化。
fn round10(d: Duration) -> u128 {
    (d.as_millis() + 5) / 10 * 10
}

#[tokio::main]
async fn main() {
    // ---------- [1] sleep：并发地睡 ----------
    println!("[1] sleep：三个 future 并发睡 100ms，总共只用 ~100ms");
    let t0 = Instant::now();
    tokio::join!(
        sleep(Duration::from_millis(100)),
        sleep(Duration::from_millis(100)),
        sleep(Duration::from_millis(100)),
    );
    let el = t0.elapsed();
    println!(
        "    总耗时 >= 100ms 且远小于 300ms：{}",
        el >= Duration::from_millis(100) && el < Duration::from_millis(250)
    );

    // ---------- [2] timeout ----------
    println!("[2] timeout：给任何 future 加上限时");
    let r = timeout(Duration::from_millis(30), sleep(Duration::from_millis(500))).await;
    match &r {
        Ok(()) => println!("    竟然完成了"),
        Err(e) => println!("    超时：{e}"), // Elapsed 实现了 Display 与 Error
    }
    let r = timeout(Duration::from_millis(100), async {
        sleep(Duration::from_millis(10)).await;
        42
    })
    .await;
    println!("    没超时：{r:?}");
    // timeout 返回的是 Result<T, Elapsed>；如果 T 本身也是 Result，会出现“双层 Result”
    let r: Result<Result<u32, String>, _> = timeout(Duration::from_millis(100), async {
        Err::<u32, String>("业务错误".into())
    })
    .await;
    println!("    双层 Result：{r:?}（外层 = 是否超时，内层 = 业务结果）");
    // 用 ? 或 flatten 的常见写法
    let flat: Result<u32, String> = match r {
        Ok(inner) => inner,
        Err(e) => Err(format!("超时：{e}")),
    };
    println!("    摊平后：{flat:?}");

    // 绝对时刻版本：sleep_until / timeout_at
    let deadline = Instant::now() + Duration::from_millis(40);
    sleep_until(deadline).await;
    println!(
        "    sleep_until 到达，已过期 = {}",
        Instant::now() >= deadline
    );
    let r = timeout_at(
        Instant::now() + Duration::from_millis(10),
        sleep(Duration::from_secs(5)),
    )
    .await;
    println!(
        "    timeout_at：{}",
        if r.is_err() { "超时" } else { "未超时" }
    );

    // ---------- [3] interval 与 MissedTickBehavior ----------
    println!("[3] interval：第一次 tick 立刻返回");
    let mut iv = time::interval(Duration::from_millis(50));
    // tick() 返回的是“这一次 tick 的计划时刻”，而不是现在几点——
    // 用它来算偏移量，结果不受机器忙闲影响，输出才稳定。
    let mut base = None;
    for i in 0..3 {
        let scheduled = iv.tick().await;
        let base = *base.get_or_insert(scheduled);
        println!(
            "    第 {i} 次 tick，计划时刻 = 起点 + {}ms",
            (scheduled - base).as_millis()
        );
    }

    println!("    --- 慢处理 + 不同的 MissedTickBehavior（周期 20ms，处理一次花 70ms）---");
    for behavior in [
        MissedTickBehavior::Burst,
        MissedTickBehavior::Delay,
        MissedTickBehavior::Skip,
    ] {
        let mut iv = time::interval(Duration::from_millis(20));
        iv.set_missed_tick_behavior(behavior);
        let base = iv.tick().await; // 第 0 次，立刻
        // 模拟这一次处理花了 70ms（超过 3 个周期）。注意这里用 sleep，不是阻塞线程。
        sleep(Duration::from_millis(70)).await;
        // 之后连续取 3 个 tick，记录它们的“计划时刻”
        let mut offsets = Vec::new();
        for _ in 0..3 {
            let scheduled = iv.tick().await;
            offsets.push(round10(scheduled - base));
        }
        match behavior {
            // Burst：错过的 tick 一个不落，按原计划时刻 20、40、60 立刻连发补上
            MissedTickBehavior::Burst => {
                println!("    Burst：后三个 tick 的计划时刻 = {offsets:?}")
            }
            // Skip ：错过的丢掉；第 2 个 tick 对齐到原网格的下一个点 80，再之后 100
            MissedTickBehavior::Skip => println!("    Skip ：后三个 tick 的计划时刻 = {offsets:?}"),
            // Delay：第 2 个 tick 的计划时刻 = “处理完那一刻”+周期，与原网格脱钩（具体值取决于抖动，只验证性质）
            _ => println!(
                "    Delay：第 2 个 tick 计划在 >= 90ms 处（从处理完的时刻重新计时）：{}",
                (offsets[1] >= 90) && (offsets[2] >= offsets[1] + 20)
            ),
        }
    }

    // ---------- [4] interval_at 与 reset ----------
    println!("[4] interval_at：指定第一次 tick 的时刻（不再“立刻”）");
    let start = Instant::now() + Duration::from_millis(40);
    let mut iv = time::interval_at(start, Duration::from_millis(20));
    let t0 = Instant::now();
    iv.tick().await;
    println!("    第一次 tick 距现在约 {}ms", round10(t0.elapsed()));

    // ---------- [5] 常见用法：定时器 + 业务事件 ----------
    println!("[5] 常见组合：select! 同时等“周期心跳”和“业务消息”");
    let (tx, mut rx) = tokio::sync::mpsc::channel::<&str>(4);
    tokio::spawn(async move {
        sleep(Duration::from_millis(25)).await;
        tx.send("A").await.unwrap();
        sleep(Duration::from_millis(50)).await;
        tx.send("B").await.unwrap();
        // tx 在这里 drop，rx 将收到 None
    });
    let mut hb = time::interval(Duration::from_millis(40));
    hb.tick().await; // 先吃掉立刻返回的第一次
    let mut beats = 0;
    loop {
        tokio::select! {
            m = rx.recv() => match m {
                Some(m) => println!("    业务消息 {m}"),
                None => break,
            },
            _ = hb.tick() => beats += 1,
        }
    }
    println!("    通道关闭，期间至少有 1 次心跳：{}", beats >= 1);

    // ---------- [6] Instant 的算术 ----------
    println!("[6] Instant 的常用 API");
    let a = Instant::now();
    sleep(Duration::from_millis(30)).await;
    let b = Instant::now();
    println!("    b - a >= 30ms：{}", b - a >= Duration::from_millis(30));
    println!(
        "    a.elapsed() >= 30ms：{}",
        a.elapsed() >= Duration::from_millis(30)
    );
    println!(
        "    checked_duration_since（b 之后的 a）：{:?}",
        a.checked_duration_since(b)
    );
    println!(
        "    saturating_duration_since 不会 panic：{:?}",
        a.saturating_duration_since(b)
    );
    println!("完成。");
}
