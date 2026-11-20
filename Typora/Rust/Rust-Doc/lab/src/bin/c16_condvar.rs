//! # c16_condvar：条件变量 Condvar
//!
//! 运行：`cargo run -p lab --bin c16_condvar`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「Condvar：等待某个条件成立」
//!
//! ## 观察什么
//! - `Condvar` 总是和一个 `Mutex` 配对：Mutex 里存「状态」，Condvar 负责「状态变了，来看看」。
//! - **条件变量本身不记事**：先 `notify` 后 `wait` 的话，通知就丢了（步骤 4）。所以状态必须存在 Mutex 里。
//! - 等待要放进循环（或用 `wait_while`）：因为存在**虚假唤醒**（spurious wakeup），醒来≠条件成立。
//! - `notify_one` 唤醒一个等待者，`notify_all` 唤醒全部。
//! - `wait` 会**原子地**「解锁 + 睡眠」，被唤醒时重新加锁后才返回。
//! - 生产者/消费者队列：`Mutex<VecDeque<T>>` + `not_empty`（+ `not_full`）两个 Condvar（步骤 5）。
//!
//! ## 试着改改
//! 1. 步骤 1：把 `wait_while` 换成只调用一次 `wait`（不加循环），然后在理论上思考虚假唤醒会怎样。
//! 2. 步骤 4：把 `cvar.notify_one()` 移到 waiter 开始等待之后，观察结果（不再超时）。
//! 3. 步骤 3：把 `notify_one` 换成 `notify_all`，被放行的线程数从 1 变成全部。
//! 4. 步骤 5：把队列容量 CAP 改成 1，观察总结果不变（只是更多的阻塞）。
//! 5. 在 `wait` 之前忘了持有锁？不可能：`wait` 的参数就是 `MutexGuard`，类型系统强制你先拿锁。

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 有界阻塞队列：一把锁 + 两个条件变量
struct BoundedQueue<T> {
    state: Mutex<State<T>>,
    not_empty: Condvar, // 队列非空了 → 唤醒消费者
    not_full: Condvar,  // 队列有空位了 → 唤醒生产者
}

struct State<T> {
    items: VecDeque<T>,
    cap: usize,
    closed: bool, // 生产者全部结束的信号
}

impl<T> BoundedQueue<T> {
    fn new(cap: usize) -> Self {
        BoundedQueue {
            state: Mutex::new(State {
                items: VecDeque::new(),
                cap,
                closed: false,
            }),
            not_empty: Condvar::new(),
            not_full: Condvar::new(),
        }
    }

    fn push(&self, item: T) {
        let mut st = self.state.lock().unwrap();
        // wait_while：条件为 true 就一直睡；醒来后会重新检查（自动处理虚假唤醒）
        st = self
            .not_full
            .wait_while(st, |s| s.items.len() >= s.cap)
            .unwrap();
        st.items.push_back(item);
        self.not_empty.notify_one();
    }

    /// None 表示「队列已关闭且已取空」
    fn pop(&self) -> Option<T> {
        let mut st = self.state.lock().unwrap();
        st = self
            .not_empty
            .wait_while(st, |s| s.items.is_empty() && !s.closed)
            .unwrap();
        let item = st.items.pop_front();
        if item.is_some() {
            self.not_full.notify_one();
        }
        item
    }

    fn close(&self) {
        self.state.lock().unwrap().closed = true;
        self.not_empty.notify_all(); // 所有睡着的消费者都得醒来看看：该收工了
    }
}

fn main() {
    step(1, "最经典：等一个 bool 标志（wait_while）");
    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let pair2 = Arc::clone(&pair);
    let waiter = thread::spawn(move || {
        let (lock, cvar) = &*pair2;
        let guard = lock.lock().unwrap();
        println!("  [waiter] 开始等待 ready");
        // 等价于手写：while !*guard { guard = cvar.wait(guard).unwrap(); }
        let _guard = cvar.wait_while(guard, |ready| !*ready).unwrap();
        println!("  [waiter] 醒来，ready = true");
    });
    thread::sleep(Duration::from_millis(50)); // 让 waiter 先睡下（仅为输出顺序稳定）
    {
        let (lock, cvar) = &*pair;
        *lock.lock().unwrap() = true; // 先改状态（在锁里）
        cvar.notify_one(); // 再通知
        println!("  [main]   已设置 ready 并通知");
    }
    waiter.join().unwrap();

    step(2, "手写 while 循环版本（和 wait_while 等价）");
    let pair = Arc::new((Mutex::new(0u32), Condvar::new()));
    let p2 = Arc::clone(&pair);
    let t = thread::spawn(move || {
        let (lock, cvar) = &*p2;
        let mut n = lock.lock().unwrap();
        while *n < 3 {
            // 每次被唤醒都重新检查条件：虚假唤醒或「别的事情改了状态但条件还没满足」都安全
            n = cvar.wait(n).unwrap();
        }
        *n
    });
    for _ in 0..3 {
        thread::sleep(Duration::from_millis(10));
        *pair.0.lock().unwrap() += 1;
        pair.1.notify_all();
    }
    println!("  等到计数达到 3，看到的值 = {}", t.join().unwrap());

    step(3, "notify_one 只放行一个；notify_all 放行全部");
    let gate = Arc::new((Mutex::new(0u32), Condvar::new())); // 状态 = 可用「通行证」数量
    let passed = Arc::new(Mutex::new(0u32));
    let waiters: Vec<_> = (0..3)
        .map(|_| {
            let (gate, passed) = (Arc::clone(&gate), Arc::clone(&passed));
            thread::spawn(move || {
                let (lock, cvar) = &*gate;
                let mut tickets = cvar.wait_while(lock.lock().unwrap(), |t| *t == 0).unwrap();
                *tickets -= 1; // 领走一张通行证
                *passed.lock().unwrap() += 1;
            })
        })
        .collect();
    thread::sleep(Duration::from_millis(80)); // 三个线程都已睡下
    {
        *gate.0.lock().unwrap() = 1; // 只发一张通行证
        gate.1.notify_one();
    }
    thread::sleep(Duration::from_millis(80));
    println!(
        "  发 1 张通行证 + notify_one：通过了 {} 个线程",
        passed.lock().unwrap()
    );
    {
        *gate.0.lock().unwrap() = 2; // 再发两张，并 notify_all
        gate.1.notify_all();
    }
    for w in waiters {
        w.join().unwrap();
    }
    println!(
        "  再发 2 张 + notify_all：最终共通过 {} 个线程",
        passed.lock().unwrap()
    );

    step(4, "通知不会被记住：先 notify 后 wait 就丢了");
    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let (lock, cvar) = &*pair;
    cvar.notify_one(); // 没人在等 → 这次通知直接蒸发
    let guard = lock.lock().unwrap();
    let (guard, res) = cvar
        .wait_timeout(guard, Duration::from_millis(100))
        .unwrap();
    println!(
        "  wait_timeout 超时了吗? {}（通知早就丢了）",
        res.timed_out()
    );
    drop(guard);
    // 对比：状态存在 Mutex 里时，即使「通知在等待之前」也没问题
    *lock.lock().unwrap() = true;
    cvar.notify_one();
    let t = std::time::Instant::now();
    let guard = cvar
        .wait_while(lock.lock().unwrap(), |ready| !*ready)
        .unwrap();
    println!(
        "  状态已是 true 时 wait_while 不会睡（< 30ms 返回）? {}",
        t.elapsed() < Duration::from_millis(30)
    );
    drop(guard); // 必须先放锁：下面还要再 lock()，同一线程拿两次锁会自己等自己
    // wait_timeout_while：带超时的 wait_while（条件为 true 就继续等，等不到就超时）
    let (guard, res) = cvar
        .wait_timeout_while(lock.lock().unwrap(), Duration::from_millis(50), |ready| {
            *ready
        })
        .unwrap();
    println!(
        "  wait_timeout_while（条件永远为 true）超时 = {}",
        res.timed_out()
    );
    drop(guard);

    step(5, "生产者/消费者：有界阻塞队列（cap = 3）");
    const CAP: usize = 3;
    let q = Arc::new(BoundedQueue::new(CAP));
    let results = Arc::new(Mutex::new(Vec::new()));

    let consumers: Vec<_> = (0..2)
        .map(|_| {
            let (q, results) = (Arc::clone(&q), Arc::clone(&results));
            thread::spawn(move || {
                while let Some(item) = q.pop() {
                    thread::sleep(Duration::from_millis(2)); // 假装处理
                    results.lock().unwrap().push(item * 10);
                }
            })
        })
        .collect();
    let producers: Vec<_> = (0..2)
        .map(|p| {
            let q = Arc::clone(&q);
            thread::spawn(move || {
                for i in 0..10 {
                    q.push(p * 100 + i); // 队列满时在这里阻塞（背压）
                }
            })
        })
        .collect();
    for p in producers {
        p.join().unwrap();
    }
    q.close(); // 全部生产完才能关
    for c in consumers {
        c.join().unwrap();
    }
    let mut out = results.lock().unwrap().clone();
    out.sort();
    println!(
        "  共处理 {} 条，总和 = {}",
        out.len(),
        out.iter().sum::<i32>()
    );
    println!("  前 5 条（排序后）: {:?}", &out[..5]);
}
