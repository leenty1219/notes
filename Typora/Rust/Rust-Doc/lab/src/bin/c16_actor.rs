//! # c16_actor：共享无共享（shared-nothing）——线程拥有状态，靠消息操作它
//!
//! 运行：`cargo run -p lab --bin c16_actor`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「Actor 风格：用消息代替锁」
//!
//! ## 观察什么
//! - 一个线程独占一份状态（这里是 `HashMap`，**没有 Mutex**），别人只能给它发「命令」（枚举）。
//!   状态只有一个主人，所以天然没有数据竞争，也不会有两把锁的死锁。
//! - 请求/响应：命令里带一个 `Sender`（回信地址），actor 处理完把结果发回去。
//! - 对外包一层 `Handle`（句柄）：用方法隐藏 channel 细节，`Clone` 句柄 = `Clone` 发送端。
//! - 所有句柄都 drop 之后，actor 的 `for cmd in rx` 循环自然结束，线程退出并把最终状态通过 `join` 返回——优雅关闭。
//! - 对比 Go 的格言「不要通过共享内存来通信，而要通过通信来共享内存」，以及 Swift 的 `actor`。
//!
//! ## 试着改改
//! 1. 步骤 3：给 `Cmd` 新增一个变体（比如 `Transfer`），然后不改 `match` → 编译错误 E0004（non-exhaustive patterns）。
//! 2. 步骤 4：把 `Withdraw` 的回信 `reply.send(..)` 注释掉，调用方的 `recv()` 将永远等不到回信（卡住）——所以示例里用了 `recv_timeout`。
//! 3. 步骤 5：把 `h.shutdown()` 去掉，只靠 drop 所有句柄，看 actor 同样能停（需要所有 clone 都 drop）。
//! 4. 想想：actor 里一条命令跑很久会怎样？（后面的命令都排队等，这是 actor 模型的天然特性：邮箱 FIFO。）

use std::collections::HashMap;
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 命令协议。有的命令「发了就不管」，有的带回信地址（reply）
enum Cmd {
    Deposit {
        name: String,
        amount: i64,
    },
    Withdraw {
        name: String,
        amount: i64,
        reply: Sender<Result<i64, String>>,
    },
    Balance {
        name: String,
        reply: Sender<i64>,
    },
    Shutdown,
}

#[derive(Debug)]
enum ActorGone {
    /// actor 线程已经不在了（已关闭或已 panic）
    Gone,
}

/// 对外的句柄：Clone 它就是 clone 一个 Sender
#[derive(Clone)]
struct BankHandle {
    tx: Sender<Cmd>,
}

impl BankHandle {
    fn deposit(&self, name: &str, amount: i64) -> Result<(), ActorGone> {
        self.tx
            .send(Cmd::Deposit {
                name: name.to_string(),
                amount,
            })
            .map_err(|_| ActorGone::Gone)
    }

    fn withdraw(&self, name: &str, amount: i64) -> Result<Result<i64, String>, ActorGone> {
        let (reply, answer) = mpsc::channel();
        self.tx
            .send(Cmd::Withdraw {
                name: name.to_string(),
                amount,
                reply,
            })
            .map_err(|_| ActorGone::Gone)?;
        // 等回信也要有超时，避免 actor 异常时调用方永远卡住
        answer
            .recv_timeout(Duration::from_secs(2))
            .map_err(|_| ActorGone::Gone)
    }

    fn balance(&self, name: &str) -> Result<i64, ActorGone> {
        let (reply, answer) = mpsc::channel();
        self.tx
            .send(Cmd::Balance {
                name: name.to_string(),
                reply,
            })
            .map_err(|_| ActorGone::Gone)?;
        answer
            .recv_timeout(Duration::from_secs(2))
            .map_err(|_| ActorGone::Gone)
    }

    fn shutdown(&self) {
        let _ = self.tx.send(Cmd::Shutdown);
    }
}

/// 启动 actor：返回句柄 + 线程的 JoinHandle（join 时拿到最终状态）
fn spawn_bank() -> (BankHandle, JoinHandle<HashMap<String, i64>>) {
    let (tx, rx) = mpsc::channel::<Cmd>();
    let join = thread::Builder::new()
        .name("bank-actor".into())
        .spawn(move || {
            // 状态是线程的局部变量：普通 HashMap，没有 Arc、没有 Mutex
            let mut accounts: HashMap<String, i64> = HashMap::new();
            for cmd in rx {
                match cmd {
                    Cmd::Deposit { name, amount } => {
                        *accounts.entry(name).or_insert(0) += amount;
                    }
                    Cmd::Withdraw {
                        name,
                        amount,
                        reply,
                    } => {
                        let bal = accounts.entry(name).or_insert(0);
                        let result = if *bal >= amount {
                            *bal -= amount;
                            Ok(*bal)
                        } else {
                            Err(format!("余额不足：现有 {bal}，要取 {amount}"))
                        };
                        let _ = reply.send(result); // 调用方可能已经走了，忽略发送失败
                    }
                    Cmd::Balance { name, reply } => {
                        let _ = reply.send(accounts.get(&name).copied().unwrap_or(0));
                    }
                    Cmd::Shutdown => break, // 显式关闭：剩余未处理的命令被丢弃
                }
            }
            accounts // 线程结束时把最终状态交出去
        })
        .unwrap();
    (BankHandle { tx }, join)
}

fn main() {
    step(1, "启动 actor，发几条命令");
    let (bank, join) = spawn_bank();
    bank.deposit("alice", 100).unwrap(); // fire-and-forget：发出去就算完
    bank.deposit("bob", 50).unwrap();
    println!("  alice 余额 = {}", bank.balance("alice").unwrap()); // request/response：等回信
    println!("  取 30: {:?}", bank.withdraw("alice", 30).unwrap());
    println!("  取 500: {:?}", bank.withdraw("alice", 500).unwrap());

    step(2, "多个客户端线程并发操作：没有锁，也没有丢更新");
    let clients: Vec<_> = (0..4)
        .map(|_| {
            let bank = bank.clone(); // 每个线程一个句柄
            thread::spawn(move || {
                for _ in 0..250 {
                    bank.deposit("shared", 1).unwrap();
                }
            })
        })
        .collect();
    for c in clients {
        c.join().unwrap();
    }
    // 同一个客户端发的命令保序：这次 balance 排在前面所有 deposit 之后？不一定！
    // 但这里所有 deposit 的发送者线程都已 join，命令已全部入队，balance 一定排在它们后面。
    println!(
        "  4 个线程 × 250 次存款后 shared = {}",
        bank.balance("shared").unwrap()
    );

    step(
        3,
        "命令是枚举：新增命令时 match 必须同步更新（编译器帮你查漏）",
    );
    println!("  Cmd 目前有 Deposit / Withdraw / Balance / Shutdown 四种；加第五种而不处理 → E0004");

    step(4, "消息是有序的邮箱（FIFO）：同一个发送者的命令按顺序处理");
    bank.deposit("seq", 10).unwrap();
    let r1 = bank.withdraw("seq", 15).unwrap(); // 此时只有 10 → 失败
    bank.deposit("seq", 10).unwrap();
    let r2 = bank.withdraw("seq", 15).unwrap(); // 现在有 20 → 成功
    println!("  先存 10，取 15: {r1:?}");
    println!("  再存 10，取 15: {r2:?}");

    step(5, "优雅关闭：shutdown 后，句柄返回 Gone；join 拿回最终状态");
    bank.shutdown();
    let final_state = join.join().unwrap();
    let mut keys: Vec<_> = final_state.iter().collect();
    keys.sort();
    println!("  actor 线程退出，最终状态: {keys:?}");
    println!("  actor 关闭后再 deposit: {:?}", bank.deposit("alice", 1));
    println!("  actor 关闭后再 balance: {:?}", bank.balance("alice"));

    step(
        6,
        "另一种关闭方式：所有句柄 drop，通道关闭，actor 循环自然结束",
    );
    let (bank2, join2) = spawn_bank();
    let bank3 = bank2.clone();
    bank2.deposit("x", 1).unwrap();
    drop(bank2);
    println!(
        "  还有一个克隆体活着，actor 没停: balance = {}",
        bank3.balance("x").unwrap()
    );
    drop(bank3); // 最后一个发送端 drop → rx 迭代结束
    let state = join2.join().unwrap();
    println!("  全部 drop 后 actor 自己退出，状态 = {state:?}");
}
