//! # a17 · spawn / JoinHandle / JoinError / join! / try_join! / JoinSet
//!
//! 运行：`cargo run -p lab-ext --bin a17_spawn_join`
//!
//! 观察什么：
//! - `tokio::spawn` 立刻把 future 变成后台任务，返回 `JoinHandle<T>`；`.await` 它拿到 `Result<T, JoinError>`；
//! - 任务 panic 不会拖垮运行时，而是变成 `JoinError`（`is_panic()`），可以 `into_panic()` 取出 panic 载荷；
//! - `handle.abort()` 取消任务：下一次 `.await` 点任务被丢弃，`JoinError::is_cancelled()` 为真；
//! - `join!` 在“同一个任务”里并发等多个 future（不是并行）；`try_join!` 遇到第一个 `Err` 就整体提前返回；
//! - `JoinSet` = 一组任务的“集合句柄”（≈ Swift 的 TaskGroup）：按完成顺序 `join_next()`，
//!   `abort_all()` 一键取消，`drop` JoinSet 时里面的任务也会被取消。
//!
//! 试着改改：
//! 1. 去掉 `spawn` 里的 `async move` 的 `move`，让它借用外部局部变量，
//!    观察 `E0373: closure/async block may outlive the current function`；
//! 2. 把 `spawn` 的任务里加一个 `Rc<i32>`（跨 await 持有），观察 `E0277: future cannot be sent between threads safely`；
//! 3. 在 `[5]` 里把 `try_join!` 换成 `join!`，观察结果从 `Err(..)` 变成 `(Ok, Err, Ok)`，
//!    且第三个 future 会被跑完；
//! 4. 在 JoinSet 演示里去掉 `while let Some(..) = set.join_next().await`，
//!    直接让 `set` 离开作用域，观察任务被取消（它们的打印不再出现）；
//! 5. 在 `[3]` 里把 `abort()` 之前的 sleep 改成 0，观察任务可能一次都没跑到就被取消。

use std::time::Duration;
use tokio::task::{JoinError, JoinSet};
use tokio::time::sleep;

/// 离开作用域时打印一句话。放在 future 里可以“看见”future 被丢弃（取消）。
struct DropGuard(&'static str);
impl Drop for DropGuard {
    fn drop(&mut self) {
        println!("    （DropGuard '{}' 被释放）", self.0);
    }
}

async fn fetch_ok(id: u32, ms: u64) -> Result<String, String> {
    sleep(Duration::from_millis(ms)).await;
    Ok(format!("数据#{id}"))
}

async fn fetch_err(id: u32, ms: u64) -> Result<String, String> {
    sleep(Duration::from_millis(ms)).await;
    Err(format!("请求#{id} 失败"))
}

#[tokio::main]
async fn main() {
    // ---------- [1] spawn + JoinHandle ----------
    println!("[1] spawn：任务立刻在后台启动，handle.await 取结果");
    let name = String::from("世界");
    // 任务必须是 'static + Send：所以要 move 进去。
    let h = tokio::spawn(async move {
        sleep(Duration::from_millis(20)).await;
        format!("你好，{name}")
    });
    println!("    spawn 已返回（任务可能还没跑完）");
    let out: Result<String, JoinError> = h.await;
    println!("    结果：{out:?}");

    // ---------- [2] panic -> JoinError ----------
    println!("[2] 任务 panic 变成 JoinError，不会让整个程序崩溃");
    let h = tokio::spawn(async {
        sleep(Duration::from_millis(5)).await;
        if true {
            panic!("任务里出了大事");
        }
        1
    });
    match h.await {
        Ok(v) => println!("    竟然成功：{v}"),
        Err(e) if e.is_panic() => {
            // into_panic 取出 Box<dyn Any + Send>，常见载荷是 &str 或 String
            let payload = e.into_panic();
            let msg = payload
                .downcast_ref::<&str>()
                .copied()
                .unwrap_or("<非字符串载荷>");
            println!("    捕获到 panic：{msg}");
        }
        Err(e) => println!("    其他错误：{e}"),
    }

    // ---------- [3] abort ----------
    println!("[3] abort：取消任务，future 被 drop");
    let h = tokio::spawn(async {
        let _g = DropGuard("长任务里的守卫");
        loop {
            sleep(Duration::from_millis(10)).await;
        }
    });
    sleep(Duration::from_millis(35)).await;
    h.abort();
    match h.await {
        Err(e) if e.is_cancelled() => println!("    任务已取消：{e}"),
        other => println!("    意外：{other:?}"),
    }

    // ---------- [4] join!：同一个任务里并发 ----------
    println!("[4] join!：并发等多个不同类型的 future，全部完成才返回");
    let start = std::time::Instant::now();
    let (a, b, c) = tokio::join!(
        async {
            sleep(Duration::from_millis(60)).await;
            "a"
        },
        async {
            sleep(Duration::from_millis(60)).await;
            2
        },
        async {
            sleep(Duration::from_millis(60)).await;
            3.5
        },
    );
    println!(
        "    ({a}, {b}, {c})，总耗时约 60ms 而非 180ms：{}",
        start.elapsed() < Duration::from_millis(150)
    );

    // ---------- [5] try_join! ----------
    println!("[5] try_join!：遇到第一个 Err 立即返回，其余 future 被丢弃");
    let r = tokio::try_join!(fetch_ok(1, 10), fetch_err(2, 20), fetch_ok(3, 500));
    println!("    try_join 结果：{r:?}（没有等 500ms 的第三个）");
    let r = tokio::try_join!(fetch_ok(1, 10), fetch_ok(2, 20));
    println!("    全成功时得到元组：{r:?}");
    // 对比：join! 会老老实实等所有，各自带着自己的 Result
    let r = tokio::join!(fetch_ok(1, 10), fetch_err(2, 20));
    println!("    join! 的结果：{r:?}");

    // ---------- [6] JoinSet ----------
    println!("[6] JoinSet：一组任务，按完成顺序收结果");
    let mut set = JoinSet::new();
    for (id, ms) in [(1u32, 60u64), (2, 20), (3, 40)] {
        set.spawn(async move {
            sleep(Duration::from_millis(ms)).await;
            (id, ms)
        });
    }
    // join_next 返回 Option<Result<T, JoinError>>：None 表示集合已空
    while let Some(res) = set.join_next().await {
        let (id, ms) = res.expect("任务不应 panic");
        println!("    任务 {id}（睡了 {ms}ms）完成");
    }
    println!("    集合已空，len = {}", set.len());

    // ---------- [7] JoinSet::abort_all / drop ----------
    println!("[7] JoinSet::abort_all：一键取消整组任务");
    let mut set = JoinSet::new();
    for i in 0..3 {
        set.spawn(async move {
            let _g = DropGuard(["守卫-0", "守卫-1", "守卫-2"][i]);
            sleep(Duration::from_secs(10)).await;
            i
        });
    }
    sleep(Duration::from_millis(20)).await; // 让三个任务都跑起来、构造出守卫
    set.abort_all();
    let mut cancelled = 0;
    while let Some(res) = set.join_next().await {
        if let Err(e) = res
            && e.is_cancelled()
        {
            cancelled += 1;
        }
    }
    println!("    被取消的任务数：{cancelled}");

    // ---------- [8] 任务之间共享数据 ----------
    println!("[8] 多个任务写同一个计数器（Arc<Mutex<_>>，锁不跨 await）");
    let counter = std::sync::Arc::new(std::sync::Mutex::new(0u32));
    let mut set = JoinSet::new();
    for _ in 0..10 {
        let counter = counter.clone();
        set.spawn(async move {
            sleep(Duration::from_millis(5)).await;
            *counter.lock().unwrap() += 1; // 锁在这一行结束就释放，没有跨 await
        });
    }
    while set.join_next().await.is_some() {}
    println!("    最终计数 = {}", counter.lock().unwrap());

    println!("完成。");
}
