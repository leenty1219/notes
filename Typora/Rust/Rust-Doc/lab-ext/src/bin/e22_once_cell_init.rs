//! # e22 · once_cell：OnceCell 只初始化一次、Lazy 静态值
//!
//! 运行：`cargo run -p lab-ext --bin e22_once_cell_init`
//!
//! 观察什么：
//! - `sync::OnceCell::get_or_init` 在多线程竞争时，初始化闭包只执行一次，所有线程拿到同一个值；
//! - `get_or_try_init` 初始化失败时返回 Err，cell 保持为空，下一次还能再试；
//! - `set` 只在空 cell 上成功，第二次返回 Err 并把传入的值还给调用方；
//! - `unsync::OnceCell` 没有同步开销，但不是 Sync，只能在单线程使用；
//! - `sync::Lazy` 把初始化推迟到第一次解引用，可以放进 `static`。
//!
//! 试着改改：
//! 1. 把第 2 步里的 `counter.fetch_add` 挪到 `get_or_init` 闭包外面，观察计数变成 8（每个线程都执行了一次）；
//! 2. 在 `get_or_try_init` 的第二次调用里仍然传入 `"abc"`，观察它再次返回 Err，cell 依然为空；
//! 3. 把 `GREETING` 的 `Lazy::new` 换成 `static` 里直接写 `format!(...)`，观察编译错误（非 const 表达式）；
//! 4. 把 `unsync::OnceCell` 的变量放进 `thread::spawn` 的闭包里，观察编译器给出的 Send/Sync 报错。

use once_cell::sync::{Lazy, OnceCell};
use once_cell::unsync::OnceCell as LocalCell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn step(title: &str) {
    println!("\n── {title} ──");
}

/// 第一次访问时才初始化；之后直接返回同一份数据。
static GREETING: Lazy<String> = Lazy::new(|| {
    println!("  (Lazy 初始化闭包执行)");
    format!("你好，{}", "lab-ext")
});

fn main() {
    step("1. get：尚未初始化时返回 None");
    let cell: OnceCell<String> = OnceCell::new();
    println!("  get() = {:?}", cell.get());

    step("2. get_or_init：8 个线程竞争，初始化只执行一次");
    let counter = AtomicUsize::new(0);
    let cell_ref = &cell;
    let counter_ref = &counter;
    let values: Vec<String> = thread::scope(|s| {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                s.spawn(move || {
                    cell_ref
                        .get_or_init(|| {
                            counter_ref.fetch_add(1, Ordering::SeqCst);
                            "配置内容".to_string()
                        })
                        .clone()
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("线程 panic"))
            .collect()
    });
    let all_same = values.iter().all(|v| v == "配置内容");
    println!("  初始化闭包执行次数 = {}", counter.load(Ordering::SeqCst));
    println!("  所有线程拿到相同内容：{all_same}");

    step("3. get_or_try_init：失败不写入，cell 保持为空");
    let retry: OnceCell<u32> = OnceCell::new();
    let r1 = retry.get_or_try_init(|| "abc".parse::<u32>()).copied();
    println!("  第一次（输入 \"abc\"）：{r1:?}");
    println!("  失败后 get() = {:?}", retry.get());
    let r2 = retry.get_or_try_init(|| "42".parse::<u32>()).copied();
    println!("  第二次（输入 \"42\"）：{r2:?}，get() = {:?}", retry.get());

    step("4. set：只在空 cell 上成功");
    let once: OnceCell<&str> = OnceCell::new();
    println!("  第一次 set(\"甲\") = {:?}", once.set("甲"));
    println!("  第二次 set(\"乙\") = {:?}", once.set("乙"));
    println!("  最终值 = {:?}", once.get());

    step("5. unsync::OnceCell：单线程、无同步开销");
    let local: LocalCell<Vec<u8>> = LocalCell::new();
    let mut calls = 0;
    let a = local.get_or_init(|| {
        calls += 1;
        vec![1, 2, 3]
    });
    println!("  第一次 get_or_init -> {a:?}");
    let b = local.get_or_init(|| {
        calls += 1;
        vec![9]
    });
    println!("  第二次 get_or_init -> {b:?}，初始化闭包调用次数 = {calls}");

    step("6. Lazy 静态值：第一次解引用时初始化");
    println!("  访问前：还没有任何 Lazy 输出");
    println!("  第一次：{}", *GREETING);
    println!("  第二次长度：{}", GREETING.len());
}
