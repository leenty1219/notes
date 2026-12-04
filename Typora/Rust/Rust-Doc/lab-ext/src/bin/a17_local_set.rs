//! # a17 · `!Send` 的 future：LocalSet / spawn_local，以及 Send 约束的来龙去脉
//!
//! 运行：`cargo run -p lab-ext --bin a17_local_set`
//!
//! 背景：`tokio::spawn` 要求 `Future: Send + 'static`，因为多线程运行时会把任务在 worker 之间搬来搬去。
//! 一个 future 是不是 `Send`，取决于**跨越 `.await` 存活的所有局部变量**是不是 `Send`：
//! 持有 `Rc`、`RefCell` 的引用、`std::sync::MutexGuard` 等跨过 await，future 就不是 `Send`。
//!
//! 如果你确实想用 `Rc`（单线程、无原子开销），可以用 `LocalSet`：
//! 它把任务钉在**同一个线程**上，所以允许 `!Send` 的 future。
//!
//! 观察什么：
//! - [1] `LocalSet::run_until` + `spawn_local`：任务里可以持有 `Rc<RefCell<..>>` 跨 await；
//! - [2] 一个 future 是否 `Send` 的编译期检查技巧（`fn assert_send<T: Send>(_: &T)`）；
//! - [3] 缩小作用域（在 await 前 drop 掉 `Rc`）可以让 future 重新变成 `Send`；
//! - [4] 同一个 LocalSet 里的任务是协作式交替运行的（只有一根线程）。
//!
//! 试着改改：
//! 1. 把 [1] 里的 `spawn_local` 换成 `tokio::spawn`，观察编译错误（无错误码）
//!    `future cannot be sent between threads safely`，note 里指出 `Rc<..>` 不是 `Send`；
//! 2. 把 `local.run_until(..)` 换成直接 `.await` 里调用 `spawn_local`，观察 panic：
//!    “`spawn_local` called from outside of a `task::LocalSet` or `runtime::LocalRuntime`”；
//! 3. 在 [3] 里去掉大括号作用域，观察 `assert_send(&fut)` 编译失败（同样是“cannot be sent between threads safely”）；
//! 4. 在 [4] 里把 `yield_now().await` 删掉，观察交替输出变成“一个任务先跑完再轮到下一个”。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use tokio::task::{LocalSet, yield_now};
use tokio::time::sleep;

/// 只用来在编译期断言“这个 future 是 Send”。
fn assert_send<T: Send>(_: &T) {}

/// [3] 缩小作用域：Rc 只活在 await 之前，所以整个 future 仍然是 Send。
async fn send_ok() -> usize {
    let n = {
        let rc = Rc::new(5usize);
        *rc + 1
    }; // rc 在这里就 drop 了，没有跨越下面的 await
    sleep(Duration::from_millis(1)).await;
    n
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    // ---------- [1] LocalSet + spawn_local ----------
    println!("[1] LocalSet：允许 !Send 的任务（里面用 Rc<RefCell<..>>）");
    let local = LocalSet::new();
    local
        .run_until(async {
            let shared = Rc::new(RefCell::new(Vec::<u32>::new())); // Rc 不是 Send
            let mut handles = Vec::new();
            for id in 1..=3u32 {
                let shared = shared.clone();
                // spawn_local 不要求 Send；任务只会在当前线程（LocalSet 所在线程）上运行
                handles.push(tokio::task::spawn_local(async move {
                    sleep(Duration::from_millis(10 * id as u64)).await;
                    shared.borrow_mut().push(id); // 跨越了上面的 await 仍然持有 Rc
                }));
            }
            for h in handles {
                h.await.unwrap();
            }
            println!("    共享的 Vec：{:?}", shared.borrow());
        })
        .await;

    // ---------- [2][3] 检查 Send ----------
    println!("[2] 用 assert_send 在编译期检查 future 是不是 Send");
    let fut = send_ok();
    assert_send(&fut); // 能通过编译 = 它是 Send，可以 tokio::spawn
    println!(
        "    send_ok() 的 future 是 Send：可以交给 tokio::spawn -> {}",
        tokio::spawn(fut).await.unwrap()
    );

    // ---------- [4] 同一个 LocalSet 里交替运行 ----------
    println!("[4] 同一个线程上的两个本地任务，靠 yield_now 交替");
    let local = LocalSet::new();
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    for name in ["甲", "乙"] {
        let log = log.clone();
        local.spawn_local(async move {
            for step in 1..=3 {
                log.borrow_mut().push(format!("{name}{step}"));
                yield_now().await; // 让出，另一个任务得以运行
            }
        });
    }
    local.await; // LocalSet 本身是 Future：等里面所有任务结束
    // 精确的交替顺序由 LocalSet 的内部调度决定（不保证），所以只检查两条性质：
    let log = log.borrow();
    let each_in_order = ["甲", "乙"].iter().all(|n| {
        let steps: Vec<_> = log.iter().filter(|s| s.starts_with(n)).collect();
        steps == [&format!("{n}1"), &format!("{n}2"), &format!("{n}3")]
    });
    let interleaved = *log != ["甲1", "甲2", "甲3", "乙1", "乙2", "乙3"];
    println!("    每个任务内部步骤有序：{each_in_order}；两个任务出现了交替：{interleaved}");
    println!("完成。");
}
