//! # c16_thread_local：thread_local!（每个线程一份的「全局变量」）
//!
//! 运行：`cargo run -p lab --bin c16_thread_local`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「thread_local!」
//!
//! ## 观察什么
//! - `thread_local!` 声明的 static 在**每个线程里各有一份独立的值**，互不影响，所以不需要锁。
//! - 访问方式：`KEY.with(|v| ...)`；对 `Cell` / `RefCell` 有快捷方法：`set/get/take/replace`、`with_borrow/with_borrow_mut`。
//! - 值的类型**不需要是 `Send` / `Sync`**（因为它永远不会离开自己的线程），所以可以放 `Rc`、`RefCell`。
//! - 初始化是惰性的：线程第一次访问时才运行初始化表达式；`const { ... }` 写法可以跳过惰性检查，更快。
//! - 线程结束时，它的 thread-local 值会被 drop（步骤 5）。
//!
//! ## 试着改改
//! 1. 步骤 1：在主线程里把 COUNTER 设成 100，再 spawn 一个线程读，看到的是 0 还是 100？（答案：新线程拿到的是各自重新初始化的值。）
//! 2. 步骤 3：把 `with_borrow_mut` 里再调用一次 `with_borrow_mut` → 运行时 panic（`already borrowed: BorrowMutError`），因为里面是 RefCell。
//! 3. 步骤 4：把 `thread_local!` 里的 `Rc` 改成想「搬出」线程的返回值 → 编译错误 E0277（Rc 不是 Send）。
//! 4. 对比 `static COUNTER: Cell<u32> = Cell::new(0);`（不用 thread_local!）→ 编译错误 E0277（`Cell<u32>` 不是 Sync，不能放进 static）。

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::thread;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

thread_local! {
    /// 每个线程一份的计数器。`const { ... }`：初始化是编译期常量，访问时不用检查「是否已初始化」
    static COUNTER: Cell<u32> = const { Cell::new(0) };

    /// 每个线程一份的日志缓冲。非 const 初始化（String::from 需要运行时分配）→ 惰性初始化
    static LOG: RefCell<Vec<String>> = RefCell::new(vec![String::from("(线程创建时的初始行)")]);

    /// thread_local 的值可以是 !Send 的，比如 Rc
    static LOCAL_RC: Rc<RefCell<i32>> = Rc::new(RefCell::new(0));

    /// 会「说话」的 Drop，用来观察线程退出时 thread-local 的析构
    static NOISY: Noisy = const { Noisy };
}

struct Noisy;
impl Drop for Noisy {
    fn drop(&mut self) {
        println!(
            "  [drop] 线程 {:?} 的 thread_local Noisy 被销毁",
            thread::current().name()
        );
    }
}

fn bump() -> u32 {
    COUNTER.set(COUNTER.get() + 1); // Cell 的快捷方法：set / get
    COUNTER.get()
}

fn main() {
    step(1, "每个线程各有一份：互不影响");
    bump();
    bump();
    println!("  主线程 COUNTER = {}", COUNTER.get());
    let child = thread::spawn(|| {
        let at_start = COUNTER.get(); // 新线程看到的是初始值 0，而不是主线程的 2
        for _ in 0..5 {
            bump();
        }
        (at_start, COUNTER.get())
    })
    .join()
    .unwrap();
    println!("  子线程：开始时 = {}，加 5 次后 = {}", child.0, child.1);
    println!(
        "  主线程 COUNTER 仍然 = {}（没被子线程改动）",
        COUNTER.get()
    );

    step(2, "with 与 Cell 的快捷方法");
    COUNTER.with(|c| c.set(10)); // 通用写法：with(闭包)
    println!("  with 读: {}", COUNTER.with(|c| c.get()));
    println!(
        "  replace(99) 返回旧值: {}，现在 {}",
        COUNTER.replace(99),
        COUNTER.get()
    );
    println!(
        "  take() 取走并复位为 Default(0): {}，现在 {}",
        COUNTER.take(),
        COUNTER.get()
    );

    step(3, "RefCell 的 with_borrow / with_borrow_mut");
    LOG.with_borrow_mut(|log| log.push(String::from("主线程写了一行")));
    LOG.with_borrow_mut(|log| log.push(String::from("又写了一行")));
    LOG.with_borrow(|log| println!("  主线程的日志（{} 行）: {log:?}", log.len()));
    // 子线程有自己的日志
    thread::spawn(|| {
        LOG.with_borrow(|log| println!("  子线程的日志（{} 行）: {log:?}", log.len()))
    })
    .join()
    .unwrap();
    // take / replace / set 对 RefCell 也有
    let old = LOG.take();
    println!(
        "  take() 取走主线程日志，共 {} 行；现在 {} 行",
        old.len(),
        LOG.with_borrow(|l| l.len())
    );

    step(
        4,
        "多个线程各自累计，最后用返回值汇总（thread-local 本身不能跨线程读）",
    );
    let hs: Vec<_> = (0..3u32)
        .map(|id| {
            thread::spawn(move || {
                COUNTER.set(0);
                for _ in 0..1000 {
                    bump();
                }
                // 线程内的值只能在本线程读；要给别人，就复制出来作为返回值
                (id, COUNTER.get())
            })
        })
        .collect();
    let results: Vec<(u32, u32)> = hs.into_iter().map(|h| h.join().unwrap()).collect();
    println!("  各线程自己的计数（无锁、无争用）: {results:?}");

    // Rc 放在 thread_local 里是合法的
    LOCAL_RC.with(|rc| *rc.borrow_mut() += 5);
    println!(
        "  thread_local 里的 Rc<RefCell<i32>> = {}（强引用数 {}）",
        LOCAL_RC.with(|rc| *rc.borrow()),
        LOCAL_RC.with(Rc::strong_count)
    );

    step(5, "线程结束时，thread-local 值被 drop");
    thread::Builder::new()
        .name("tls-demo".into())
        .spawn(|| {
            NOISY.with(|_| println!("  [tls-demo] 第一次访问 NOISY（此刻才惰性初始化）"));
            println!("  [tls-demo] 线程函数即将返回");
        })
        .unwrap()
        .join()
        .unwrap();
    println!("  （上面 [drop] 一行出现在线程函数返回之后、join 返回之前）");
    println!(
        "  注意：主线程退出时，它的 thread-local 析构函数不保证会运行，不要在里面做必须完成的事。"
    );

    step(6, "try_with：线程正在销毁 thread-local 时用它避免 panic");
    println!(
        "  正常情况下 try_with 返回 Ok: {}",
        COUNTER.try_with(|c| c.get()).is_ok()
    );
}
