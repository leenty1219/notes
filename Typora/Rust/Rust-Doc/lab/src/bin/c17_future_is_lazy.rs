//! # c17_future_is_lazy：`async fn` 只是“造一个没启动的状态机”，不 poll 就什么都不会发生
//!
//! 运行：`cargo run -p lab --bin c17_future_is_lazy`
//!
//! 观察（对应输出里的 `[1]`…`[7]`）：
//! - [1] 调用 `async fn` 那一行 **不会** 执行函数体：先打印“调用之后”，再打印函数体里的内容，
//!   顺序证明了惰性（lazy）。
//! - [2] 手动 `poll`：第一次 `Pending`（函数体跑到 `.await` 暂停），第二次 `Ready`。
//!   我们用 `Waker::noop()`（空唤醒器）自己扮演“执行器”，把每一步都看得清清楚楚。
//! - [3] `size_of_val`：future 的大小 = 跨 `.await` 存活的局部变量 + 状态标记，
//!   不是“固定一个指针”。持有 64 字节数组跨过 await，future 就至少多 64 字节。
//! - [4] 丢弃（drop）一个从没被 poll 过的 future：函数体一行都不会执行，
//!   但已经被“搬进” future 里的参数会被正常析构。
//! - [5] 对比：普通函数调用是“立刻执行”的（JS 的 Promise 构造也是立刻执行的）。
//! - [6] `.await` 只能出现在 `async` 上下文里（E0728，见下方“试着改改”）。
//! - [7] 嵌套：外层 future 被 poll 时才会去 poll 内层 future，整条链都是“拉（pull）”模型。
//!
//! ## 试着改改
//! 1. 把步骤 [1] 里 `let fut = say_hello(...)` 之后那行 `println!("调用之后")` 挪到 `block_on` 之后，
//!    观察输出顺序的变化（函数体依旧只在 `block_on` 里才执行）。
//! 2. 在 `fn plain_fn()` 里随手写一个 `some_async_fn().await;`：编译错误 E0728
//!    （`await` is only allowed inside `async` functions and blocks）。
//! 3. 把 `block_on` 里的 `fut.as_mut().poll(...)` 换成 `fut.poll(...)`：编译错误 E0599
//!    （future 没被 pin 住，`poll` 需要 `Pin<&mut Self>`，这就是 Pin 存在的原因之一）。
//! 4. 在 `main` 里写一行 `say_hello("忘了 await");`（既不绑定也不 await），
//!    编译器会给出 `unused_must_use` 警告：“futures do nothing unless you `.await` or poll them”。
//! 5. 把步骤 [3] 里的数组从 `[u8; 64]` 改成 `[u8; 1024]`，观察 future 的大小随之增长。

use std::mem::size_of_val;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

// ---------------------------------------------------------------------------
// 工具 1：一个“让出一次”的 future
// ---------------------------------------------------------------------------

/// 第一次被 poll 返回 `Pending`，第二次返回 `Ready(())`。
///
/// 它是最小的“会暂停”的 future：用来制造一个真实的 `.await` 暂停点。
/// 真正的 IO / 定时器 future 也是同样的套路，只是 `Pending` 之前会把 waker 登记给某个事件源。
struct YieldOnce {
    yielded: bool,
}

impl YieldOnce {
    fn new() -> Self {
        YieldOnce { yielded: false }
    }
}

impl Future for YieldOnce {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.yielded {
            Poll::Ready(())
        } else {
            self.yielded = true;
            // 约定：返回 Pending 之前必须保证“以后会有人调用 waker.wake()”，
            // 否则真实的执行器会永远不再 poll 我们。这里没有外部事件，
            // 所以直接“自己唤醒自己”，等价于 yield_now。
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

// ---------------------------------------------------------------------------
// 工具 2：最小的 block_on（busy-loop + 空 Waker）
// ---------------------------------------------------------------------------

/// 最小 `block_on`：不停 poll 直到 `Ready`。
///
/// - `Waker::noop()` 是 Rust 1.85 稳定的“什么也不做”的唤醒器，非常适合做实验和单元测试。
///   缺点：`Pending` 之后没人会被通知，所以这个 block_on 只能配合“自己立刻唤醒”的 future 使用，
///   靠死循环重试来凑合。真正的 block_on 见 `c17_mini_executor`（用线程 park/unpark）。
/// - `pin!` 把 future 固定在当前栈帧上，得到 `Pin<&mut F>`。
fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

// ---------------------------------------------------------------------------
// 被测对象
// ---------------------------------------------------------------------------

/// 一个带“暂停点”的 async fn。注意：**调用它不会打印任何东西**。
async fn say_hello(name: &str) -> usize {
    println!("    （函数体）开始执行，name = {name}");
    YieldOnce::new().await; // 暂停点：第一次 poll 在这里返回 Pending
    println!("    （函数体）await 之后继续执行");
    name.len()
}

/// 用来观察“被丢弃时是否析构”的小守卫。
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("    Drop: {} 被析构", self.0);
    }
}

/// 参数 `guard` 会在“调用时”被搬进 future 里。
async fn takes_guard(guard: Noisy) {
    println!(
        "    （函数体）这行永远不该在 [4] 里出现，guard = {}",
        guard.0
    );
}

/// 一个普通函数：调用即执行。
fn plain_fn(name: &str) -> usize {
    println!("    （普通函数）立刻执行，name = {name}");
    name.len()
}

// 编译错误演示（取消注释即可看到 E0728）：
// fn not_async() {
//     say_hello("x").await; // error[E0728]: `await` is only allowed inside `async` functions and blocks
// }

// ---------------------------------------------------------------------------
// 会跨 await 持有数据的 async fn，用来对比 future 的大小
// ---------------------------------------------------------------------------

/// 什么都不持有：await 前后没有需要保留的局部变量。
async fn small() {
    YieldOnce::new().await;
}

/// 持有 64 字节数组跨过 await：`buf` 在 await 之后还要用，所以必须存进 future 里。
async fn holds_64() -> u8 {
    let buf = [7u8; 64];
    YieldOnce::new().await;
    buf[63]
}

/// 数组在 await 之前就用完了（块结束即析构），不需要存进 future：大小回落。
async fn drops_before_await() -> u8 {
    let x = {
        let buf = [7u8; 64];
        buf[63]
    };
    YieldOnce::new().await;
    x
}

async fn outer() -> usize {
    println!("    （outer）开始，去 await 内层 future");
    let n = say_hello("inner").await;
    println!("    （outer）内层返回 {n}");
    n * 2
}

fn main() {
    println!("===== c17_future_is_lazy =====\n");

    // -----------------------------------------------------------------------
    println!("[1] 调用 async fn 只造出 future，函数体没有运行");
    let fut = say_hello("rust");
    println!("    调用之后（如果函数体是急切执行的，上面应该已经出现“开始执行”了）");
    println!("    现在 block_on 驱动它：");
    let n = block_on(fut);
    println!("    block_on 返回 {n}\n");

    // -----------------------------------------------------------------------
    println!("[2] 手动 poll：看清每一次 Pending / Ready");
    {
        // pin! 把 future 钉在栈上；之后只能通过 Pin<&mut _> 访问它。
        let mut fut = pin!(say_hello("poll"));
        let mut cx = Context::from_waker(Waker::noop());

        println!("    第 1 次 poll：");
        let r1 = fut.as_mut().poll(&mut cx);
        println!("    -> {r1:?}（函数体跑到 .await 就停了）");

        println!("    第 2 次 poll：");
        let r2 = fut.as_mut().poll(&mut cx);
        println!("    -> {r2:?}（从暂停点接着跑，直到 return）");

        // 再 poll 一次已完成的 future 会 panic（async fn 的约定：Ready 之后不要再 poll），
        // 所以这里不演示。
    }
    println!();

    // -----------------------------------------------------------------------
    println!("[3] future 的大小 = 跨 await 存活的状态（编译器版本不同数字可能略有差异）");
    let f_small = small();
    let f_64 = holds_64();
    let f_drop = drops_before_await();
    println!(
        "    size_of_val(small())             = {} 字节",
        size_of_val(&f_small)
    );
    println!(
        "    size_of_val(holds_64())          = {} 字节（持有 [u8; 64] 跨 await）",
        size_of_val(&f_64)
    );
    println!(
        "    size_of_val(drops_before_await()) = {} 字节（数组在 await 前已析构）",
        size_of_val(&f_drop)
    );
    println!(
        "    size_of_val(say_hello(\"x\"))       = {} 字节（参数 &str 的指针+长度，加上 await 之后还要用的状态）",
        size_of_val(&say_hello("x"))
    );
    // 嵌套 future 会把内层 future 整个“内联”进外层：大小会叠加。
    println!(
        "    size_of_val(outer())             = {} 字节（内含 say_hello 的 future）",
        size_of_val(&outer())
    );
    drop((f_small, f_64, f_drop));
    println!();

    // -----------------------------------------------------------------------
    println!("[4] 丢弃一个从没被 poll 的 future：函数体不执行，但已捕获的参数会被析构");
    {
        let fut = takes_guard(Noisy("参数 guard"));
        println!("    future 已创建（guard 已被搬进 future，还没析构）");
        drop(fut);
        println!("    future 已 drop（上面应该出现了 guard 的 Drop 输出，却没有函数体输出）");
    }
    println!();

    // -----------------------------------------------------------------------
    println!("[5] 对比：普通函数调用立刻执行");
    let n = plain_fn("eager");
    println!("    返回 {n}（上面的“普通函数”那行已经先打印了）");
    // 🧠 JS 对比：
    //   const p = new Promise(resolve => { console.log("executor 立刻执行"); resolve(1); });
    //   Promise 是“急切（eager）”的：构造时回调就已经跑了；JS 的 async function 同样会同步跑到第一个 await。
    //   Rust 的 future 是“惰性（lazy）”的：没人 poll 就一行都不跑。
    //   Swift 的 async 函数调用必须写 await；`async let` / Task {} 才会立刻启动（更接近 JS）。
    //   所以 Rust 里“启动并发任务”需要显式 spawn，把 future 交给执行器。
    println!();

    // -----------------------------------------------------------------------
    println!("[6] `.await` 只能写在 async fn / async 块里（E0728）");
    println!("    普通 fn 里没法等待 future，只能像 block_on 这样自己 poll；");
    println!("    这就是为什么 main 需要 block_on 或 #[tokio::main] 这类“桥”。");
    // 在 async 块里 await 是合法的：
    let v = block_on(async {
        let a = say_hello("块里 await").await;
        a + 1
    });
    println!("    async 块的结果 = {v}\n");

    // -----------------------------------------------------------------------
    println!("[7] 嵌套 future：外层被 poll 才会去 poll 内层（整条链一起“拉”）");
    let total = block_on(outer());
    println!("    outer 返回 {total}");

    println!("\n===== 完 =====");
}
