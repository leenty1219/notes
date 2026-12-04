//! # c16_thread_move_closure：线程闭包为什么几乎总要 `move`
//!
//! 运行：`cargo run -p lab --bin c16_thread_move_closure`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「16.1 使用 move 闭包」
//!
//! ## 观察什么
//! - `thread::spawn` 要求闭包是 `'static`：不能借用 main 的局部变量，因为编译器不知道线程会活多久。
//! - `move` 把用到的变量「搬进」闭包；`Copy` 类型（整数等）是拷贝，主线程还能继续用。
//! - 想在主线程继续用一份数据：先 `clone()` 再 move，或让线程把数据通过返回值「还回来」。
//! - `static` / `const` 不是局部变量，不需要被捕获，所以不用 `move` 也能用。
//! - Rust 2021+ 的「不相交字段捕获」：move 闭包只搬走它真正用到的那个字段。
//!
//! ## 试着改改
//! 1. 步骤 1：把 `move` 删掉 → 编译错误 E0373（closure may outlive the current function）。
//! 2. 步骤 1：在 spawn 之后加一行 `println!("{v:?}")` → 编译错误 E0382（borrow of moved value）。
//! 3. 步骤 4：把 `names` 的 `clone()` 去掉，直接在循环里 move `names` → E0382（moved in previous iteration of loop）。
//! 4. 步骤 6：把 `cfg.name` 换成整个 `cfg`（比如 `drop(cfg)`），看主线程后面对 `cfg.tags.len()` 的使用如何报错 E0382。
//! 5. 步骤 3：把 `let x = 5;` 改成 `let x = String::from("5");`，观察「Copy 还能用」变成「已经被 move」。

use std::sync::Arc;
use std::thread;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 全局常量/静态变量：生命周期天然是 'static，闭包不需要「捕获」它们
static GREETING: &str = "你好，来自 static";
const LIMIT: usize = 3;

struct Config {
    name: String,
    tags: Vec<String>,
}

fn main() {
    step(1, "move：把 Vec 的所有权交给子线程");
    let v = vec![1, 2, 3];
    let handle = thread::spawn(move || {
        // v 现在属于这个闭包（也就是属于这个线程）
        println!("  子线程拿到了 v = {v:?}");
    });
    // println!("{v:?}"); // ← 取消注释 → E0382：v 已经 move 走了
    handle.join().unwrap();

    step(2, "想继续用？先 clone 一份再 move");
    let v = vec![10, 20, 30];
    let v_for_thread = v.clone();
    let handle = thread::spawn(move || {
        let sum: i32 = v_for_thread.iter().sum();
        println!("  子线程算出 sum = {sum}");
    });
    handle.join().unwrap();
    println!("  主线程仍然拥有自己的 v = {v:?}");

    step(3, "Copy 类型：move 进去的是拷贝");
    let x = 5;
    let handle = thread::spawn(move || x * 2);
    println!(
        "  子线程返回 {}, 主线程的 x 仍然是 {x}",
        handle.join().unwrap()
    );

    step(4, "循环里 spawn：每个线程要一份自己的数据");
    let names = vec![String::from("alice"), String::from("bob")];
    let mut handles = Vec::new();
    for id in 0..3 {
        // 每轮循环 clone 一份给这一轮的线程；id 是 Copy，不用 clone
        let names = names.clone();
        handles.push(thread::spawn(move || {
            format!("线程 {id} 看到 {} 个名字: {names:?}", names.len())
        }));
    }
    for h in handles {
        println!("  {}", h.join().unwrap());
    }

    step(5, "把所有权「还回来」：通过返回值");
    let data = vec![3, 1, 2];
    let handle = thread::spawn(move || {
        let mut data = data; // 线程里可以随便改（拿的是所有权，不是借用）
        data.sort();
        data // 返回 = 所有权回到调用 join 的人手里
    });
    let sorted = handle.join().unwrap();
    println!("  排好序的数据回到了主线程: {sorted:?}");

    step(6, "不相交字段捕获：只搬走用到的字段");
    let cfg = Config {
        name: String::from("server"),
        tags: vec![String::from("a"), String::from("b")],
    };
    // 闭包里只用了 cfg.tags，所以 move 只搬走 cfg.tags；cfg.name 依然在主线程手里
    let handle = thread::spawn(move || cfg.tags.len());
    println!("  子线程数出 tags 有 {} 个", handle.join().unwrap());
    println!("  主线程仍可使用 cfg.name = {:?}", cfg.name);

    step(7, "static / const 不需要 move");
    // 注意：下面的闭包没有 move，也能 spawn
    let handle = thread::spawn(|| format!("{GREETING}，LIMIT = {LIMIT}"));
    println!("  {}", handle.join().unwrap());

    step(8, "多个线程共享同一份只读数据：Arc（16.3 会细讲）");
    // 想让「不止一个线程」拥有同一份数据，move 单个 Vec 不够（只能搬一次）；
    // 用 Arc 包起来，每个线程 move 进去自己的一个 Arc 句柄（clone 只加引用计数，不拷贝数据）。
    // 不要为了凑出 &'static 去 Box::leak：那是把内存永久泄漏，会掩盖所有权问题。
    let shared: Arc<[i32]> = Arc::from(vec![7, 8, 9]);
    let for_a = Arc::clone(&shared);
    let for_b = Arc::clone(&shared);
    let a = thread::spawn(move || for_a.iter().sum::<i32>());
    let b = thread::spawn(move || for_b.len());
    println!(
        "  两个线程共享同一份数据: sum = {}, len = {}",
        a.join().unwrap(),
        b.join().unwrap()
    );
    println!(
        "  线程都结束后，strong_count = {}（只剩主线程这一个）",
        Arc::strong_count(&shared)
    );
}
