//! # c16_thread_park：sleep、yield_now、park / unpark
//!
//! 运行：`cargo run -p lab --bin c16_thread_park`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「sleep / yield_now / park / unpark」
//!
//! ## 观察什么
//! - `sleep`：睡「至少」这么久（不是精确值），期间不占 CPU。
//! - `yield_now`：主动让出时间片，常用在自旋等待里（但多数时候该用 Condvar / channel）。
//! - `park` / `unpark`：每个线程有一枚「令牌」（token，最多一枚，不累加）。
//!   `park()` 有令牌就消耗并立刻返回，没有就阻塞；`unpark()` 放一枚令牌。
//!   `park` **可能虚假唤醒**，所以必须配合一个条件变量/原子标志在循环里使用。
//! - 先 `unpark` 再 `park` 不会丢信号（令牌记住了）。
//!
//! ## 试着改改
//! 1. 步骤 4：把 `while !ready.load(...)` 换成 `if`，思考为什么 park 的唤醒不能当作「条件满足」。
//! 2. 步骤 5：连续调用三次 `unpark` 再 `park_timeout` 两次：第二次会等满超时（令牌不累加）。
//! 3. 步骤 3：删掉 `thread::yield_now()` 看自旋仍然能结束（只是更费 CPU），再试把原子标志的 `Ordering` 改成 `Ordering::Relaxed`。
//! 4. 把 `Arc<AtomicBool>` 换成普通的 `bool` 并在两个线程里读写 → 编译错误 E0373 / E0594 / E0502 之类（共享可变数据要原子或锁）。

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

fn main() {
    step(1, "available_parallelism：建议开几个工作线程");
    let n = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    // 数字因机器而异，只打印稳定的结论
    println!("  拿到的并行度 ≥ 1 ? {}", n >= 1);
    println!("  （常见用法：线程池大小 = available_parallelism；CPU 密集任务别开得比核数多太多）");

    step(2, "sleep：至少睡这么久");
    let t = Instant::now();
    thread::sleep(Duration::from_millis(50));
    println!(
        "  睡了 ≥ 50ms ? {}",
        t.elapsed() >= Duration::from_millis(50)
    );

    step(3, "yield_now：自旋等待时让出 CPU");
    let flag = Arc::new(AtomicBool::new(false));
    let flag2 = Arc::clone(&flag);
    let setter = thread::spawn(move || {
        thread::sleep(Duration::from_millis(30));
        flag2.store(true, Ordering::Release);
    });
    let mut spins = 0u64;
    while !flag.load(Ordering::Acquire) {
        spins += 1;
        thread::yield_now(); // 提示调度器「我暂时没事干，先让别人跑」
    }
    println!("  自旋结束，空转过次数 > 0 ? {}", spins > 0);
    setter.join().unwrap();

    step(4, "park / unpark：线程挂起，等别人叫醒");
    let ready = Arc::new(AtomicBool::new(false));
    let ready2 = Arc::clone(&ready);
    let waiter = thread::spawn(move || {
        println!("  [waiter] 准备 park");
        // 必须写成循环：park 可能无缘无故醒来（spurious wakeup），醒来后要重新检查条件
        while !ready2.load(Ordering::Acquire) {
            thread::park();
        }
        println!("  [waiter] 条件满足，继续干活");
    });
    thread::sleep(Duration::from_millis(50)); // 让 waiter 先走到 park（只为让输出顺序稳定）
    println!("  [main]   设置条件并 unpark");
    ready.store(true, Ordering::Release); // 先设条件
    waiter.thread().unpark(); // 再叫醒：即使 waiter 还没 park，令牌也会保留
    waiter.join().unwrap();

    step(5, "令牌：最多一枚，不累加");
    let me = thread::current();
    me.unpark(); // 给自己放一枚令牌
    let t = Instant::now();
    thread::park(); // 有令牌 → 立刻返回
    println!(
        "  有令牌时 park 几乎立刻返回（< 30ms）? {}",
        t.elapsed() < Duration::from_millis(30)
    );

    me.unpark();
    me.unpark();
    me.unpark(); // 放三次，令牌依然只有一枚
    thread::park_timeout(Duration::from_millis(50)); // 吃掉那一枚，立刻返回
    let t = Instant::now();
    thread::park_timeout(Duration::from_millis(50)); // 没令牌了，等满超时
    println!(
        "  第二次 park_timeout 等满了 50ms ? {}",
        t.elapsed() >= Duration::from_millis(45)
    );
}
