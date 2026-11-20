//! # a17 · select!：竞速、取消、biased、cancel-unsafe 陷阱
//!
//! 运行：`cargo run -p lab-ext --bin a17_select_cancel`
//!
//! 观察什么：
//! - `select!` 同时等多个 future，第一个完成的分支胜出，**其余分支的 future 被直接 drop**；
//! - 在 Rust 里“取消一个 future”就是不再 poll 它并 drop 它，里面的 `Drop`（守卫）会立刻运行；
//! - 默认情况下多个分支同时就绪时，`select!` 随机选一个（防止饿死）；`biased;` 让它按书写顺序选；
//! - 分支前置条件 `, if cond =>` 与 `else =>` 的用法；
//! - “cancel-unsafe”：一个 async fn 在两次 `.await` 之间攒了中间状态，被 select! 取消后状态丢失；
//!   修法：把 future `pin!` 起来，在循环里用 `&mut fut` 继续它，而不是每轮重新创建；
//! - `mpsc::Receiver::recv` 是 cancel-safe 的：被取消不会丢消息。
//!
//! 试着改改：
//! 1. 把 [4] 里的 `biased;` 删掉，多运行几次，观察两个分支都可能赢（输出不稳定，这里不做断言）；
//! 2. 在 [6] 里把 `&mut fut` 改成 `read_two(&mut rx)`（每轮重新创建），观察丢消息；
//! 3. 把 [5] 里 `tokio::pin!(fut)` 删掉，直接 `&mut fut`，观察
//!    `E0277: ... cannot be unpinned`（`select!` 需要能 poll `&mut fut`，要求 Unpin）；
//! 4. 去掉 `select!` 里的 `else =>` 分支，并让所有分支的前置条件都为假，观察 select! 的 panic
//!    "all branches are disabled and there is no else branch"；
//! 5. 把 [2] 里两个 sleep 时长对调，观察谁赢、谁的守卫被释放。

use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::sleep;

struct DropGuard(&'static str);
impl Drop for DropGuard {
    fn drop(&mut self) {
        println!(
            "    （守卫 '{}' 被释放 —— 说明该 future 被取消/结束了）",
            self.0
        );
    }
}

async fn job(name: &'static str, ms: u64) -> &'static str {
    let _g = DropGuard(name);
    sleep(Duration::from_millis(ms)).await;
    name
}

/// 典型的 cancel-unsafe 函数：先收一条，再收第二条，成对返回。
/// 若在拿到第一条之后、第二条之前被取消，第一条消息就永远丢了（局部变量 `first` 随 future 一起被 drop）。
async fn read_two(rx: &mut mpsc::Receiver<u32>) -> Option<(u32, u32)> {
    let first = rx.recv().await?;
    let second = rx.recv().await?;
    Some((first, second))
}

#[tokio::main]
async fn main() {
    // ---------- [1] 最基本的 select! ----------
    println!("[1] select! 基本用法：每个分支  模式 = future => 处理代码");
    tokio::select! {
        v = sleep(Duration::from_millis(10)) => println!("    分支 A（10ms）完成：{v:?}"),
        v = sleep(Duration::from_millis(200)) => println!("    分支 B（200ms）完成：{v:?}"),
    }

    // ---------- [2] 输家被取消 ----------
    println!("[2] 输家被 drop：看守卫");
    let winner = tokio::select! {
        w = job("慢任务", 200) => w,
        w = job("快任务", 20) => w,
    };
    println!("    赢家：{winner}");

    // ---------- [3] 同时就绪：随机 vs biased ----------
    println!("[3] 两个分支同时就绪时");
    let (tx, mut rx) = mpsc::channel::<&str>(4);
    tx.send("消息").await.unwrap();
    // 默认：随机选择一个就绪分支（公平，避免第一个分支总是饿死别人）
    // 为了让输出稳定，下面这个只统计“有没有选中”，不打印具体选中谁
    let picked_any = tokio::select! {
        Some(_) = rx.recv() => true,
        _ = async {} => true,
    };
    println!("    随机选择完成（不论选谁都是 {picked_any}）");

    // ---------- [4] biased ----------
    println!("[4] biased;：按书写顺序检查，先就绪的先上，输出确定");
    for round in 1..=3 {
        tx.send("心跳").await.unwrap();
        tokio::select! {
            biased; // 必须写在最前面
            Some(m) = rx.recv() => println!("    第 {round} 轮：优先处理消息 '{m}'"),
            _ = async {} => println!("    第 {round} 轮：空闲分支（不会走到这里）"),
        }
    }

    // ---------- [5] 分支前置条件 if 与 else ----------
    println!("[5] 前置条件 `, if cond` 与 else 分支");
    let enabled = false;
    let fut = sleep(Duration::from_millis(30));
    tokio::pin!(fut); // 之后要用 &mut fut，所以先固定住
    tokio::select! {
        _ = &mut fut, if enabled => println!("    不会执行：前置条件为假，该分支被禁用"),
        else => println!("    所有分支都被禁用，走 else（不会 panic）"),
    }
    // fut 还没完成，也没被丢弃，仍然可用
    (&mut fut).await;
    println!("    fut 之后还能继续 await，因为 select! 只借用了 &mut fut");

    // ---------- [6] cancel-unsafe 陷阱 ----------
    println!("[6] cancel-unsafe：read_two 在两条消息之间被取消");
    let (tx, mut rx) = mpsc::channel::<u32>(8);
    tx.send(1).await.unwrap(); // 第一条立刻就绪
    // 第二条晚点才到
    let tx2 = tx.clone();
    tokio::spawn(async move {
        sleep(Duration::from_millis(60)).await;
        tx2.send(2).await.unwrap();
        tx2.send(3).await.unwrap();
        tx2.send(4).await.unwrap();
    });
    // 错误写法：每次 select! 都新建 read_two(...)，被 20ms 的定时器取消后，
    // 里面已经取到的 `1` 就丢了。
    tokio::select! {
        r = read_two(&mut rx) => println!("    意外拿到：{r:?}"),
        _ = sleep(Duration::from_millis(20)) => println!("    20ms 到，read_two 被取消（消息 1 随局部变量丢失）"),
    }
    // 下一次再读，看到的是 2，而不是 1：1 已经永久丢失
    let next = rx.recv().await;
    println!("    之后 recv 得到：{next:?}（期望 Some(1)，实际 Some(2)）");

    // 正确写法一：用 pin! 保存同一个 future，在循环里用 &mut 继续它
    println!("    --- 正确写法：pin! + &mut fut，不重建 future ---");
    let (tx, mut rx) = mpsc::channel::<u32>(8);
    tx.send(10).await.unwrap();
    let tx2 = tx.clone();
    tokio::spawn(async move {
        sleep(Duration::from_millis(60)).await;
        tx2.send(20).await.unwrap();
    });
    let two = read_two(&mut rx);
    tokio::pin!(two);
    let mut ticks = 0;
    let pair = loop {
        tokio::select! {
            r = &mut two => break r,
            _ = sleep(Duration::from_millis(20)) => {
                ticks += 1;
                println!("    等待中……（第 {ticks} 次超时，但 read_two 没有被取消）");
            }
        }
    };
    println!("    最终得到：{pair:?}");

    // 正确写法二：recv 本身是 cancel-safe，直接在 select! 里 recv 并自己维护状态
    println!("    --- 正确写法二：把中间状态放在 select! 外面 ---");
    let (tx, mut rx) = mpsc::channel::<u32>(8);
    tx.send(100).await.unwrap();
    let tx2 = tx.clone();
    tokio::spawn(async move {
        sleep(Duration::from_millis(50)).await;
        tx2.send(200).await.unwrap();
    });
    let mut pending_first: Option<u32> = None; // 中间状态在外面，不会随 future 被丢
    loop {
        tokio::select! {
            Some(v) = rx.recv() => {
                match pending_first.take() {
                    None => pending_first = Some(v),
                    Some(first) => {
                        println!("    配对成功：({first}, {v})");
                        break;
                    }
                }
            }
            _ = sleep(Duration::from_millis(20)) => println!("    超时一次，状态仍保留：{pending_first:?}"),
        }
    }

    // ---------- [7] 在循环里 select! 多个来源 ----------
    println!("[7] 循环 + select!：多个消息源 + 退出信号");
    let (data_tx, mut data_rx) = mpsc::channel::<u32>(4);
    let (stop_tx, mut stop_rx) = tokio::sync::oneshot::channel::<()>();
    tokio::spawn(async move {
        for i in 1..=3 {
            data_tx.send(i).await.unwrap();
            sleep(Duration::from_millis(10)).await;
        }
        drop(data_tx); // 先关闭数据通道：data_rx.recv() 将得到 None
        sleep(Duration::from_millis(30)).await;
        let _ = stop_tx.send(());
    });
    let mut data_open = true;
    loop {
        tokio::select! {
            // `if data_open`：通道关闭后禁用该分支，否则 recv() 会不停地立刻返回 None
            m = data_rx.recv(), if data_open => match m {
                Some(v) => println!("    收到数据 {v}"),
                None => {
                    println!("    数据通道关闭，禁用该分支");
                    data_open = false;
                }
            },
            // oneshot::Receiver 实现了 Future，用 &mut 才能在循环中复用
            _ = &mut stop_rx => {
                println!("    收到退出信号，结束循环");
                break;
            }
        }
    }

    println!("完成。");
}
