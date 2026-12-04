//! # s15_time：Duration 算术、Instant（单调时钟）、SystemTime（墙上时钟）
//!
//! 运行：`cargo run -p lab --bin s15_time`
//! 观察：
//!   - `Duration` 是「秒 + 纳秒」的纯数值类型；可加减乘除、比较、求和。
//!   - 减法会 panic（负数），所以有 `checked_sub`/`saturating_sub`。
//!   - `Instant` 只能比较先后和相减，不是日历时间；本程序**不打印**具体时间值（每次都不同）。
//!   - `SystemTime` 可能倒退（NTP 调时），`duration_since` 返回 Result。
//!   - 标准库没有日历/时区：年月日要用 `chrono` 或 `time` crate。
//!
//! 试着改改：
//! 1. 把 `Duration::from_secs(1) - Duration::from_secs(2)` 取消注释：运行时 panic `overflow when subtracting durations`。
//! 2. 把 `Duration::from_secs_f64(-1.0)` 取消注释：panic（负数/NaN/溢出都 panic），`try_from_secs_f64` 返回 Err。
//! 3. 删掉 `Duration::from_millis(5)` 的 sleep，观察 `after >= before` 是否仍成立（单调时钟保证 >=，不保证 >）。
//! 4. 试 `let t: Instant = SystemTime::now();`：E0308。两种时钟不能混用。

use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn main() {
    println!("== 1. 构造 Duration ==");
    let d1 = Duration::new(5, 500_000_000); // 5 秒 + 5 亿纳秒 = 5.5 秒
    let d2 = Duration::from_secs(90);
    let d3 = Duration::from_millis(1_500);
    let d4 = Duration::from_micros(2_500_000);
    let d5 = Duration::from_nanos(1_000_000_123);
    let d6 = Duration::from_secs_f64(0.25);
    println!("{d1:?} | {d2:?} | {d3:?} | {d4:?} | {d5:?} | {d6:?}"); // Debug 自动选择单位
    println!(
        "ZERO = {:?}, MAX 秒数 = {}",
        Duration::ZERO,
        Duration::MAX.as_secs()
    );
    println!("is_zero? {} {}", Duration::ZERO.is_zero(), d6.is_zero());
    // Duration::SECOND / MILLISECOND 等常量目前仍是 unstable（duration_constants），稳定版里用 from_secs(1)。
    println!("Duration::from_secs(1) = {:?}", Duration::from_secs(1));

    println!("\n== 2. 取出各个部分（as_* 是总量，subsec_* 是余数） ==");
    let d = Duration::from_millis(3_723_456); // 1 小时 2 分 3.456 秒
    println!("as_secs        = {}", d.as_secs()); // 3723（向下取整）
    println!("as_millis      = {}", d.as_millis()); // u128
    println!("as_secs_f64    = {}", d.as_secs_f64());
    println!("as_secs_f32    = {}", d.as_secs_f32());
    println!("subsec_millis  = {}", d.subsec_millis()); // 456
    println!("subsec_nanos   = {}", d.subsec_nanos());
    let s = d.as_secs();
    println!(
        "拆成 时:分:秒.毫秒 = {:02}:{:02}:{:02}.{:03}",
        s / 3600,
        s % 3600 / 60,
        s % 60,
        d.subsec_millis()
    );

    println!("\n== 3. 算术：+ - * / ，以及 checked / saturating ==");
    println!("{:?} + {:?} = {:?}", d2, d3, d2 + d3);
    println!("{:?} * 3 = {:?}", d3, d3 * 3);
    println!("{:?} / 4 = {:?}", d2, d2 / 4);
    println!("mul_f64(0.5) = {:?}", d2.mul_f64(0.5));
    println!("div_f64(3.0) = {:?}", d2.div_f64(3.0));
    println!(
        "d2.div_duration_f64(d3) = {} (两个 Duration 相除得比例)",
        d2.div_duration_f64(d3)
    );
    println!("checked_sub(小-大) = {:?}", d3.checked_sub(d2)); // None
    println!("saturating_sub(小-大) = {:?}", d3.saturating_sub(d2)); // 0ns
    println!(
        "checked_add(MAX) = {:?}",
        Duration::MAX.checked_add(Duration::from_nanos(1))
    );
    println!("abs_diff = {:?}", d3.abs_diff(d2));
    // let boom = Duration::from_secs(1) - Duration::from_secs(2); // panic!
    // let boom = Duration::from_secs_f64(-1.0); // panic!
    println!(
        "try_from_secs_f64(-1.0) = {:?}",
        Duration::try_from_secs_f64(-1.0).is_err()
    );
    let total: Duration = [d2, d3, d6].iter().sum(); // 实现了 Sum
    println!("sum = {:?}", total);
    println!("比较：d2 > d3 ? {}，max = {:?}", d2 > d3, d2.max(d3));

    println!("\n== 4. Instant：单调时钟，只用来测间隔 ==");
    let before = Instant::now();
    thread::sleep(Duration::from_millis(5)); // 至少睡 5ms（可能更久）
    let after = Instant::now();
    println!("after >= before? {}", after >= before); // 单调：永不倒退
    println!(
        "elapsed >= 5ms? {}",
        before.elapsed() >= Duration::from_millis(5)
    );
    println!(
        "duration_since 正向 >= 5ms? {}",
        after.duration_since(before) >= Duration::from_millis(5)
    );
    println!(
        "反向 checked_duration_since = {:?}",
        before.checked_duration_since(after)
    ); // None
    println!(
        "反向 saturating_duration_since = {:?}",
        before.saturating_duration_since(after)
    );
    let deadline = before + Duration::from_secs(3600); // Instant + Duration = Instant
    println!("deadline > after? {}", deadline > after);
    println!("deadline - before = {:?}", deadline - before); // Instant - Instant = Duration

    println!("\n== 5. 超时/截止模式 ==");
    let timeout = Duration::from_millis(30);
    let start = Instant::now();
    let mut tries = 0u32;
    while start.elapsed() < timeout {
        tries += 1;
        thread::sleep(Duration::from_millis(10));
    }
    println!("在 30ms 超时内至少重试了 1 次：{}", tries >= 1);

    println!("\n== 6. SystemTime：墙上时钟（可能被调整） ==");
    let now = SystemTime::now();
    match now.duration_since(UNIX_EPOCH) {
        Ok(since) => println!(
            "距 1970 已过 > 50 年？{}",
            since.as_secs() > 50 * 365 * 24 * 3600
        ),
        Err(e) => println!("系统时钟早于 1970：{e}"),
    }
    let earlier = now - Duration::from_secs(60);
    println!(
        "earlier.duration_since(now) 是 Err? {}",
        earlier.duration_since(now).is_err()
    );
    match earlier.duration_since(now) {
        Err(e) => println!("Err 里带着差值：{:?}", e.duration()),
        Ok(_) => unreachable!(),
    }
    println!("elapsed() 是 Result：{}", earlier.elapsed().is_ok());
    println!(
        "UNIX_EPOCH + 86400s = 1970-01-02：{:?}",
        (UNIX_EPOCH + Duration::from_secs(86_400)).duration_since(UNIX_EPOCH)
    );

    println!("\n== 7. 计时小工具：包一个闭包（打印是否 >= 阈值，避免输出变化） ==");
    fn time_it<T>(f: impl FnOnce() -> T) -> (T, Duration) {
        let t = Instant::now();
        let r = f();
        (r, t.elapsed())
    }
    let (sum, took) = time_it(|| {
        thread::sleep(Duration::from_millis(2));
        (1..=100u32).sum::<u32>()
    });
    println!(
        "结果 = {sum}，耗时 >= 2ms ? {}",
        took >= Duration::from_millis(2)
    );
}
