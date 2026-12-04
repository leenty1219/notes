//! # c16_atomics_ordering：内存序（Ordering）：Release / Acquire 发布、SeqCst、自旋锁
//!
//! 运行：`cargo run -p lab --bin c16_atomics_ordering`
//! 可选压力测试（尝试在 ARM 上「抓」到弱内存序的重排，耗时稍长，结果不固定）：
//! `cargo run -p lab --bin c16_atomics_ordering -- stress`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「Ordering 通俗讲」
//!
//! ## 观察什么
//! - `Relaxed`：只保证这个变量本身的原子性，不保证和别的内存操作之间的先后。
//! - `Release`（写）+ `Acquire`（读）配对：写者在 Release 之前做的所有写入，读者在 Acquire 读到那个值之后**一定看得到**。
//!   这就是「发布（publish）」：先把数据准备好，再用一个标志告诉别人「好了」。
//! - `SeqCst`：在 Acquire/Release 之上再加「所有 SeqCst 操作有一个全局统一的先后顺序」。步骤 3 的 Dekker 式试验里，
//!   SeqCst 保证「两边不可能同时看到对方还是 false」。
//! - 手写自旋锁（步骤 4）：`lock` 用 Acquire，`unlock` 用 Release，正好对应「进临界区 / 出临界区」。
//!   这里用到了 `unsafe impl Sync`，是 Send/Sync 一节的预告。
//!
//! ## 试着改改
//! 1. 步骤 2：把 `READY.store(.., Release)` 改成 `Relaxed`（同时读取也改成 Relaxed）：x86 上通常照样正确，**ARM 上不保证**，
//!    且这样写本身就是错的，只是错得不明显。用 `-- stress` 可以尝试复现。
//! 2. 步骤 4：把 SpinLock 的 `unlock` 里的 `Release` 改成 `Relaxed`：程序可能照样得到正确结果，但已违反规范（没有 happens-before）。
//! 3. 步骤 4：去掉 `unsafe impl<T: Send> Sync for SpinLock<T> {}` → 编译错误 E0277（`UnsafeCell` 不是 Sync）。
//! 4. 对比 `Mutex`：它内部做的正是类似的 Acquire / Release，另加了睡眠/唤醒（futex）。

use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::sync::Barrier;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering, fence};
use std::thread;
use std::time::Duration;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

// ───────────── 步骤 4 用的最小自旋锁 ─────────────

/// 一个最小自旋锁：只为了展示 Acquire/Release；真实项目请用 Mutex（会睡眠，不烧 CPU）
struct SpinLock<T> {
    locked: AtomicBool,
    data: UnsafeCell<T>,
}

// SAFETY: 只有成功拿到 `locked`（compare_exchange false→true）的线程才会访问 `data`，
// 因此同一时刻至多一个线程触碰 T；T 只需要能被「送到」别的线程（Send），不需要 Sync。
// Acquire/Release 保证上一个持锁者的写入对下一个持锁者可见。
unsafe impl<T: Send> Sync for SpinLock<T> {}

struct SpinGuard<'a, T> {
    lock: &'a SpinLock<T>,
}

impl<T> SpinLock<T> {
    const fn new(value: T) -> Self {
        SpinLock {
            locked: AtomicBool::new(false),
            data: UnsafeCell::new(value),
        }
    }

    fn lock(&self) -> SpinGuard<'_, T> {
        // Acquire：成功拿到锁之后，能看到前一个持锁者在 Release 之前做的所有写入
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            std::hint::spin_loop(); // 提示 CPU「我在自旋」，省电/让出超线程
        }
        SpinGuard { lock: self }
    }
}

impl<T> Deref for SpinGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: 守卫存在 ⇒ 当前线程持有锁 ⇒ 独占访问
        unsafe { &*self.lock.data.get() }
    }
}

impl<T> DerefMut for SpinGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: 同上；&mut self 保证同一个守卫不会产生两个并存的 &mut
        unsafe { &mut *self.lock.data.get() }
    }
}

impl<T> Drop for SpinGuard<'_, T> {
    fn drop(&mut self) {
        // Release：之前对数据的所有写入，对下一个 Acquire 拿到锁的线程可见
        self.lock.locked.store(false, Ordering::Release);
    }
}

// ───────────── 步骤 2 用的「发布」例子 ─────────────

static PAYLOAD_A: AtomicU64 = AtomicU64::new(0);
static PAYLOAD_B: AtomicU64 = AtomicU64::new(0);
static READY: AtomicBool = AtomicBool::new(false);

fn main() {
    step(1, "Ordering 速记（先看一眼，后面用例子体会）");
    println!("  Relaxed : 只要原子性。计数器、id 生成器、统计数字。");
    println!("  Release : 写操作用。「我之前写的东西，请对读到我这次写入的人可见」。");
    println!("  Acquire : 读操作用。「读到后，我能看见写者 Release 之前的所有写入」。");
    println!("  AcqRel  : 读-改-写（如 compare_exchange、fetch_add）同时承担两种角色。");
    println!("  SeqCst  : 最强，所有 SeqCst 操作排成全局统一顺序。拿不准时用它，代价通常很小。");

    step(2, "Release / Acquire：先备好数据，再「亮旗」");
    let consumer = thread::spawn(|| {
        // 自旋等待标志；Acquire 读到 true 之后，写者在 Release 之前的写入一定可见
        while !READY.load(Ordering::Acquire) {
            std::hint::spin_loop();
        }
        // 这两个数据读用 Relaxed 就行：可见性已经由 READY 的 Acquire 保证
        (
            PAYLOAD_A.load(Ordering::Relaxed),
            PAYLOAD_B.load(Ordering::Relaxed),
        )
    });
    thread::sleep(Duration::from_millis(30)); // 让消费者先开始自旋（让流程更直观，非必需）
    PAYLOAD_A.store(42, Ordering::Relaxed); // 先写数据
    PAYLOAD_B.store(1337, Ordering::Relaxed);
    READY.store(true, Ordering::Release); // 最后亮旗：Release 把上面两次写「打包发布」
    let (a, b) = consumer.join().unwrap();
    println!("  消费者看到: a = {a}, b = {b}（Release/Acquire 保证不会看到旧的 0）");

    step(
        3,
        "SeqCst：Dekker 式试验（两个线程各举自己的旗，再看对方的旗）",
    );
    let rounds = 3000;
    let both_zero_seqcst = dekker(rounds, Ordering::SeqCst, Ordering::SeqCst);
    println!("  SeqCst {rounds} 轮，「双方都没看到对方」的次数 = {both_zero_seqcst}（必为 0）");
    if std::env::args().any(|a| a == "stress") {
        let weak = dekker(200_000, Ordering::Release, Ordering::Acquire);
        println!("  [stress] Release/Acquire 200000 轮，「双方都没看到对方」的次数 = {weak}");
        println!(
            "  [stress] 在 ARM/x86 上都可能 > 0：Acq/Rel 不提供「全局统一顺序」，这是 SeqCst 额外买的东西"
        );
    } else {
        println!("  （想看看弱内存序会不会出现违例：加参数 `-- stress`）");
    }

    step(4, "手写自旋锁：Acquire 进、Release 出");
    static LOCK: SpinLock<u64> = SpinLock::new(0); // const fn new → 可以直接 static
    let start = Barrier::new(4);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                start.wait();
                for _ in 0..10_000 {
                    let mut g = LOCK.lock();
                    *g += 1; // 临界区：非原子的普通加法，却是安全的
                }
            });
        }
    });
    println!("  4 线程 × 10000 次，自旋锁保护下的计数 = {}", *LOCK.lock());

    step(5, "fence：独立的内存栅栏（了解即可）");
    // fence(Release) + 之后的 Relaxed store ≈ 一次 Release store；fence(Acquire) 同理。
    // 绝大多数代码不需要手写 fence；用带 Ordering 的 load/store 更清晰。
    let flag = AtomicUsize::new(0);
    fence(Ordering::SeqCst);
    flag.store(1, Ordering::Relaxed);
    fence(Ordering::SeqCst);
    println!("  fence 调用成功，flag = {}", flag.load(Ordering::Relaxed));
}

/// Dekker 式「存储缓冲」试验：
///   线程 1: x = 1; r1 = y      线程 2: y = 1; r2 = x
/// 在 SeqCst 下 (r1, r2) 不可能都是 0；更弱的内存序允许。返回两者都为 0 的次数。
/// 用 3 方 Barrier：2 个工作线程 + 当前线程负责复位和统计。
fn dekker(rounds: usize, store_order: Ordering, load_order: Ordering) -> usize {
    let x = AtomicUsize::new(0);
    let y = AtomicUsize::new(0);
    let r1 = AtomicUsize::new(usize::MAX);
    let r2 = AtomicUsize::new(usize::MAX);
    let barrier = Barrier::new(3);
    let mut both_zero = 0;
    thread::scope(|s| {
        s.spawn(|| {
            for _ in 0..rounds {
                barrier.wait(); // ① 开跑
                x.store(1, store_order);
                r1.store(y.load(load_order), Ordering::Relaxed);
                barrier.wait(); // ② 跑完
            }
        });
        s.spawn(|| {
            for _ in 0..rounds {
                barrier.wait();
                y.store(1, store_order);
                r2.store(x.load(load_order), Ordering::Relaxed);
                barrier.wait();
            }
        });
        for _ in 0..rounds {
            x.store(0, Ordering::SeqCst); // 复位（此时两个工作线程都停在 ① 之前）
            y.store(0, Ordering::SeqCst);
            barrier.wait(); // ① 放行
            barrier.wait(); // ② 等两人跑完
            if r1.load(Ordering::SeqCst) == 0 && r2.load(Ordering::SeqCst) == 0 {
                both_zero += 1;
            }
        }
    });
    both_zero
}
