//! # c16_thread_spawn_join：thread::spawn 与 JoinHandle
//!
//! 运行：`cargo run -p lab --bin c16_thread_spawn_join`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「16.1 用线程同时跑代码」
//!
//! ## 观察什么
//! - `spawn` 立刻返回一个 `JoinHandle<T>`，子线程在后台跑；`join()` 才会阻塞等它结束。
//! - `join()` 返回 `Result<T, _>`：`Ok` 里装着子线程闭包的返回值。
//! - `join` 放的位置决定了「并行」还是「串行」：spawn 之后马上 join，等于白开线程。
//! - 主线程结束 = 整个进程结束，没 join 的子线程会被直接掐掉（步骤 7）。
//!
//! ## 试着改改
//! 1. 步骤 2：把 `h1.join()` 挪到 `spawn` h2 之前（已经写在「串行」那一段了），对比两段的耗时判断。
//! 2. 步骤 3：把 `handles` 里的 `join().unwrap()` 删掉，看看结果为什么拿不到（`JoinHandle` 里才有返回值）。
//! 3. 步骤 7：把睡眠改成 `Duration::from_millis(10)`，进程退出前子线程「有机会」打印——这就是 race，输出不再稳定。
//! 4. 把 `thread::spawn(|| ...)` 里让闭包返回 `std::rc::Rc::new(1)` → 编译错误 E0277（`Rc` 不能跨线程发送）。
//! 5. 在步骤 1 的闭包里写 `let n = x;`，其中 `x` 是 main 里定义的局部变量（没有 `move`）→ 编译错误 E0373。
//!
//! 说明：本程序里有少量 `sleep` 来「制造先后顺序」。这是演示手法，生产代码不要靠 sleep 同步。

use std::thread;
use std::time::{Duration, Instant};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 假装在干活：睡一会儿。睡眠不占 CPU，所以多个线程同时睡，总耗时≈一次。
fn work(ms: u64) {
    thread::sleep(Duration::from_millis(ms));
}

fn main() {
    step(1, "spawn 立刻返回，join 才等待");
    let handle = thread::spawn(|| {
        // 先睡 30ms，保证「主线程那句话」稳定地先打印（实践中稳定，但并无理论保证）
        work(30);
        for i in 1..=3 {
            println!("  子线程: 第 {i} 步");
            work(5);
        }
        "子线程的返回值" // 闭包的最后一个表达式 = 线程的返回值，类型必须是 Send + 'static
    });
    println!("  主线程: spawn 已经返回，我不等它，先往下走");
    let ret = handle.join().unwrap();
    println!("  主线程: join 返回了 Ok({ret:?})");

    step(2, "join 的位置：串行 vs 并行");
    // 写法 A：spawn 完立刻 join，第二个线程要等第一个完全结束才启动 → 串行
    let t = Instant::now();
    let h1 = thread::spawn(|| work(100));
    h1.join().unwrap();
    let h2 = thread::spawn(|| work(100));
    h2.join().unwrap();
    let serial = t.elapsed();

    // 写法 B：先全部 spawn，再统一 join → 并行
    let t = Instant::now();
    let h1 = thread::spawn(|| work(100));
    let h2 = thread::spawn(|| work(100));
    h1.join().unwrap();
    h2.join().unwrap();
    let parallel = t.elapsed();

    // 具体毫秒数每次不同，这里只打印稳定的布尔结论
    println!(
        "  串行（spawn 后立刻 join）耗时 ≥ 200ms ? {}",
        serial >= Duration::from_millis(200)
    );
    println!("  并行（先 spawn 再 join）比串行快 ? {}", parallel < serial);

    step(3, "用 Vec<JoinHandle<T>> 收集多个线程的结果");
    let handles: Vec<thread::JoinHandle<u64>> = (1..=4u64)
        .map(|n| {
            thread::spawn(move || {
                // n 是 Copy 的整数，move 进去的是一份拷贝
                work(10 * (5 - n)); // 越小的 n 睡得越久，故意让「完成顺序」和「spawn 顺序」相反
                n * n
            })
        })
        .collect();
    // join 按 Vec 的顺序依次等，所以结果顺序 = spawn 顺序，和线程谁先跑完无关
    let results: Vec<u64> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!("  结果（按 spawn 顺序）: {results:?}");

    step(4, "官方示例：join 放在主线程循环之前 → 输出不再交错");
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("  hi number {i} from the spawned thread!");
            work(1);
        }
    });
    handle.join().unwrap(); // 先等子线程跑完
    for i in 1..=3 {
        println!("  hi number {i} from the main thread!");
        work(1);
    }

    step(5, "is_finished()：不阻塞地问一句「你结束了吗」");
    let handle = thread::spawn(|| work(60));
    println!("  刚 spawn 完, is_finished = {}", handle.is_finished());
    work(200);
    println!("  200ms 后,    is_finished = {}", handle.is_finished());
    handle.join().unwrap(); // 已结束的线程，join 立刻返回

    step(6, "线程 id 与可用并行度");
    let main_id = thread::current().id();
    let child_id = thread::spawn(|| thread::current().id()).join().unwrap();
    println!("  主线程 id = {main_id:?}, 子线程 id = {child_id:?}");
    println!("  两者不同 ? {}", main_id != child_id);
    // available_parallelism 返回 io::Result<NonZeroUsize>，是「大概能同时跑几个线程」的建议值
    match thread::available_parallelism() {
        Ok(n) => println!(
            "  available_parallelism 可用，是一个正整数: {}",
            n.get() >= 1
        ),
        Err(e) => println!("  查询失败: {e}"),
    }

    step(7, "不 join：主线程结束，子线程被一起带走");
    // 丢掉 JoinHandle 就是「分离（detach）」线程：它还在跑，但没人等它了
    thread::spawn(|| {
        work(5_000);
        println!("  （你永远看不到这一行：main 返回后进程退出，这个线程被直接终止）");
    });
    println!("  主线程: 我要退出了，不等子线程");
}
