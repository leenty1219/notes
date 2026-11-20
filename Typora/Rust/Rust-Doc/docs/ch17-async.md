# 第 17 章 · 异步编程：async / await、Future、Stream

> 对应官方：[The Rust Programming Language · Chapter 17: Fundamentals of Asynchronous Programming](https://doc.rust-lang.org/book/ch17-00-async-await.html)（含 17.1 ~ 17.6）
>
> 配套演示（`lab-ext`，需要 tokio / futures）：
> - `cargo run -p lab-ext --bin a17_hello_runtime`：`#[tokio::main]` 展开成什么、`current_thread` 与 `multi_thread`
> - `cargo run -p lab-ext --bin a17_trpl_equiv`：官方书里的 `trpl` 全家桶用 tokio / futures 手写一遍
> - `cargo run -p lab-ext --bin a17_spawn_join`：`spawn` / `JoinHandle` / `JoinError` / `abort` / `join!` / `try_join!` / `JoinSet`
> - `cargo run -p lab-ext --bin a17_select_cancel`：`select!`、取消、`biased`、cancel-unsafe 陷阱
> - `cargo run -p lab-ext --bin a17_timeout_interval`：`sleep` / `timeout` / `interval` / `Instant`
> - `cargo run -p lab-ext --bin a17_channels`：`mpsc` / `oneshot` / `broadcast` / `watch`
> - `cargo run -p lab-ext --bin a17_mutex`：`std::sync::Mutex` vs `tokio::sync::Mutex`、`RwLock`、`Semaphore`、`Notify`
> - `cargo run -p lab-ext --bin a17_blocking`：在 async 里阻塞线程的代价、`spawn_blocking`、`yield_now`
> - `cargo run -p lab-ext --bin a17_streams`：`Stream` / `StreamExt` / `buffer_unordered` / `FuturesUnordered`
> - `cargo run -p lab-ext --bin a17_shutdown`：优雅停机（取消令牌 + `JoinSet` 排空 + 超时兜底）
> - `cargo run -p lab-ext --bin a17_echo_tcp`：回环 TCP 回声服务器 + 客户端（同进程，自己结束）
> - `cargo run -p lab-ext --bin a17_fs`：`tokio::fs`
> - `cargo run -p lab-ext --bin a17_async_recursion_box`：async 递归与 `Box::pin`
> - `cargo run -p lab-ext --bin a17_threads_vs_async`：1000 个线程 vs 1000 个任务
> - `cargo run -p lab-ext --bin a17_bridge_threads`：线程与 async 的桥接
> - `cargo run -p lab-ext --bin a17_local_set`：`!Send` 的 future 与 `LocalSet`
> - `cargo run -p lab-ext --bin a17_p_crawler_sim`：**旗舰**，模拟并发抓取器
>
> 配套演示（`lab`，纯标准库，看清 async 的内部）：
> - `cargo run -p lab --bin c17_future_is_lazy`：async fn 是惰性的，手动 `poll`
> - `cargo run -p lab --bin c17_state_machine`：async fn = 状态机
> - `cargo run -p lab --bin c17_mini_executor`：**旗舰**，手写 `block_on` + 任务队列 + `Waker` + 定时器
> - `cargo run -p lab --bin c17_manual_join_select`：手写 `join` / `select` / `timeout`
> - `cargo run -p lab --bin c17_pin_unpin`：`Pin` / `Unpin` / `pin!` / `Box::pin`
> - `cargo run -p lab --bin c17_async_traits`：async 块 / async 闭包 / trait 里的 async fn
> - `cargo run -p lab --bin c17_stream_trait`：手写 `Stream` 与适配器
>
> 难度：进阶～高级　阅读时间：约 3 小时（含运行演示）。第一遍可以只读 17.0~17.4，17.5 再回头看。

这一章是 Rust 里**最容易“看懂了但写不出来”**的一章。原因不是语法难（`async` / `.await` 就两个关键字），而是它背后有一整套你在 Swift / JS 里不用关心的东西：谁来驱动 future？谁来叫醒它？为什么 `main` 不能是 `async`？为什么有时候要 `Box::pin`？

我们的策略：先用 tokio 把东西跑起来（17.1~17.4），再掀开盖子看 `Future`、`Pin`、`Waker`（17.5），最后看它和线程怎么配合（17.6）。每个概念都有一个能跑的小程序。

## 本章你会学到

- 并发（concurrency）和并行（parallelism）到底差在哪，以及为什么 I/O 密集的活适合 async；
- `async fn` / `async {}` / `.await` 的真实含义：**造一个惰性的状态机**，不 poll 就不动；
- 为什么 `main` 不能是 `async`，`#[tokio::main]` 到底展开成了什么；
- 官方书里的 `trpl` 是什么：它是 tokio + futures 的一层薄包装，本章给出逐个函数的“真身”；
- `spawn` / `JoinHandle` / `JoinSet`：任务（task）是什么；`join!` / `try_join!` / `select!` 的区别；
- 四种异步通道：`mpsc`（有界 / 无界）、`oneshot`、`broadcast`、`watch`；
- 协作式调度：`yield_now`、饥饿、在 async 里阻塞线程的后果、`spawn_blocking`；
- 取消（cancellation）= 把 future drop 掉；cancel-safe 与 cancel-unsafe；`timeout`；
- 流（Stream）：`StreamExt`、`buffer_unordered`、`FuturesUnordered`、通道转流；
- `Future` trait、`Poll`、`Context`、`Waker`；`Pin` 与 `Unpin`；`pin!`、`Box::pin`；
- async 闭包（1.85 稳定）、trait 里的 `async fn`（1.75 稳定）以及 `Send` 的坑；
- async 递归必须 `Box::pin`（E0733）；
- `std::sync::Mutex` 与 `tokio::sync::Mutex` 何时用哪个；守卫跨 `.await` 的错误；
- 线程 vs 任务怎么选、怎么组合；优雅停机；一个完整的并发抓取器是怎么拼起来的。

---

## 17.0 异步编程基础：并行与并发

> 对应官方：*Fundamentals of Asynchronous Programming*、*Parallelism and Concurrency*

### 为什么要有 async

先看两个场景，它们的“慢”完全不是一回事：

| | 导出一个大视频 | 下载一个大视频 |
|---|---|---|
| 瓶颈 | CPU / GPU 在拼命算 | CPU 基本闲着，**在等网络** |
| 叫法 | **CPU 密集型**（CPU-bound / compute-bound） | **I/O 密集型**（I/O-bound） |
| 想快怎么办 | 多用几个核（并行） | 等的时候去干别的（并发） |
| Rust 里的首选 | 线程、`rayon` | async（或线程） |

操作系统会在**整个进程**的层面帮你做切换：你的程序在等网络，OS 就把 CPU 让给别的程序。但 OS 看不到程序内部：比如“同时下载 1000 个文件”，你的程序里这 1000 个等待，OS 并不知道可以怎么交错。

最直接的办法是一个文件一个线程。可 1000 个线程各有自己的栈、各占一份内核资源，代价会很快变得可观（[`a17_threads_vs_async`](../lab-ext/src/bin/a17_threads_vs_async.rs) 实测：同样各等 100ms，1000 个线程的额外开销约 18ms，1000 个 tokio 任务约 9ms，数字因机器而异；10 万个任务同时等待也能在 5 秒内跑完，10 万个线程则通常会先撞上系统的线程数上限，demo 没有实际开这么多线程）。

async 的想法是：**把“等待”变成一个能暂停、能恢复的值（future）**，由一个叫运行时（runtime）的库在少数几个线程上调度成千上万个这样的值。

### 并发 vs 并行

- **并发**（concurrency）：一个人同时挂着好几件事，在它们之间**切换**。任一瞬间只有一件事在被推进。
- **并行**（parallelism）：好几个人**同时**各干各的。任一瞬间有多件事在被推进。

一个核的 CPU 也能并发（切换）；多核才能并行。async 本质上是**并发**的工具；tokio 的多线程运行时会顺带用多个线程，因此也能并行，但这是运行时的“附赠”，不是 `async` 关键字本身的功能。

```text
并发（一个厨师，两个灶）：  A1 B1 A2 B2 A3 B3     ← 交替推进
并行（两个厨师两个灶）：    A1 A2 A3
                            B1 B2 B3             ← 同时推进
```

> 🧠 对比：Swift 的 `async/await` + `Task` 也是并发模型（由 Swift Concurrency 运行时调度到协作线程池）；JS 是**单线程并发**（事件循环）；Go 的 goroutine 由 runtime 自动调度，你不会“看见” `await`，但本质也是并发 + 并行；Python 的 `asyncio` 是单线程并发（GIL 之下）。Rust 和 Swift 一样有显式的 `await` 标记点，和 Go 不同。

> 🔍 想不起名字时：协作式多任务（cooperative multitasking）、事件循环（event loop）、绿色线程（green thread，Rust 早期有，1.0 之前移除了）、协程（coroutine，async 块在编译器内部就叫 coroutine）、反应器 / 执行器（reactor / executor）。

### Rust 的 async 有一个“反常识”的设计：没有内置运行时

大部分语言（JS、C#、Swift、Go、Python）把运行时打包在语言里。Rust 的标准库只提供：

- `async` / `.await` 语法；
- `Future` trait、`Poll`、`Context`、`Waker`、`Pin`（在 `std::future` / `std::task` / `std::pin`）。

**谁来驱动 future，标准库一概不管。** 这需要一个第三方 crate 提供运行时。理由是 Rust 要同时覆盖“64 核服务器的 Web 服务”和“只有 16KB 内存、没有堆、没有 OS 的单片机”，这两种场景需要的调度器完全不同；写进标准库就必然偏袒一边。

| 运行时 | 特点 | 适合 |
|---|---|---|
| [tokio](https://tokio.rs) | 事实标准；多线程工作窃取；生态最大（hyper / axum / tonic / reqwest / sqlx） | 网络服务、绝大多数项目 |
| [smol](https://github.com/smol-rs/smol) | 小而简单，可以和 tokio 并存；由一组小 crate 组成 | 想要轻量、想读得懂的运行时 |
| async-std | 曾经想做“async 版标准库”；**已停止维护，官方推荐迁移到 smol** | 老项目 |
| [embassy](https://embassy.dev) | 面向嵌入式（`no_std`、无堆、静态分配任务） | 单片机 |
| glommio / monoio / tokio-uring | 基于 io_uring / thread-per-core | 极致 I/O 性能（Linux） |

> 💡 小知识：因为 `Future` 在标准库里，不同运行时的 future 可以互相 `.await`——但**定时器、网络、文件**这类“和运行时的 I/O 驱动绑定”的 future 不能跨运行时用（比如在没有 tokio 的 smol 里 `.await` 一个 `tokio::time::sleep` 会 panic，提示没有运行时）。
>
> 🛠️ 社区实践：写**库**时，尽量只依赖 `std::future::Future` 和 `futures` 的 trait（`AsyncRead` / `Stream`），把“和哪个运行时配合”的决定留给使用者；写**应用**时直接选 tokio，不要纠结。

---

## 17.1 Future 与 async 语法

> 对应官方：*Futures and the Async Syntax*

### Future：一个“现在可能还没好，将来会好”的值

官方的定义：future 是一个**现在可能还没就绪、但将来某一刻会就绪**的值。其他语言里叫 Promise / Task / Deferred / Awaitable。Rust 里它是一个 trait：

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

// 这是标准库 Future 的真实形状，这里换个名字照抄一份，方便你对照
trait MyFuture {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}

fn main() {}
```

细节留到 [17.5](#175-深入-async-的-trait)。这里先记住最重要的一句话：

> **Rust 的 future 是惰性的（lazy）。** 创建它不会执行任何代码，只有被 `.await` 或被运行时 `poll` 时才会往前走。

这和 JavaScript 的 Promise **正好相反**：`new Promise(executor)` / 调用 `async function` 的瞬间，函数体就**立刻开始执行**了（直到第一个 `await`）。Rust 里调用 `async fn` 只是“造出一个没启动的状态机”。

```rust
async fn say_hello() {
    println!("函数体开始执行");
}

fn main() {
    let _fut = say_hello(); // 什么都不会打印！_fut 只是一个没启动的状态机
    println!("say_hello() 已经被调用了，但函数体还没执行");
}
// 输出:
// say_hello() 已经被调用了，但函数体还没执行
```

编译器甚至会提醒你：

```rust
async fn work() -> u32 { 1 }

async fn run() {
    work(); // 忘了 .await
}

fn main() {
    let _ = run();
}
```

```text
warning: unused implementer of `Future` that must be used
 --> unused_future.rs:4:5
  |
4 |     work();
  |     ^^^^^^
  |
  = note: futures do nothing unless you `.await` or poll them
  = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
```

> 🧠 对比：和迭代器一样！`iter.map(...)` 不 `next()` 也什么都不做（第 13 章）。JS 的 Promise 是**急切**（eager）的，C# 的 `Task` 也是“热任务”（调用就已经开始跑）。Swift 的 `async` 函数调用本身也是立即执行的（你写 `await f()` 才会启动，但不会得到一个“没启动的值”）；想得到一个已经在后台跑的句柄要用 `Task { }`，对应 Rust 的 `tokio::spawn`。

> ⚠️ 坑：忘记 `.await` 是最常见的 async 错误。有两种表现：①像上面，直接丢掉返回值——编译器警告 `unused_must_use`；②把 future 当成结果值用——编译错误 E0308：

```rust,compile_fail,E0308
async fn fetch() -> u32 { 42 }

async fn run() -> u32 {
    let n: u32 = fetch(); // 忘了 .await
    n + 1
}

fn main() {
    let _ = run();
}
```

```text
error[E0308]: mismatched types
 --> forgot_await.rs:4:18
  |
4 |     let n: u32 = fetch();
  |            ---   ^^^^^^^ expected `u32`, found future
  |            |
  |            expected due to this
  |
note: calling an async function returns a future
 --> forgot_await.rs:4:18
  |
4 |     let n: u32 = fetch();
  |                  ^^^^^^^
help: consider `await`ing on the `Future`
  |
4 |     let n: u32 = fetch().await;
  |                         ++++++
```

想亲眼看到惰性，运行 [`c17_future_is_lazy`](../lab/src/bin/c17_future_is_lazy.rs)（`cargo run -p lab --bin c17_future_is_lazy`）：它先打印“调用之后”，再打印函数体里的内容，还用手写的 `poll` 一步一步驱动。tokio 版见 [`a17_hello_runtime`](../lab-ext/src/bin/a17_hello_runtime.rs) 的 `[1]`：

```text
[1] 惰性演示：先创建 future，但还没有 .await
    future 已创建，类型占用 152 字节
    现在 .await：
    （greet 的函数体开始执行了，name = Rust）
    得到：你好，Rust！
```

> 💡 小知识：future 是一个**普通的值**，有大小。上面那个 `greet` 的 future 占 152 字节，里面装着它的参数、跨 `.await` 存活的局部变量、`sleep` 子 future，和一个“当前停在哪儿”的状态标记。它放在栈上还是堆上由你决定——这是 Rust async 与“每个 async 调用都要在堆上分配”的语言（JS / C# / Python）的一大区别：**async 在 Rust 里默认零额外分配**。

### async fn、async 块、.await

三样东西：

```rust
// ① async fn：返回一个 future
async fn add(a: u32, b: u32) -> u32 {
    a + b
}

// ② async 块：一个“内联的、匿名的 future”
fn make_block() -> impl Future<Output = u32> {
    async {
        add(1, 2).await + add(3, 4).await
    }
}

fn main() {
    // ③ .await：在 async 上下文里等一个 future 完成。postfix 写法！
    let _ = make_block();
    let _ = add(1, 1);
}
```

要点：

1. `async fn f(x: T) -> R` 的真实签名是 `fn f(x: T) -> impl Future<Output = R>`。
2. **`.await` 是后缀**（`fut.await`，不是 `await fut`）。这是 Rust 有意为之：链式调用时可以写 `client.get(url).send().await?.text().await?`，不用在左边堆括号。
3. `.await` 只能出现在 `async fn` 或 `async` 块里。每一个 `.await` 都是“可能暂停的点”。

官方书里有一段“脱糖”：`async fn` 等价于一个返回 `impl Future` 的普通函数，函数体是一个 `async move` 块。我们用能跑的代码验证一下：

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

// 一个极简 block_on：只适合“不真正等待”的 future（本章后面会写完整的）
fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

// 写法一：async fn
async fn title_len_a(url: &str) -> usize {
    url.len()
}

// 写法二：手动脱糖——普通 fn，返回 async move 块
fn title_len_b(url: &str) -> impl Future<Output = usize> {
    async move { url.len() }
}

fn main() {
    println!("{}", block_on(title_len_a("rust-lang.org")));
    println!("{}", block_on(title_len_b("rust-lang.org")));
}
// 输出:
// 13
// 13
```

> ⚠️ 坑：脱糖版里有一个微妙的差别。`async fn` 的**整个函数体**都是惰性的；而手写的 `fn f() -> impl Future { 一些代码; async move { ... } }` 里，`async` 块**之外**的那些代码在**调用时**就会执行。见 [`c17_async_traits`](../lab/src/bin/c17_async_traits.rs) 的 `[1]`。
>
> 🔍 想不起名字时：`async fn` 返回的类型叫“不透明类型”（opaque type），你写不出它的名字，只能用 `impl Future<Output = T>` 或泛型 `F: Future` 接收；要装进容器用 `Pin<Box<dyn Future<Output = T>>>`。

`.await` 只能写在 async 里，写在普通函数里会得到 E0728：

```rust,compile_fail,E0728
async fn fetch() -> u32 { 42 }

fn main() {
    let n = fetch().await;
    println!("{n}");
}
```

```text
error[E0728]: `await` is only allowed inside `async` functions and blocks
 --> e0728.rs:4:21
  |
3 | fn main() {
  | --------- this is not `async`
4 |     let n = fetch().await;
  |                     ^^^^^ only allowed inside `async` functions and blocks
```

这就是 Rust 里常说的**函数染色**（function coloring）问题：async 函数只能被 async 函数 `.await`，同步函数想调用 async 函数必须有人“架桥”（`block_on`），反方向则必须小心“不要在 async 里阻塞”（见 17.2）。Swift、JS、C#、Python 同样有这个特点，Go 没有（所有函数都是同一种颜色）。

### 我们的第一个异步程序

官方书做了一个小爬虫：抓两个网页，打印先返回的那个的 `<title>`。因为我们的 demo **不碰网络**，下面全部用“带延迟的模拟抓取”代替，结构完全一样。

#### 定义 page_title 函数

官方版（需要 `trpl::get` 与 HTML 解析）：

```rust,ignore
async fn page_title(url: &str) -> Option<String> {
    let response = trpl::get(url).await;
    let response_text = response.text().await;
    Html::parse(&response_text)
        .select_first("title")
        .map(|title| title.inner_html())
}
```

两处 `.await`：等响应头到达（`get`），再等响应体全部到达（`text`）。这也说明**每个 `.await` 都是一个暂停点**。我们的模拟版（来自 [`a17_trpl_equiv`](../lab-ext/src/bin/a17_trpl_equiv.rs)）：

```rust,ignore
/// 模拟 trpl::get + 解析 <title>：不联网，用一个 sleep 代替网络延迟。
pub async fn fake_get(url: &str, latency_ms: u64) -> String {
    sleep(Duration::from_millis(latency_ms)).await;
    format!("<html><title>{url} 的标题</title></html>")
}

async fn page_title(url: &str, latency_ms: u64) -> (&str, Option<String>) {
    let text = trpl::fake_get(url, latency_ms).await;
    let title = text
        .split("<title>")
        .nth(1)
        .and_then(|rest| rest.split("</title>").next())
        .map(str::to_string);
    (url, title)
}
```

#### 用运行时执行 async 函数

官方 Listing 17-3 把 `main` 写成 `async fn main`，然后编译失败：

```rust,compile_fail,E0752
async fn main() {
    println!("hi");
}
```

```text
error[E0752]: `main` function is not allowed to be `async`
 --> e0752.rs:1:1
  |
1 | async fn main() {
  | ^^^^^^^^^^^^^^^ `main` function is not allowed to be `async`
```

原因：`async fn main` 会返回一个 future，**必须有人来 poll 它**；而 `main` 是程序的起点，前面没有任何“人”。所以必须由 `main`（同步的）**创建一个运行时，并让运行时去驱动 future**。官方书用 `trpl::block_on`；真实项目里有两种写法，它们是等价的：

```rust,ignore
// 写法一：宏。把 async fn main 改写成同步 main + 运行时
#[tokio::main]
async fn main() {
    println!("hello");
}

// 写法二：手写（宏展开后的样子，简化版）
fn main() {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            println!("hello");
        })
}
```

`enable_all()` 同时打开 I/O 驱动和时间驱动。**忘了它，`sleep` 会 panic**（见本章“常见 panic”）。更细的选项见 [`a17_hello_runtime`](../lab-ext/src/bin/a17_hello_runtime.rs)，节选：

```rust,ignore
// current_thread：只有一个线程，所有任务轮流在这个线程上跑
let rt = Builder::new_current_thread().enable_all().build().expect("创建运行时失败");
rt.block_on(async { /* ... */ });

// multi_thread：若干个 worker 线程，任务可能被“偷”到别的线程上
let rt = Builder::new_multi_thread()
    .worker_threads(3)          // 默认 = CPU 核数
    .thread_name("my-worker")   // 给 worker 线程起名，日志/调试里很有用
    .enable_all()
    .build()
    .expect("创建运行时失败");
```

实际输出（节选）：

```text
===== A. current_thread 运行时（单线程）=====
[2] 三个任务并发 sleep 100ms（同一个线程）
    任务 1 完成，所在线程：main
    任务 2 完成，所在线程：main
    任务 3 完成，所在线程：main
    总耗时 < 250ms ? true

===== B. multi_thread 运行时（工作窃取）=====
[3] block_on 里的代码跑在：main
[4] spawn 出的任务是否都在 my-worker 线程上？ true
```

两个有意思的观察：

- `block_on` 里的代码**跑在调用 `block_on` 的线程**（这里是 `main`）上；`spawn` 出去的任务才跑在 worker 线程上。
- 3 个并发 sleep 100ms 总共才用 ~100ms，因为 `sleep` 只是挂起 future，不是阻塞线程。

> 🧠 对比：`#[tokio::main]` 和 Swift 里 `@main struct App { static func main() async { ... } }` 很像：语言把“创建运行时并跑起来”的样板藏起来了。区别是 Swift 运行时是内置的，Rust 里你得选一个。

> 🛠️ 社区实践：`#[tokio::main]` 默认是多线程运行时。需要单线程（测试、`!Send` 数据、嵌入式般的简单场景）时写 `#[tokio::main(flavor = "current_thread")]`；测试里用 `#[tokio::test]`（同样由 tokio 宏提供，默认是 current_thread）。同一个进程里**通常只创建一个运行时**。

> ⚠️ 坑：不要在运行时线程里再 `block_on` 另一个运行时（或同一个运行时）。tokio 会直接 panic：`Cannot start a runtime from within a runtime`。需要在 async 里调用同步重活，用 `spawn_blocking`（17.2）。

为什么 `main` 不能 async、运行时为什么不是语言内置的，这两个问题的答案其实是同一个：**状态机需要有人来推动**。下一小节讲这个状态机。

#### async fn 在编译器眼里是什么：状态机

每个 `.await` 是控制权交回运行时的地方。为了能在那里暂停、之后再恢复，编译器把 async 块变成一个**枚举状态机**。官方书用 `page_title` 举例，大致是：

```rust
// 编译器生成物的“概念草图”（真实生成物更复杂）
#[allow(dead_code)]
enum PageTitleFuture<'a> {
    Initial { url: &'a str },          // 还没开始
    GetAwaitPoint { url: &'a str },    // 停在第一个 .await（等 get）
    TextAwaitPoint { response: String }, // 停在第二个 .await（等 text）
    Done,
}

fn main() {}
```

手写这些状态转换既繁琐又容易错，所以才有 `async` / `.await`。[`c17_state_machine`](../lab/src/bin/c17_state_machine.rs) 把同一段逻辑写了两遍：一遍用 `async fn`，一遍手写 `enum` + `impl Future`，两者的 poll 次数、状态迁移和 `size_of_val` 都对得上。**必须读一遍这个 demo**，它是理解后面 `Pin` 的前提。

#### 让两个 URL 竞速

官方 Listing 17-5：

```rust,ignore
let (url, maybe_title) = match trpl::select(title_fut_1, title_fut_2).await {
    Either::Left(left) => left,
    Either::Right(right) => right,
};
```

`select` 同时驱动两个 future，**谁先完成就返回谁的结果，另一个直接被丢弃**。返回值是 `Either<A, B>`——类似 `Result`，但没有“成功/失败”的含义，只是“左边/右边”。运行 [`a17_trpl_equiv`](../lab-ext/src/bin/a17_trpl_equiv.rs) 的 `[2]`：

```text
[2] select 竞速：谁先完成谁赢，输家被丢弃
    fast.example 先返回，标题 = Some("fast.example 的标题")
```

代码里的 `slow.example` 延迟 120ms，`fast.example` 延迟 30ms。输家的 future 被 drop，它里面剩下的那段 `sleep` 不会再执行——**在 Rust 里取消一个 future 就是 drop 它**，这个性质我们在 17.3 会反复用到。

### trpl 到底是什么

官方书用的 `trpl`（The Rust Programming Language 的缩写）是书作者写的**教学用薄包装**。你在真实项目里不会用它，而是直接用 tokio / futures。对照表（也是 [`a17_trpl_equiv`](../lab-ext/src/bin/a17_trpl_equiv.rs) 里那个迷你 `trpl` 模块的内容）：

| 书里的写法 | 真身（tokio / futures） | 备注 |
|---|---|---|
| `trpl::block_on(fut)` | `tokio::runtime::Runtime::block_on` | trpl 每次调用都新建一个运行时 |
| `trpl::spawn_task(fut)` | `tokio::spawn(fut)` | 返回 `JoinHandle` |
| `trpl::sleep(d)` | `tokio::time::sleep(d)` | |
| `trpl::channel()` | `tokio::sync::mpsc::unbounded_channel()` | 无界；`send` 是同步函数 |
| `trpl::join!(a, b)` / `trpl::join(a, b)` | `futures::join!` / `futures::future::join` | 也可用 `tokio::join!` |
| `trpl::join3(a, b, c)` | `futures::future::join3` | |
| `trpl::join_all(vec)` | `futures::future::join_all` | 元素要 `Unpin`（17.5） |
| `trpl::select(a, b)` + `Either` | `futures::future::select`（要求 `Unpin`）+ `futures::future::Either` | trpl 内部替你 `pin!` 了 |
| `trpl::yield_now()` | `tokio::task::yield_now()` | |
| `trpl::timeout(d, fut)` | `tokio::time::timeout(d, fut)` | |
| `trpl::stream_from_iter(iter)` | `tokio_stream::iter(iter)`（等价：`futures::stream::iter`） | |
| `trpl::StreamExt` | `futures::StreamExt`（+ `tokio_stream::StreamExt`） | 要 `use` 才有 `.next()` |
| `trpl::get(url)` + `Html` | `reqwest::get` + `scraper` | 本仓库不碰网络，demo 里用 sleep 模拟 |

迷你版 `select`（节选）值得读一下，它就是“`pin!` + `futures::future::select` + 换个返回类型”：

```rust,ignore
pub async fn select<A, B>(a: A, b: B) -> Either<A::Output, B::Output>
where
    A: Future,
    B: Future,
{
    let a = std::pin::pin!(a);
    let b = std::pin::pin!(b);
    match futures::future::select(a, b).await {
        Either::Left((a_out, _unfinished_b)) => Either::Left(a_out),
        Either::Right((b_out, _unfinished_a)) => Either::Right(b_out),
    }
}
```

> 🔍 想不起名字时：想要“多个 future 里谁先好用谁”——`select`（futures）/ `tokio::select!` / `Promise.race`（JS）/ `asyncio.wait(FIRST_COMPLETED)`（Python）；想要“都等完”——`join`（Rust）/ `Promise.all` / `asyncio.gather` / `Task.WhenAll`（C#）/ Swift 的 `async let` 或 `TaskGroup`。

---

## 17.2 用 async 做并发（Concurrency with Async）

> 对应官方：*Applying Concurrency with Async*

官方这一节做三件事：用 `spawn_task` 开一个后台任务，用 channel 在任务之间传消息，用 `yield_now` 主动让出。下面的例子都能在 [`a17_trpl_equiv`](../lab-ext/src/bin/a17_trpl_equiv.rs) 里找到对应编号（`[3]`、`[4]`、`[7]`）。

### 创建任务：spawn 与 JoinHandle

官方用 `trpl::spawn_task`，它的真身是 `tokio::spawn`。调用之后任务就交给运行时，不用等它：

```rust,ignore
let handle = trpl::spawn_task(async {
    for i in 1..4 {
        println!("    子任务：第 {i} 次");
        trpl::sleep(Duration::from_millis(10)).await;
    }
    "子任务的返回值"
});
for i in 1..3 {
    println!("    主任务：第 {i} 次");
    trpl::sleep(Duration::from_millis(15)).await;
}
println!("    handle.await = {:?}", handle.await.unwrap());
```

实际输出（`[3]`）：

```text
[3] spawn_task：任务立刻开始在后台运行
    主任务：第 1 次
    子任务：第 1 次
    子任务：第 2 次
    主任务：第 2 次
    子任务：第 3 次
    handle.await = "子任务的返回值"
```

要点：

- `handle` 是 `JoinHandle<T>`，它本身也是 future，`.await` 它就等任务结束。tokio 的 `JoinHandle` 返回 `Result<T, JoinError>`：任务 panic 时拿到 `Err`，不会把整个程序带崩（见 [`a17_spawn_join`](../lab-ext/src/bin/a17_spawn_join.rs) 的 `[2]`）。demo 里用 `.unwrap()` 只是为了简短。
- 不 `.await` 它，任务照样会跑；但 `block_on` 一返回，运行时就被丢弃，还没结束的任务会被取消。demo 注释里写的就是这一点。

### 用 channel 在任务之间传消息

官方用 `trpl::channel()`，真身是 `tokio::sync::mpsc::unbounded_channel()`。下面是 `[4]` 的节选：两个发送者，一个接收者。

```rust,ignore
let (tx, mut rx) = trpl::channel();
let tx1 = tx.clone();
let tx1_fut = async move {
    for s in ["hi", "from", "the", "future"] {
        tx1.send(s.to_string()).unwrap();
        trpl::sleep(Duration::from_millis(20)).await;
    }
};
let tx_fut = async move {
    // 先睡 10ms，让两个发送者错开，输出顺序才稳定
    trpl::sleep(Duration::from_millis(10)).await;
    for s in ["more", "messages", "for", "you"] {
        tx.send(s.to_string()).unwrap();
        trpl::sleep(Duration::from_millis(20)).await;
    }
};
let rx_fut = async {
    while let Some(v) = rx.recv().await {
        println!("    收到 '{v}'");
    }
};
trpl::join3(tx1_fut, tx_fut, rx_fut).await;
```

输出（`[4]`）依次是 `hi`、`more`、`from`、`messages`、`the`、`for`、`future`、`you`。

要点：

- `recv()` 只有在**所有** `Sender` 都被 drop 之后才返回 `None`，循环才会结束。这就是两个 `async move` 块必须拿走 `tx` 的原因：块一结束，它持有的 `tx` 就被 drop。忘了 drop，循环会一直等下去（demo 文件头的试验 3）。
- `trpl::channel` 是无界的，所以 `send` 是普通同步函数，不需要 `.await`。要背压（缓冲区满了发送方就等），用 `tokio::sync::mpsc::channel(n)` 加 `send(..).await`，见 [`a17_channels`](../lab-ext/src/bin/a17_channels.rs) 的 `[1]`。

### 让出控制：yield_now

没有 `.await` 的代码会一直占着线程。`yield_now` 是一个“先让一下”的 `.await` 点：它返回 `Pending`，并立刻安排自己再次被唤醒，让运行时去跑别的任务。

```rust,ignore
let a = async {
    for i in 0..3 {
        println!("    a-{i}");
        trpl::yield_now().await; // 没有这行，a 会一口气跑完，b 才有机会
    }
};
let b = async {
    for i in 0..3 {
        println!("    b-{i}");
        trpl::yield_now().await;
    }
};
futures::join!(a, b); // 交替输出 a-0 b-0 a-1 b-1 ...
```

输出（`[7]`）：`a-0`、`b-0`、`a-1`、`b-1`、`a-2`、`b-2`。

### 在 async 里阻塞线程的代价

async 是**协作式**调度：任务只有在 `.await` 返回 `Pending` 时才让出线程。两个 `.await` 之间的同步代码，包括 `std::thread::sleep`、大循环、同步文件读写，都会占住工作线程。[`a17_blocking`](../lab-ext/src/bin/a17_blocking.rs) 用一个每 20ms 打一次点的“心跳”任务测量了这件事：

- `[1]` 在任务里用 `std::thread::sleep(200ms)`：心跳的最大间隔 ≥ 200ms，被卡住了。
- `[2]` 换成 `tokio::time::sleep(200ms)`：心跳的最大间隔仍然小于 100ms。
- `[3]` 把同步重活交给 `spawn_blocking`：结果正确，心跳不受影响。
- `[4]` 纯 CPU 循环不让出：心跳卡住；每 10ms 调一次 `yield_now` 就不卡了。

按情况选择：

| 情况 | 做法 |
|---|---|
| 同步 IO、同步库调用 | `tokio::task::spawn_blocking`，或者直接用 `tokio::fs` |
| 长时间 CPU 计算 | `spawn_blocking`，或独立线程 / `rayon`（见 17.6） |
| 循环里要做很多小步骤 | 每隔一段调用一次 `tokio::task::yield_now().await` |
| 持有锁时需要 `.await` | `tokio::sync::Mutex`（见 [`a17_mutex`](../lab-ext/src/bin/a17_mutex.rs)） |

`spawn_blocking` 一旦开始运行就**无法取消**。`abort()` 之后再 `.await` 它，拿到的仍是完整结果（`[5]` 的输出：“阻塞任务照样跑完了”）。

> ⚠️ 坑：不要在 async 里直接调用 `Receiver::blocking_recv`，它会卡住运行时线程，tokio 会 panic（[`a17_bridge_threads`](../lab-ext/src/bin/a17_bridge_threads.rs) 的 `[5]` 讲的就是这一点；panic 的确切文字 [未验证]）。要么放进 `spawn_blocking`，要么改用 `recv().await`。

### 任务的 panic 与取消

任务 panic 会变成 `JoinError`，用 `is_panic()` 判断。`handle.abort()` 会在下一个 `.await` 点丢弃任务，此时 `JoinError::is_cancelled()` 为真。[`a17_spawn_join`](../lab-ext/src/bin/a17_spawn_join.rs) 的输出节选：

```text
[2] 任务 panic 变成 JoinError，不会让整个程序崩溃
    捕获到 panic：任务里出了大事
[3] abort：取消任务，future 被 drop
    （DropGuard '长任务里的守卫' 被释放）
    任务已取消：task 13 was cancelled
```

被取消的任务里的 `Drop` 仍会执行，所以需要清理的资源适合放在守卫（guard）类型里。

---

## 17.3 任意多个 future（Working With Any Number of Futures）

> 对应官方：*Working With Any Number of Futures*

同时等两个 future，用 `join` 或 `select` 就够了。要等很多个，或者要在多个结果里挑一个，就需要下面这些工具。

### join!：等固定个数的 future 全部完成

```rust,ignore
let ((), ()) = futures::join!(trpl::sleep(Duration::from_millis(10)), async {
    println!("    join! 的第二个分支");
});
let (a, b) = trpl::join(async { 1 }, async { 2 }).await;
```

输出（a17_trpl_equiv 的 `[5]`）：`join! 的第二个分支`、`join 的结果：(1, 2)`。

`join!` 是宏，接受任意个数、任意类型的 future，结果是一个元组。`join` 是函数，只接受两个。它们都在**同一个任务**里轮流 poll 子 future：并发，但不是并行。

### join_all：数量在运行时才知道

每个 `async` 块都有自己的类型，所以放进 `Vec` 之前要擦除类型。`Pin<Box<dyn Future>>` 是最常用的写法：

```rust,ignore
let futs: Vec<trpl::BoxedUnit> = vec![
    Box::pin(async {
        trpl::sleep(Duration::from_millis(30)).await;
        println!("    第 0 个（30ms）");
    }),
    Box::pin(async {
        trpl::sleep(Duration::from_millis(10)).await;
        println!("    第 1 个（10ms）");
    }),
    Box::pin(async {
        trpl::sleep(Duration::from_millis(20)).await;
        println!("    第 2 个（20ms）");
    }),
];
trpl::join_all(futs).await;
```

输出（a17_trpl_equiv 的 `[6]`）：先打印 `第 1 个（10ms）`、`第 2 个（20ms）`、`第 0 个（30ms）`，最后 `join_all 结果（保持输入顺序）：[100, 200, 300]`。

- 完成顺序跟着睡眠时长走，返回值的顺序跟着输入走。`join_all` 的结果和输入一一对应，与谁先完成无关。
- 同一个 `async fn` 的多次调用类型相同，不需要 `Box`，demo 里的 `(1..=3u64).map(|i| async move { .. })` 就是这样写的。
- 为什么 `Pin<Box<..>>` 满足 `join_all` 的要求，在 17.5 解释。demo 文件头记录了：去掉 `Box` 会得到 `dyn Future` 不能 unpin 的 E0277，本次运行没有复现 [未验证]。

### select：谁先完成用谁

17.1 已经用 `trpl::select` 做过两个 URL 的竞速。它返回 `Either`，输家被丢弃。想在多个分支之间选，用 `tokio::select!`：分支写成 `模式 = future => 代码`。[`a17_select_cancel`](../lab-ext/src/bin/a17_select_cancel.rs) 的输出说明了三件事：

```text
[2] 输家被 drop：看守卫
    （守卫 '快任务' 被释放 —— 说明该 future 被取消/结束了）
    （守卫 '慢任务' 被释放 —— 说明该 future 被取消/结束了）
    赢家：快任务
[4] biased;：按书写顺序检查，先就绪的先上，输出确定
    第 1 轮：优先处理消息 '心跳'
```

- 默认情况下，多个分支同时就绪时 `select!` 随机选一个，防止某个分支被饿死。写 `biased;` 就按书写顺序检查。
- 分支可以带前置条件 `, if cond =>`。所有分支都被禁用时，走 `else =>` 分支。
- 输家的 future 被直接 drop，它的守卫会运行。

### try_join! 与 JoinSet

下面三段输出来自 [`a17_spawn_join`](../lab-ext/src/bin/a17_spawn_join.rs)，编号与源码一致。

```text
[5] try_join!：遇到第一个 Err 立即返回，其余 future 被丢弃
    try_join 结果：Err("请求#2 失败")（没有等 500ms 的第三个）
    全成功时得到元组：Ok(("数据#1", "数据#2"))
[6] JoinSet：一组任务，按完成顺序收结果
    任务 2（睡了 20ms）完成
    任务 3（睡了 40ms）完成
    任务 1（睡了 60ms）完成
    集合已空，len = 0
[7] JoinSet::abort_all：一键取消整组任务
    被取消的任务数：3
```

- `try_join!` 全部 `Ok` 才给出元组；任何一个 `Err` 立即返回，其他 future 被丢弃。`join!` 则等全部完成，每个结果原样放进元组。
- `JoinSet` 是 tokio 的任务集合：用 `join_next().await` 按完成顺序取结果，`abort_all()` 一次取消全部，`JoinSet` 被 drop 时里面的任务也会被取消。

### timeout：给任何 future 加期限

```text
[8] timeout（来自 a17_trpl_equiv）
    超时：deadline has elapsed（slow 被丢弃，里面剩下的 sleep 不会继续）
    Ok("快操作的结果")
```

`timeout(d, fut)` 返回 `Result<T, Elapsed>`，超时后 `fut` 被 drop。如果 `fut` 自己的输出也是 `Result`，就得到两层结果。[`a17_timeout_interval`](../lab-ext/src/bin/a17_timeout_interval.rs) 的 `[2]` 输出：`双层 Result：Ok(Err("业务错误"))（外层 = 是否超时，内层 = 业务结果）`。

> 🛠️ 社区实践：`join_all` 很适合“一批请求，全部要结果”。如果批量很大，并发数要限制，用 `Stream` 的 `buffer_unordered(n)`（17.4），比一次性 `join_all` 更稳。

---

## 17.4 Stream：异步的迭代器（Streams: Futures in Sequence）

> 对应官方：*Streams: Futures in Sequence*

`Iterator` 同步地给出一个个值。`Stream` 也一个个给出值，但某个值可能要等，因此多了一种“现在还没有”的状态。

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

trait MyStream {
    type Item;
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>>;
}

fn main() {}
```

对照：`Iterator::next()` 返回 `Option<Item>`，`Stream::poll_next()` 返回 `Poll<Option<Item>>`。多出来的 `Pending` 表示“还没有，有了会叫醒我”。日常代码不直接调 `poll_next`，而是用 `StreamExt::next().await`。`next` 是扩展方法，要先 `use futures::StreamExt;`（或 tokio_stream 的 `StreamExt`，或 trpl 的 `StreamExt`），否则编译器报 E0599（[`a17_streams`](../lab-ext/src/bin/a17_streams.rs) 的试验 1）。

### 从迭代器造 Stream，再用适配器

```rust,ignore
let values = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
let iter = values.iter().map(|n| n * 2);
let mut stream = trpl::stream_from_iter(iter);
while let Some(value) = stream.next().await {
    print!("{value} ");
}
```

输出（a17_trpl_equiv 的 `[9]`）：`2 4 6 8 10 12 14 16 18 20 `。

适配器和 `Iterator` 基本一一对应，`a17_streams` 的 `[2]` 演示了 `map`、`filter`、`take`、`enumerate`、`then`、`fold`、`chain`、`zip`、`try_collect`。其中 `map` 的闭包是同步的，`then` 的闭包返回 future，是异步版的 `map`。

### 并发处理一批请求

这是 Stream 最常见的用途：同时最多跑 n 个请求。`a17_streams` 的 `[3]` 对比了三种写法（输出为该次运行的实际结果）：

```text
buffer_unordered(3) 完成顺序：[2, 4, 3, 1, 6, 5]
耗时 < 6 个请求串行之和(390ms)：true
buffered(3) 结果顺序：[1, 2, 3, 4, 5, 6]（总是输入顺序）
for_each_concurrent 处理了：[1, 2, 3, 4, 5, 6]
```

- `buffer_unordered(n)`：同时最多 n 个，谁先完成谁先出。吞吐最好。
- `buffered(n)`：同时最多 n 个，但输出按输入顺序。慢的那个会挡住后面已经完成的结果。
- `for_each_concurrent(n, f)`：同时最多 n 个，不收集结果，适合“每个都要做点副作用”的场景。

`FuturesUnordered` 是一个可以动态 push future 的集合，按完成顺序取结果（`[4]`，完成顺序 `[2, 4, 3, 1]`）。

### 把 channel 变成 Stream，合并多个 Stream

`[5]` 把 mpsc 的接收端变成 Stream（`stream::unfold`），打印了 `收到 100` 到 `收到 400`。`[6]` 用 `stream::select` 合并两个流，然后用 `select!` 手写了一个合并版本。

### 逐项超时与限速

```text
[7] 逐项超时：两项之间等太久就放弃
    收到 1
    收到 2
    60ms 内没有下一项，放弃
    限速：每项至少间隔 25ms
    取了 [1, 2, 3, 4]，耗时 >= 75ms：true
```

这两个都是手写的：每次 `next()` 外面套一层 `timeout`，或者在每项之间 `sleep`。Stream 本身没有这些方法，需要的时候自己组合。

### 手写 Stream 与标准库的现状

[`c17_stream_trait`](../lab/src/bin/c17_stream_trait.rs) 只用标准库实现了 `Stream` 和一组适配器（filter、map、take、zip、chain），并且打印每一次 `poll_next` 的结果，能看到 `Pending` 与唤醒的过程。

标准库里其实有 `std::async_iter::AsyncIterator`，形状与 `Stream` 相近，但它目前仍是不稳定 API。该 demo 文件头记录了在 rustc 1.97.1 上的实测：`use std::async_iter::AsyncIterator;` 报 E0658。

---

## 17.5 深入 async 的 trait

> 对应官方：*A Closer Look at the Traits for Async*

前面的代码一直在用 `.await`、`spawn` 和 `join`，但没有说它们底层依赖哪些 trait。这一节把它们拆开。

### Future trait、Poll 与 Context

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}

fn main() {}
```

三个要点：

- `Poll<T>` 只有两个值：`Poll::Ready(T)` 表示完成，`Poll::Pending` 表示还没好。
- `Context` 里带着 `Waker`。future 返回 `Pending` 之前，**必须**保证将来有人调用 `waker.wake()`，否则运行时不会再 poll 它。这叫丢失唤醒（lost wakeup）。[`c17_mini_executor`](../lab/src/bin/c17_mini_executor.rs) 的试验 1 就是注释掉 `wake_by_ref` 来观察这个问题。
- `self: Pin<&mut Self>` 允许 future 持有指向自己的引用，这一点在下一小节解释。

[`c17_future_is_lazy`](../lab/src/bin/c17_future_is_lazy.rs) 的 `[2]` 用 `Waker::noop()` 手动 poll 了一个 async fn，输出：

```text
第 1 次 poll：
    （函数体）开始执行，name = poll
    -> Pending（函数体跑到 .await 就停了）
第 2 次 poll：
    （函数体）await 之后继续执行
    -> Ready(4)（从暂停点接着跑，直到 return）
```

### Pin 与 Unpin

有些值一旦开始使用就不能再移动。async 块生成的状态机，如果跨 `.await` 借用了自己的局部变量，就是这种值：移动它，内部的引用就指向了旧地址。`Pin<P>` 是一个指针包装，承诺它指向的值不会再被移动。

`Unpin` 是自动 trait，表示“移动它无所谓”。绝大多数类型都是 `Unpin`。[`c17_pin_unpin`](../lab/src/bin/c17_pin_unpin.rs) 的 `[1]` 输出：

```text
    i32                          Unpin = true
    String                       Unpin = true
    PhantomPinned                Unpin = false
    async { } 块                 Unpin = false
    Pin<Box<async 块>>           Unpin = true
```

规则：所有字段都是 `Unpin`，类型才自动是 `Unpin`。`Pin<Box<T>>` 永远是 `Unpin`，因为被搬动的只是那个指针，堆上的值地址不变。

要钉住一个 `!Unpin` 的值，有两条安全路径：

- `Box::pin(value)`：放到堆上，得到 `Pin<Box<T>>`。
- `std::pin::pin!(value)`：钉在当前栈帧上，得到 `Pin<&mut T>`，之后不能再移动这个变量。

`[3]` 验证了 `Box::pin` 之后，搬动 `Pin<Box<T>>` 时堆上的地址不变。

`[4]` 演示了没有 `Pin` 保护的后果：`mem::swap` 之后，`a.data` 变成了 `乙`，内部指针 `a.via_ptr()` 却还指着 `甲`。demo 文件头记录：换成 `PhantomPinned` 加 `Pin` 之后，同样的操作编译不过（E0596），这一点本次运行没有复现 [未验证]。

`[5]` 把不同类型的 future 放进同一个 `Vec<Pin<Box<dyn Future<Output = ()>>>>`，并手动轮询。这个胖指针占 16 字节，就是执行器任务队列和 `join_all` 内部使用的结构。

`join_all` 与 `select`（`futures` 版本）要求元素是 `Unpin`，所以 17.3 里才要 `Box::pin`。`trpl::select` 替你在内部 `pin!` 了，所以 17.1 的代码里看不到。

### async 闭包与 AsyncFn 系列

Rust 1.85 稳定了 async 闭包 `async |x| ...`，并引入 `AsyncFn`、`AsyncFnMut`、`AsyncFnOnce`，分别对应 `Fn`、`FnMut`、`FnOnce`。[`c17_async_traits`](../lab/src/bin/c17_async_traits.rs) 的 `[2]` 输出：

```text
AsyncFn：call_twice(|x| x*2) = 6
AsyncFnMut：连续调用三次 = [1, 2, 3]
闭包用完后，外面的 count = 3（闭包确实改了外面的变量）
AsyncFnOnce：owned!
老办法 |x| async move { .. } = 101
```

老写法 `|x| async move { .. }` 仍然可用（`[2]` 最后一行），但它返回的是一个普通 async 块，没有 `AsyncFn` 这样的约束可以直接写。async 闭包直接对应 `Fn` 系列：`AsyncFnMut` 可以改写外面的变量（输出里的 `count = 3`）。

### trait 里的 async fn

Rust 1.75 起，trait 里可以直接写 `async fn`。具体类型上调用没有任何问题（`[3]`）。问题出在泛型代码里：编译器无法证明返回的 future 是 `Send`，于是 `spawn` 报错。解法是把方法写成返回 `impl Future<Output = T> + Send`（`[4]`，输出 `generic_spawn(MemStore) = Some("Rust")`）。

`async fn` 写的 trait 不是 dyn 兼容的，不能写 `&dyn Trait`，见下面“常见编译错误”里的 E0038。需要 trait 对象时，手写 `Pin<Box<dyn Future<Output = T> + Send + 'a>>` 返回类型（`[6]`），社区的 `async-trait` 宏做的就是这件事。

### 异步递归与 Box::pin

`async fn` 不能直接递归调用自己，因为状态机会包含自己，大小无限。递归调用处要用 `Box::pin` 装箱，见下面的 E0733。[`a17_async_recursion_box`](../lab-ext/src/bin/a17_async_recursion_box.rs) 的 `[1]` 遍历内存中的目录树，统计得 `总大小 = 700`；`[2]` 的递归斐波那契 `fib(15) = 610`。`[4]` 用显式队列把递归改成循环，通常是最好的办法。

---

## 17.6 future、任务与线程（Futures, Tasks, and Threads）

> 对应官方：*Futures, Tasks, and Threads*

线程和 async 不是二选一，实际项目里常常一起用。先分清三个调度单位：

| | 线程 `std::thread` | 任务 `tokio::spawn` | 阻塞任务 `spawn_blocking` |
|---|---|---|---|
| 谁调度 | 操作系统 | 运行时 | 运行时的阻塞线程池 |
| 何时切换 | 操作系统随时抢占 | 只在 `.await` 处 | 不切换，跑到结束 |
| 创建成本 | 较高（内核对象 + 栈） | 低（堆上一个状态机） | 中（从池里取一根线程） |
| 能否取消 | 没有安全的通用取消 | `abort()`，在下一个 `.await` 生效 | 开始后不能取消 |
| 适合 | 少量长时间的 CPU 工作 | 大量等待 IO 的工作 | 偶尔一次的同步阻塞调用 |

### 数字：1000 个线程 vs 1000 个任务

[`a17_threads_vs_async`](../lab-ext/src/bin/a17_threads_vs_async.rs) 在一台机器上的实测（数字因机器而异，只看量级）：

```text
[1] 1000 个 OS 线程，各自“等 100ms”：完成数 = 1000，耗时 ≈ 118ms
[2] 1000 个 tokio 任务，各自“等 100ms”（运行时只有 10 个 worker 线程）：完成数 = 1000，耗时 ≈ 109ms
    任务版的额外开销 9ms，线程版 18ms
[3] 100000 个任务同时在等：完成数 = 100000，耗时 < 5s：true
[4] CPU 密集：单线程 145.66ms，10 个线程分片 29.46ms，tokio 任务版 28.20ms
```

结论：等待型的活用任务，计算型的活用线程，线程数大约等于核数。async 不会让 CPU 计算变快。[4] 那段 CPU 工作本身没有 `.await`，只是占着 worker 线程在并行，写 CPU 并行用 `rayon` 更直白（见 [`e16_rayon`](../lab-ext/src/bin/e16_rayon.rs)）。

### 线程与 async 互相调用

官方的结论是：两者要一起用，关键是知道桥在哪。[`a17_bridge_threads`](../lab-ext/src/bin/a17_bridge_threads.rs) 逐个演示了：

| 方向 | 工具 | demo 中的编号 |
|---|---|---|
| 普通线程 -> async 任务 | `mpsc::UnboundedSender::send`（同步） | `[1]` |
| 线程 -> async，有背压 | `Sender::blocking_send`，通道满了线程就等 | `[2]` |
| async 任务 -> 线程干重活 | `spawn_blocking`，或 oneshot 取回结果 | `[3]` |
| 同步代码里跑一个 future | `Runtime::block_on`、`Handle::block_on` | 文件头表格（未单独编号） |
| 线程里往运行时 spawn | 先拿 `Handle::current()`，再 `handle.spawn(..)` | `[4]` |
| async 任务 -> 线程 等消息 | 线程里用 `Receiver::blocking_recv`；async 里直接调用会 panic | `[5]` |

### !Send 的 future 与 LocalSet

`tokio::spawn` 要求 `Send`，因为多线程运行时会在 worker 之间搬运任务。`Rc`、`RefCell` 的引用、`std::sync::MutexGuard` 如果跨过 `.await` 存活，future 就不是 `Send`。如果确实要用 `Rc`，把任务交给 `LocalSet`，它把任务钉在同一根线程上。[`a17_local_set`](../lab-ext/src/bin/a17_local_set.rs) 的输出：

```text
[1] LocalSet：允许 !Send 的任务（里面用 Rc<RefCell<..>>）
    共享的 Vec：[1, 2, 3]
[2] 用 assert_send 在编译期检查 future 是不是 Send
    send_ok() 的 future 是 Send：可以交给 tokio::spawn -> 6
```

### 一个手写的执行器：c17_mini_executor

[`c17_mini_executor`](../lab/src/bin/c17_mini_executor.rs) 只用标准库写了一个约 640 行的执行器，它的零件与 tokio 的对应关系如下：

| 这里的零件 | tokio 里对应的东西 |
|---|---|
| `block_on`（park / unpark） | `Runtime::block_on` |
| `Spawner::spawn` | `tokio::spawn` |
| `Task` + `impl Wake` | 任务与它的 `Waker` |
| 就绪队列（mpsc 通道） | 调度器的 run queue |
| `Timer` 线程 + `Sleep` | `tokio::time` 的 sleep 与时间轮 |
| 手写 `JoinHandle` | `tokio::task::JoinHandle` |
| `yield_now` | `tokio::task::yield_now` |

它的 `[1]` 是最能说明问题的一段。future 返回 `Pending` 之后，线程 park 睡觉，不占 CPU；定时器线程到点调用 waker，线程被 unpark，再 poll 一次：

```text
[1] block_on + Sleep：Pending 后线程 park，定时器线程到点唤醒
    [main] Sleep: 还没到点，把 waker 交给定时器线程 -> Pending
    [block_on] poll -> Pending，线程 park（睡眠，不占 CPU）
    [wake] block_on 的 waker 被调用（线程 Some("mini-timer")）-> unpark
    [block_on] poll -> Ready
    结果 = 42，耗时 >= 50ms: true
```

`[2]` 里三个任务分别睡 300、100、200ms。输出的顺序显示：睡得短的先醒（`task 2` 先于 `task 3` 完成），总耗时约等于最长的那个，而不是三者之和。`Sleep` 没有阻塞执行器线程，它只是把 waker 交给了定时器线程。

这个 demo 的目的是让你看清 async 的内部，不是拿来写生产代码。它只覆盖 demo 里演示的那些功能，不是生产级实现。真实项目用 tokio。

---

## 速查表

| 想做什么 | 写法 | 见哪一节 |
|---|---|---|
| 后台跑一个任务 | `tokio::spawn(fut)`（书里是 `trpl::spawn_task`） | 17.2 |
| 等任务结束拿结果 | `handle.await`，得到 `Result<T, JoinError>` | 17.2 |
| 任务之间传消息（有界） | `mpsc::channel(n)` + `send(..).await` | 17.2 |
| 主动让出线程 | `tokio::task::yield_now().await` | 17.2 |
| 同步重活挪出 async 线程 | `tokio::task::spawn_blocking(..)` | 17.2 |
| 取消任务 | `handle.abort()` / `JoinSet::abort_all()` | 17.2、17.3 |
| 等固定个数的 future 全部完成 | `join!` / `join3` | 17.3 |
| 等不定个数的 future | `join_all(vec)`（元素要 `Unpin`） | 17.3 |
| 谁先完成用谁 | `select` / `tokio::select!` | 17.1、17.3 |
| 只要全部成功，遇到错误就停 | `try_join!` | 17.3 |
| 一组任务按完成顺序收结果 | `JoinSet::join_next().await` | 17.3 |
| 给 future 加期限 | `tokio::time::timeout(d, fut)` | 17.3 |
| 逐个异步取值 | `StreamExt::next().await` | 17.4 |
| 同时最多 n 个并发处理流 | `buffer_unordered(n)` / `buffered(n)` | 17.4 |
| 手写 future | `impl Future`，实现 `poll` | 17.5 |
| 把 future 钉住 | `pin!(fut)` / `Box::pin(fut)` | 17.5 |
| trait 里的异步方法 | `async fn`（Rust 1.75 起）；dyn 用要手写 `Pin<Box<..>>` | 17.5 |
| 异步递归 | 递归处写 `Box::pin(f(..)).await` | 17.5、常见编译错误 |
| 线程与任务互相调用 | `spawn_blocking`、`Handle::spawn`、`blocking_recv` | 17.6 |
| 在单线程里跑 `!Send` 的任务 | `LocalSet` + `spawn_local` | 17.6 |

## 常见编译错误

> 本章前面已经讲过 E0728（`.await` 写在普通函数里）和 E0752（`async fn main`）。这里补充 trait、Pin 和递归相关的错误。

```rust,compile_fail,E0038
trait Store {
    async fn get(&self, key: &str) -> Option<String>;
}

fn use_it(_s: &dyn Store) {}

fn main() {}
```

```text
error[E0038]: the trait `Store` is not dyn compatible
 --> e0038.rs:5:16
  |
5 | fn use_it(_s: &dyn Store) {}
  |                ^^^^^^^^^ `Store` is not dyn compatible
  |
note: for a trait to be dyn compatible it needs to allow building a vtable
      for more information, visit <https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility>
 --> e0038.rs:2:14
  |
1 | trait Store {
  |       ----- this trait is not dyn compatible...
2 |     async fn get(&self, key: &str) -> Option<String>;
  |              ^^^ ...because method `get` is `async`
  = help: consider moving `get` to another trait
```

```rust,compile_fail,E0277
fn assert_unpin<T: Unpin>(_: &T) {}

fn main() {
    let fut = async { 1 };
    assert_unpin(&fut);
}
```

```text
error[E0277]: `{async block@unpin.rs:4:15: 4:20}` cannot be unpinned
 --> unpin.rs:5:18
  |
5 |     assert_unpin(&fut);
  |     ------------ ^^^^ the trait `Unpin` is not implemented for `{async block@unpin.rs:4:15: 4:20}`
  |     |
  |     required by a bound introduced by this call
  |
  = note: consider using the `pin!` macro
          consider using `Box::pin` if you need to access the pinned value outside of the current scope
note: required by a bound in `assert_unpin`
 --> unpin.rs:1:20
  |
1 | fn assert_unpin<T: Unpin>(_: &T) {}
  |                    ^^^^^ required by this bound in `assert_unpin`
```

```rust,compile_fail,E0733
async fn fib(n: u32) -> u32 {
    if n < 2 { n } else { fib(n - 1).await + fib(n - 2).await }
}

fn main() {}
```

```text
error[E0733]: recursion in an async fn requires boxing
 --> e0733.rs:1:1
  |
1 | async fn fib(n: u32) -> u32 {
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
2 |     if n < 2 { n } else { fib(n - 1).await + fib(n - 2).await }
  |                           ---------------- recursive call here
  |
  = note: a recursive `async fn` call must introduce indirection such as `Box::pin` to avoid an infinitely sized future
```

修法：E0038 改用手写的 `Pin<Box<dyn Future>>` 返回类型，或者只用泛型；E0277 把 future 用 `pin!` 或 `Box::pin` 钉住；E0733 递归处写 `Box::pin(f(..)).await`。

> 🔍 想不起名字时：tokio 里 `tokio::spawn` 报 `future cannot be sent between threads safely` 通常是跨 `.await` 持有了 `Rc`、`RefCell` 引用或 `std::sync::MutexGuard`。这条错误在本章的 demo 里出现过（`a17_mutex`、`a17_local_set`），但本次没有以 rustc 复现完整输出 [未验证]。

## 常见 panic

下面这些 panic 来自 demo 文件头的说明，本次运行没有截取完整的 panic 文本，文字部分标 [未验证]：

- **忘了 `enable_all()`**：`tokio::time::sleep` 会 panic，提示 time driver 没有启用（[`a17_hello_runtime`](../lab-ext/src/bin/a17_hello_runtime.rs) 的试验 5）[未验证]。
- **在运行时线程里 `block_on`**：tokio 报 `Cannot start a runtime from within a runtime` [未验证]。
- **在 async 里 `blocking_recv`**：panic，信息大意是不能在运行时里阻塞当前线程 [未验证]。
- **`select!` 所有分支都被禁用又没有 `else`**：panic，信息大意是 “all branches are disabled and there is no else branch”（[`a17_select_cancel`](../lab-ext/src/bin/a17_select_cancel.rs) 的试验 4）[未验证]。
- **`interval(Duration::ZERO)`**：panic，信息大意是周期必须非零（[`a17_timeout_interval`](../lab-ext/src/bin/a17_timeout_interval.rs) 的试验 4）[未验证]。

## 动手实验

每个 demo 都是自己结束、不联网的。按顺序跑一遍最合适：

```text
cargo run -p lab --bin c17_future_is_lazy
cargo run -p lab --bin c17_state_machine
cargo run -p lab --bin c17_mini_executor
cargo run -p lab --bin c17_manual_join_select
cargo run -p lab --bin c17_pin_unpin
cargo run -p lab --bin c17_async_traits
cargo run -p lab --bin c17_stream_trait
cargo run -p lab-ext --bin a17_hello_runtime
cargo run -p lab-ext --bin a17_trpl_equiv
cargo run -p lab-ext --bin a17_spawn_join
cargo run -p lab-ext --bin a17_select_cancel
cargo run -p lab-ext --bin a17_timeout_interval
cargo run -p lab-ext --bin a17_channels
cargo run -p lab-ext --bin a17_mutex
cargo run -p lab-ext --bin a17_blocking
cargo run -p lab-ext --bin a17_streams
cargo run -p lab-ext --bin a17_shutdown
cargo run -p lab-ext --bin a17_echo_tcp
cargo run -p lab-ext --bin a17_fs
cargo run -p lab-ext --bin a17_async_recursion_box
cargo run -p lab-ext --bin a17_threads_vs_async
cargo run -p lab-ext --bin a17_bridge_threads
cargo run -p lab-ext --bin a17_local_set
cargo run -p lab-ext --bin a17_p_crawler_sim
```

建议的改动（每个 demo 的文件头里都有完整的“试着改改”列表）：

1. 在 `c17_mini_executor` 的 `yield_now` 里注释掉 `wake_by_ref`，观察执行器在几秒后 panic（demo 文件头的说明，本次未验证）。
2. 在 `a17_trpl_equiv` 里删掉 `drop(tx)` 那一类语句，观察接收循环永远不结束。
3. 在 `a17_blocking` 的 `[1]` 里把 `std::thread::sleep` 换成 `tokio::time::sleep`，比较心跳间隔。
4. 在 `a17_threads_vs_async` 里把 `N_THREADS` 改到 10000，观察线程版的创建时间与内存变化。
5. 在 `a17_p_crawler_sim` 里调小 `Semaphore` 的许可数，观察 `最大并发` 的变化。

## 自测题

**Q1：为什么 `async fn main` 不能直接编译？**

<details>
<summary>答案</summary>

`async fn main` 返回一个 future，必须有人 poll 它；而 `main` 是程序入口，前面没有调用方。所以需要一个运行时（`#[tokio::main]` 或手写的 `block_on`）来驱动它。编译器报 E0752。

</details>

**Q2：`handle.await` 的返回类型是什么？任务 panic 时会怎样？**

<details>
<summary>答案</summary>

tokio 的 `JoinHandle<T>` 返回 `Result<T, JoinError>`。任务 panic 时，`.await` 得到 `Err`，`is_panic()` 为真，程序不会因此崩溃。

</details>

**Q3：为什么 channel 的接收循环要等所有发送端都被 drop？**

<details>
<summary>答案</summary>

`recv()` 只在所有 `Sender` 都 drop 后返回 `None`。这就是 `async move` 块要拿走 `tx` 的原因：块结束时 `tx` 被 drop，循环才能结束。

</details>

**Q4：`join_all` 的结果按什么顺序排列？**

<details>
<summary>答案</summary>

按输入顺序。完成顺序只影响什么时候返回，不影响结果的位置。demo `[6]` 中先完成的是第 1 个，但结果是 `[100, 200, 300]`。

</details>

**Q5：`select` 的输家会发生什么？**

<details>
<summary>答案</summary>

输家的 future 被直接 drop，它剩下的代码不再执行，它持有的守卫会运行 `Drop`。在 Rust 里取消一个 future 就是 drop 它。

</details>

**Q6：`buffered(n)` 和 `buffer_unordered(n)` 有什么区别？**

<details>
<summary>答案</summary>

两者都同时最多跑 n 个。`buffered` 按输入顺序交付结果，前面慢的会挡住后面已完成的；`buffer_unordered` 谁先完成谁先交付，吞吐更好，但顺序不确定。

</details>

**Q7：在 async 任务里调用 `std::thread::sleep(200ms)` 会怎样？**

<details>
<summary>答案</summary>

它会阻塞当前工作线程 200ms，同一根线程上的其他任务全部停下，`a17_blocking` 的 `[1]` 测得心跳间隔至少 200ms。应改用 `tokio::time::sleep`，或者把同步工作放进 `spawn_blocking`。

</details>

**Q8：`Box::pin` 解决的是哪两类问题？**

<details>
<summary>答案</summary>

一是 async 递归：递归的 future 大小无限，`Box::pin` 把它放到堆上，只占一个指针（E0733）。二是类型擦除：把不同类型的 future 放进同一个 `Vec`，`Pin<Box<dyn Future>>` 同时满足 `Unpin` 与 dyn 兼容的需要。

</details>

**Q9：为什么 trait 里的 `async fn` 不能用作 `dyn Trait`？**

<details>
<summary>答案</summary>

`async fn` 的返回类型是每个实现各自的 opaque 类型，编译器没法为它生成统一的 vtable，所以 trait 不是 dyn 兼容的（E0038）。要用 trait 对象，手写返回 `Pin<Box<dyn Future<Output = T> + Send + 'a>>` 的方法。

</details>

**Q10：手写 future 为什么必须保证将来会 wake？**

<details>
<summary>答案</summary>

返回 `Pending` 之后，运行时只会在收到 wake 时才再次 poll 它。如果没有人调用 `waker.wake()`，任务永远停在 `Pending`，这叫丢失唤醒。`c17_mini_executor` 的试验 1 演示了这一点。

</details>

## 关键词索引

- `async` / `.await`：17.1
- `AsyncFn` / `AsyncFnMut` / `AsyncFnOnce`：17.5
- `Box::pin`：17.3、17.5
- `broadcast`、`mpsc`、`oneshot`、`watch`：见 [`a17_channels`](../lab-ext/src/bin/a17_channels.rs)
- `buffer_unordered` / `buffered`：17.4
- `Context`：17.5
- `E0038`、`E0277`（Unpin）、`E0733`：常见编译错误
- `Future`：17.1、17.5
- `FuturesUnordered`：17.4
- `JoinError` / `JoinHandle` / `JoinSet`：17.2、17.3
- `join!` / `join_all` / `try_join!`：17.3
- `LocalSet`：17.6
- `pin!`：17.5
- `Pin` / `Unpin`：17.5
- `Poll`：17.5
- `select!` / `select`：17.1、17.3
- `spawn` / `spawn_blocking`：17.2
- `Stream` / `StreamExt`：17.4
- `timeout`：17.3
- `trpl`：17.1
- `Waker`：17.5、17.6
- `yield_now`：17.2

## 扩展阅读

- 官方书第 17 章：<https://doc.rust-lang.org/book/ch17-00-async-await.html>
- Rust 异步编程手册（async book）：<https://rust-lang.github.io/async-book/>
- 标准库 `std::future::Future`、`std::pin`、`std::task`：<https://doc.rust-lang.org/std/future/trait.Future.html>
- tokio 教程：<https://tokio.rs/tokio/tutorial>
- `futures` crate 文档（`StreamExt`、`join_all`、`select`）：<https://docs.rs/futures>
