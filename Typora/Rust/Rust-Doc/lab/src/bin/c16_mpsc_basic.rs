//! # c16_mpsc_basic：channel 基础（发送、接收、所有权转移）
//!
//! 运行：`cargo run -p lab --bin c16_mpsc_basic`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「16.2 消息传递」
//!
//! ## 观察什么
//! - `mpsc::channel()` 返回 `(Sender<T>, Receiver<T>)`，mpsc = multiple producer, single consumer。
//! - `send` 会把值 **move** 进通道：发送之后原变量不能再用（编译器替你防止 use-after-send）。
//! - `recv()` 阻塞等待；`try_recv()` 不阻塞；`Receiver` 本身是迭代器，`for x in rx` 直到所有发送端都 drop 才结束。
//! - 通道里可以放任何 `Send` 的东西：枚举（多种消息）、闭包（任务）、另一个 Sender（回信地址）。
//!
//! ## 试着改改
//! 1. 步骤 2：在 `tx.send(val)` 之后加 `println!("{val}")` → 编译错误 E0382（borrow of moved value）。
//! 2. 步骤 1：删掉 `thread::spawn` 里的 `move` → E0373（闭包可能比 tx 活得久）。
//! 3. 步骤 1：`let (tx, rx) = mpsc::channel();` 之后既不 send 也不标注类型 → E0282（type annotations needed）。
//! 4. 步骤 3：把 `thread::sleep` 去掉，输出内容不变（通道保序），只是不再有「一条一条冒出来」的节奏。
//! 5. 步骤 6：试着 `let rx2 = rx.clone();` → 编译错误 E0599（Receiver 没有 clone：single consumer）。

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 多种消息用枚举表达：这是通道最常见的「协议」写法
#[derive(Debug)]
enum Msg {
    Text(String),
    Number(i64),
    Quit,
}

fn main() {
    step(1, "最小例子：子线程 send，主线程 recv");
    let (tx, rx) = mpsc::channel(); // 类型由后面的 send 推断为 String
    thread::spawn(move || {
        // tx 被 move 进子线程；子线程结束时 tx 被 drop
        tx.send(String::from("hi")).unwrap();
    });
    let got = rx.recv().unwrap(); // 阻塞，直到有消息
    println!("  主线程收到: {got}");

    step(2, "所有权随消息一起转移");
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let val = String::from("我被送走了");
        tx.send(val).unwrap();
        // println!("{val}"); // ← 取消注释 → E0382：val 已经 move 进通道
    });
    println!("  收到: {}", rx.recv().unwrap());

    step(3, "发送多个值，把 rx 当迭代器");
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for s in ["one", "two", "three"] {
            tx.send(s.to_string()).unwrap();
            thread::sleep(Duration::from_millis(10)); // 制造「一条条冒出来」的节奏
        }
        // 闭包结束，tx 被 drop → 通道关闭 → 下面的 for 循环结束
    });
    for received in rx {
        println!("  Got: {received}");
    }
    println!("  循环自然结束：所有发送端都已 drop");

    step(4, "用枚举传多种消息");
    let (tx, rx): (Sender<Msg>, Receiver<Msg>) = mpsc::channel();
    let producer = thread::spawn(move || {
        tx.send(Msg::Text("你好".into())).unwrap();
        tx.send(Msg::Number(42)).unwrap();
        tx.send(Msg::Quit).unwrap();
    });
    // match 保证你处理了每一种消息（新增变体时编译器会提醒）
    loop {
        match rx.recv().unwrap() {
            Msg::Text(s) => println!("  文本: {s}"),
            Msg::Number(n) => println!("  数字: {n}"),
            Msg::Quit => {
                println!("  收到 Quit，退出循环");
                break;
            }
        }
    }
    producer.join().unwrap();

    step(5, "try_recv：不阻塞地「看一眼」");
    let (tx, rx) = mpsc::channel::<i32>(); // 没有 send 可推断类型时，用 turbofish 标注
    println!("  通道里还没东西: {:?}", rx.try_recv());
    tx.send(7).unwrap();
    println!("  发送之后:       {:?}", rx.try_recv());
    println!("  再看一次:       {:?}", rx.try_recv());

    step(6, "发送闭包：任务队列的雏形");
    // Box<dyn FnOnce() + Send>：「一个能跑一次、能跨线程的任务」
    type Job = Box<dyn FnOnce() -> String + Send>;
    let (tx, rx) = mpsc::channel::<Job>();
    let worker = thread::spawn(move || {
        // 工作线程：不断取任务来执行，直到发送端全部关闭
        for job in rx {
            println!("  worker 执行任务 -> {}", job());
        }
    });
    for i in 1..=3 {
        tx.send(Box::new(move || format!("任务 #{i} 完成")))
            .unwrap();
    }
    drop(tx); // 关闭通道，worker 的 for 循环才会结束
    worker.join().unwrap();

    step(7, "把 Sender 放进消息里：回信地址（request/response）");
    let (req_tx, req_rx) = mpsc::channel::<(i32, Sender<i32>)>();
    let server = thread::spawn(move || {
        for (n, reply) in req_rx {
            reply.send(n * n).unwrap(); // 每个请求自带一个「回信通道」
        }
    });
    for n in [3, 4, 5] {
        let (reply_tx, reply_rx) = mpsc::channel();
        req_tx.send((n, reply_tx)).unwrap();
        println!("  请求 {n} → 响应 {}", reply_rx.recv().unwrap());
    }
    drop(req_tx);
    server.join().unwrap();
}
