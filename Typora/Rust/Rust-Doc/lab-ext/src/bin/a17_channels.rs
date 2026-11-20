//! # a17 · tokio 的四种通道：mpsc / oneshot / broadcast / watch
//!
//! 运行：`cargo run -p lab-ext --bin a17_channels`
//!
//! 观察什么：
//! - `mpsc::channel(n)`（有界）：缓冲区满了，`send().await` 会挂起 = **背压**（backpressure）；
//! - `mpsc::unbounded_channel()`（无界）：`send` 是同步函数、永不等待，但生产快于消费时内存会涨；
//! - `oneshot`：一次性的“请求-应答”，把 `oneshot::Sender` 随请求一起发过去，对方回信；
//! - `broadcast`：一条消息所有订阅者都收到（每人一份克隆），慢的订阅者会 `Lagged`（丢旧消息）；
//! - `watch`：只保存“最新值”，适合配置/状态/关闭信号，订阅者只关心最近一次；
//! - 所有发送端 drop 之后，`recv()` 返回 `None`——这是 `while let Some(x) = rx.recv().await` 结束的原因。
//!
//! 试着改改：
//! 1. 把 [1] 的容量 2 改成 100，观察“发送被挂起”的提示不再出现；
//! 2. 去掉 [1] 中生产者任务里的 `move`，观察 E0373；
//! 3. 在 [3] 里连 `reply_tx.send` 都不调用就让它 drop，观察 `RecvError`（请求方得到 Err）；
//! 4. 把 [4] 的 broadcast 容量从 2 改成 16，观察慢订阅者不再 `Lagged`；
//! 5. 在 [5] 里把 `changed().await` 换成直接 `borrow()`，观察不等待、只读到当前值。

use std::time::Duration;
use tokio::sync::{broadcast, mpsc, oneshot, watch};
use tokio::time::sleep;

/// 请求-应答模式（Actor 风格）：请求里带着一个 oneshot::Sender 用来回信。
enum Command {
    Add {
        a: i32,
        b: i32,
        reply: oneshot::Sender<i32>,
    },
    Name {
        reply: oneshot::Sender<String>,
    },
}

// current_thread：任务只在一个线程上轮流跑，生产者/消费者的打印顺序稳定可复现
#[tokio::main(flavor = "current_thread")]
async fn main() {
    // ---------- [1] 有界 mpsc：背压 ----------
    println!("[1] 有界 mpsc（容量 2）：生产者快、消费者慢");
    let (tx, mut rx) = mpsc::channel::<u32>(2);
    let producer = tokio::spawn(async move {
        for i in 1..=6 {
            // try_send 不等待，满了立刻返回 Err(Full)：用来观察“缓冲区确实满了”
            match tx.try_send(i) {
                Ok(()) => println!("    生产者：{i} 直接放进缓冲区"),
                Err(mpsc::error::TrySendError::Full(v)) => {
                    println!("    生产者：缓冲区满，{v} 要排队（send().await 将被挂起）");
                    tx.send(v).await.unwrap(); // 一直等到消费者腾出空位
                    println!("    生产者：{v} 终于送进去了");
                }
                Err(mpsc::error::TrySendError::Closed(_)) => break,
            }
        }
        // tx 在这里 drop => 消费者在取完剩余消息后会看到 None
    });
    sleep(Duration::from_millis(50)).await; // 让生产者先把缓冲区塞满再开始消费
    while let Some(v) = rx.recv().await {
        println!("    消费者：取到 {v}");
        sleep(Duration::from_millis(20)).await; // 慢消费
    }
    producer.await.unwrap();
    println!("    通道关闭，循环结束");

    // ---------- [2] 无界 mpsc ----------
    println!("[2] 无界 mpsc：send 不是 async，可以在同步代码里用");
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    // 在普通线程（没有运行时）里也能 send —— 这是它最大的价值
    let t = std::thread::spawn(move || {
        for i in 1..=3 {
            tx.send(format!("来自线程的消息 {i}")).unwrap();
        }
    });
    t.join().unwrap();
    while let Some(m) = rx.recv().await {
        println!("    {m}");
    }

    // ---------- [3] oneshot：请求-应答 ----------
    println!("[3] oneshot：一次性应答（Actor 风格）");
    let (cmd_tx, mut cmd_rx) = mpsc::channel::<Command>(8);
    let actor = tokio::spawn(async move {
        // 这个任务独占自己的状态，别人只能通过消息和它交互 —— 不需要锁
        let name = String::from("计算 actor");
        while let Some(cmd) = cmd_rx.recv().await {
            match cmd {
                Command::Add { a, b, reply } => {
                    let _ = reply.send(a + b);
                }
                Command::Name { reply } => {
                    let _ = reply.send(name.clone());
                }
            }
        }
        println!("    actor：所有发送端都 drop 了，退出");
    });
    let (r_tx, r_rx) = oneshot::channel();
    cmd_tx
        .send(Command::Add {
            a: 20,
            b: 22,
            reply: r_tx,
        })
        .await
        .unwrap();
    println!("    20 + 22 = {}", r_rx.await.unwrap());
    let (r_tx, r_rx) = oneshot::channel();
    cmd_tx.send(Command::Name { reply: r_tx }).await.unwrap();
    println!("    actor 的名字：{}", r_rx.await.unwrap());
    // 如果对方不回信直接 drop 了 Sender：
    let (r_tx, r_rx) = oneshot::channel::<i32>();
    drop(r_tx);
    println!("    对方没回信就 drop 了：{:?}", r_rx.await);
    drop(cmd_tx);
    actor.await.unwrap();

    // ---------- [4] broadcast ----------
    println!("[4] broadcast：一发多收，容量 2，慢订阅者会 Lagged");
    let (btx, mut fast) = broadcast::channel::<u32>(2);
    let mut slow = btx.subscribe(); // 每个订阅者有自己的读取位置
    for i in 1..=4 {
        btx.send(i).unwrap(); // 返回当前订阅者数量
    }
    // fast 和 slow 都还没读，缓冲区只能装 2 条（3、4），前面的被覆盖了
    match fast.recv().await {
        Err(broadcast::error::RecvError::Lagged(n)) => {
            println!("    fast：落后了，错过 {n} 条消息")
        }
        other => println!("    fast：{other:?}"),
    }
    println!("    fast 之后读到：{:?}", fast.recv().await);
    println!("    fast 之后读到：{:?}", fast.recv().await);
    // slow 同理
    let _ = slow.recv().await; // 吃掉 Lagged
    println!("    slow 读到：{:?}", slow.recv().await);
    drop(btx);
    println!("    发送端关闭后：{:?}", fast.recv().await);

    // ---------- [5] watch：只保留最新值 ----------
    println!("[5] watch：只关心最新值（配置热更新 / 关闭信号）");
    let (wtx, mut wrx) = watch::channel(String::from("v1"));
    let watcher = tokio::spawn(async move {
        // changed() 等到“有新值”；borrow_and_update 取值并把它标记为已读
        let mut seen = Vec::new();
        while wrx.changed().await.is_ok() {
            seen.push(wrx.borrow_and_update().clone());
        }
        seen // 发送端 drop 后 changed() 返回 Err，循环结束
    });
    sleep(Duration::from_millis(20)).await;
    wtx.send("v2".into()).unwrap();
    sleep(Duration::from_millis(20)).await;
    // 连发两次，中间 watcher 没来得及读：它只会看到最后一次
    wtx.send_replace("v3".into());
    wtx.send_replace("v4".into());
    sleep(Duration::from_millis(20)).await;
    println!("    发送端侧也能读最新值：{}", *wtx.borrow());
    drop(wtx);
    println!("    watcher 依次看到：{:?}", watcher.await.unwrap());

    // ---------- [6] 对比总结 ----------
    println!("[6] 选择指南");
    println!("    多生产者 -> 单消费者，要排队/背压  ：mpsc::channel(n)");
    println!("    多生产者 -> 单消费者，同步代码发送 ：mpsc::unbounded_channel()（小心内存）");
    println!("    一次性回信                          ：oneshot");
    println!("    每个订阅者都要收到每一条            ：broadcast");
    println!("    只关心最新状态 / 关闭信号           ：watch");
    println!("完成。");
}
