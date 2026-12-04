//! # c16_thread_scope：作用域线程 `thread::scope`
//!
//! 运行：`cargo run -p lab --bin c16_thread_scope`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「thread::scope」
//!
//! ## 观察什么
//! - 在 `thread::scope` 里 spawn 的线程可以直接**借用**局部变量，不需要 `move`，不需要 `Arc`。
//!   原因：scope 保证「所有子线程在 scope 返回前结束」，所以借用不会悬垂。
//! - 即使没手动 `join`，scope 结束时也会自动 join 全部线程。
//! - 可变借用也行，只要各线程借的是不相交的部分（`chunks_mut` / `split_at_mut`）。
//! - 子线程里的 panic：如果没人 join 它，scope 会在最后 panic（"a scoped thread panicked"）。
//!
//! ## 试着改改
//! 1. 步骤 1：把 `thread::scope` 换成 `thread::spawn` 并去掉 `s.`，保持不加 move → 编译错误 E0373。
//! 2. 步骤 2：让两个线程都去改同一个 `&mut` 切片（不分块）→ 编译错误 E0499（cannot borrow as mutable more than once）。
//! 3. 步骤 6：在 scope 里 `use std::rc::Rc;` 并把一个 `Rc` 借给线程 → 编译错误 E0277（`Rc` 不是 Sync/Send）。
//! 4. 步骤 3：把 `handle.join()` 去掉，数据依旧会被正确处理——因为 scope 自动 join。
//! 5. 步骤 4：把 `AssertUnwindSafe` 去掉，看看 catch_unwind 对闭包的 `UnwindSafe` 要求（可能报 E0277）。

use std::panic::{self, AssertUnwindSafe};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

fn main() {
    step(1, "scope：不 move、不 Arc，直接借用局部变量");
    let numbers = vec![1, 2, 3, 4, 5, 6];
    let label = String::from("切片");
    let (left, right) = numbers.split_at(3);
    thread::scope(|s| {
        // 闭包没有 move：它借用 left / label（不可变借用可以被多个线程同时持有）
        s.spawn(|| {
            println!(
                "  线程 A: {label}左半 {left:?} 之和 = {}",
                left.iter().sum::<i32>()
            )
        });
        s.spawn(|| {
            println!(
                "  线程 B: {label}右半 {right:?} 之和 = {}",
                right.iter().sum::<i32>()
            )
        });
        // 线程 A、B 的打印顺序不保证（谁先被调度谁先打印）
    });
    // scope 返回时，A、B 一定都结束了，所以这里 numbers 可以放心使用
    println!("  scope 结束，numbers 仍然可用: {numbers:?}");

    step(2, "可变借用：chunks_mut 把数组切成互不重叠的块");
    let mut data = vec![1, 2, 3, 4, 5, 6, 7, 8];
    thread::scope(|s| {
        for chunk in data.chunks_mut(3) {
            // chunk: &mut [i32]，各块互不相交，所以同时可变借用是合法的
            s.spawn(move || {
                for x in chunk.iter_mut() {
                    *x *= 10;
                }
            });
        }
    });
    println!("  每个线程改了自己那一块: {data:?}");

    step(3, "scope 的返回值 与 ScopedJoinHandle");
    let words = ["rust", "swift", "objective-c"];
    let total_len = thread::scope(|s| {
        let handles: Vec<_> = words.iter().map(|w| s.spawn(move || w.len())).collect();
        // scope 里的 join 同样返回 Result；闭包最后的表达式成为 scope 的返回值
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .sum::<usize>()
    });
    println!("  三个词的总长度 = {total_len}");

    step(4, "没 join 的子线程 panic → scope 结束时 panic");
    // 静音默认的 panic 打印，让输出干净（之后恢复）
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let outcome = panic::catch_unwind(AssertUnwindSafe(|| {
        thread::scope(|s| {
            s.spawn(|| panic!("子线程出事了")); // 没有保存 handle，也没 join
            s.spawn(|| thread::sleep(Duration::from_millis(20))); // 这个线程不受影响，会被等完
        });
    }));
    panic::set_hook(default_hook);
    match outcome {
        Ok(()) => println!("  没有 panic（不应该发生）"),
        Err(payload) => {
            let msg = payload
                .downcast_ref::<&str>()
                .copied()
                .unwrap_or("<非字符串 payload>");
            println!("  scope 自己 panic 了，消息: {msg:?}");
        }
    }

    step(5, "自己 join 就能拿到 Err，不会引发 scope panic");
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let joined = thread::scope(|s| {
        let h = s.spawn(|| -> i32 { panic!("我 panic") });
        h.join().is_err()
    });
    panic::set_hook(default_hook);
    println!("  join 返回 Err ? {joined}（scope 正常返回，没有再 panic）");

    step(6, "scope + Mutex：共享可变状态也不需要 Arc");
    let counter = Mutex::new(0);
    let log = Mutex::new(Vec::new());
    thread::scope(|s| {
        for id in 0..4 {
            // 闭包要「借用」counter/log，又要「拿走」id（循环变量每轮不同）。
            // 直接写 move 会把 Mutex 本身搬进第一个线程；所以先造出两个引用（引用是 Copy），再 move 这些引用：
            let counter = &counter;
            let log = &log;
            s.spawn(move || {
                for _ in 0..1000 {
                    *counter.lock().unwrap() += 1;
                }
                log.lock().unwrap().push(id);
            });
        }
    });
    // scope 之后线程都没了，Mutex 可以直接消费：into_inner
    let mut ids = log.into_inner().unwrap();
    ids.sort(); // 线程完成顺序不固定，排序后输出稳定
    println!(
        "  counter = {}, 参与的线程 id = {ids:?}",
        counter.into_inner().unwrap()
    );

    step(7, "嵌套：scope 里的线程可以继续用 scope 句柄 spawn");
    let base = 100;
    let result = thread::scope(|s| {
        s.spawn(|| {
            // s 是 &Scope，Copy，可以直接在子线程里用来再 spawn 孙线程
            let inner = s.spawn(|| base + 1);
            inner.join().unwrap() + 1
        })
        .join()
        .unwrap()
    });
    println!("  孙线程算 base+1，子线程再 +1 = {result}");
}
