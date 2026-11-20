# 第 16 章：无畏并发（Fearless Concurrency）

> 对应官方：[Ch16 Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html)、[16.1 Threads](https://doc.rust-lang.org/book/ch16-01-threads.html)、[16.2 Message Passing](https://doc.rust-lang.org/book/ch16-02-message-passing.html)、[16.3 Shared-State Concurrency](https://doc.rust-lang.org/book/ch16-03-shared-state.html)、[16.4 Send and Sync](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html)；延伸：[std::thread](https://doc.rust-lang.org/std/thread/)、[std::sync](https://doc.rust-lang.org/std/sync/)、[Rustonomicon: Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html)、[Rust Atomics and Locks](https://marabos.nl/atomics/)
> 配套演示（都在仓库根目录运行）：
> - 线程：`cargo run -p lab --bin c16_thread_spawn_join`、`c16_thread_move_closure`、`c16_thread_scope`、`c16_thread_builder_panic`、`c16_thread_park`
> - 通道：`c16_mpsc_basic`、`c16_mpsc_multi_producer`、`c16_sync_channel`、`c16_channel_disconnect`
> - 锁与同步原语：`c16_mutex_basic`、`c16_mutex_arc_counter`、`c16_mutex_poison`、`c16_rwlock`、`c16_condvar`、`c16_barrier`、`c16_once_lazy`
> - 原子与内存序：`c16_atomics_counter`、`c16_atomics_ordering`、`c16_stop_flag`
> - 陷阱：`c16_race_condition`、`c16_deadlock_trylock`、`c16_lock_granularity`
> - Send / Sync：`c16_send_sync`；线程局部：`c16_thread_local`
> - 模式与综合：`c16_actor`、`c16_fork_join`、`c16_pipeline`、旗舰 `cargo run -p lab --bin p02_worker_pool`、`cargo run -p lab-ext --bin e16_rayon`
>
> 难度：进阶 ｜ 阅读时间：约 150 分钟（内容很多，建议分三次：①线程+通道 ②锁+原子 ③Send/Sync+综合）
>
> 上一篇：[智能指针](ch15-smart-pointers.md) ｜ 下一篇：[异步编程](ch17-async.md)

## 本章你会学到

- 线程（thread）是什么、`thread::spawn` / `JoinHandle` / `join`、`move` 闭包为什么几乎总是必需的
- 作用域线程 `thread::scope`：不用 `Arc`、不用 `move`，直接借用局部变量
- `thread::Builder`（线程名、栈大小）、线程里 panic 会发生什么、`park/unpark`、`available_parallelism`
- 消息传递：`mpsc::channel`、所有权随消息转移、多生产者、`sync_channel`（有界/背压/rendezvous）、通道的「断开」语义
- 共享状态：`Mutex<T>`、`Arc<T>`、`RwLock`、`Condvar`、`Barrier`、中毒（poisoning）、死锁、锁的粒度
- `Once` / `OnceLock` / `LazyLock`、原子类型 `Atomic*` 与内存序（`Ordering`）、停止标志
- **数据竞争（data race）和竞态条件（race condition）不是一回事**：Rust 只防前者
- `Send` 与 `Sync` 到底是什么，哪些类型不是，怎样（以及什么时候）手动 `unsafe impl`
- `thread_local!`、Actor 风格（线程独占状态 + 命令通道）、fork-join、流水线、线程池
- 对照 Swift/ObjC（GCD、`NSLock`、`actor`、`Sendable`）、Java、Go 的做法，以及什么时候该换 async（第 17 章）

> 🧠 对比：如果你来自 iOS，把这一章当作「**不靠 GCD 队列的并发**」来读。GCD 帮你管理线程池，让你只提交 block；Rust 标准库给你的是更底层的积木（真正的 OS 线程 + 锁 + 通道），**编译器负责检查你搭积木的方式是否线程安全**。Swift 5.5+ 的 `Sendable` / `actor` 检查和 Rust 的 `Send` / 所有权检查是同一思路，只是 Rust 从第一天起就是强制的。

---

## 16.0 引言：无畏并发（Fearless Concurrency）

**并发（concurrent）**：程序的不同部分各自独立地推进（可能只是轮流占用一个核）。**并行（parallel）**：不同部分真的在不同的核上**同时**运行。官方这一章把两者混着叫「并发」，我们也一样；第 17 章讲 async 时才会再区分。

为什么要并发？利用多核加速计算、不让慢操作（IO、等待）卡住其他工作。代价是**新的错误类型**：

| 问题 | 意思 | 其他语言里的后果 |
|---|---|---|
| 数据竞争（data race） | 两个线程无同步地访问同一内存，其中至少一个在写 | C/C++ 未定义行为；Java/Go 读到撕裂/过期的值 |
| 竞态条件（race condition） | 结果取决于线程执行的先后顺序（逻辑错误） | 所有语言都会有 |
| 死锁（deadlock） | 线程互相等待对方释放资源，谁也走不了 | 所有语言都会有 |
| 只在特定时序下出现的 bug | 本地跑一万次都正常，上线才出错 | 噩梦 |

Rust 团队最初以为「内存安全」和「并发安全」是两个问题，要用两套机制解决。后来发现：**所有权（ownership）+ 类型系统**两件工具恰好同时解决了两者。很多并发错误变成了**编译错误**而不是运行时的诡异现象——这就是「无畏并发」。

具体地说，Rust 在编译期保证：

- 一个值同一时刻要么有**多个只读引用**，要么有**一个可写引用**（借用规则）→ 不会有两个线程同时写同一块数据；
- 能跨线程移动的类型必须实现 `Send`，能跨线程共享引用的类型必须实现 `Sync`（16.4）→ 把 `Rc` 送到别的线程会编译失败；
- 想共享可变数据，必须通过 `Mutex` / `RwLock` / 原子类型这类**提供同步**的类型，裸的共享可变状态根本过不了编译。

> ⚠️ 坑：「无畏」**不等于**「不会出并发 bug」。Rust 保证的是**没有数据竞争**（以及内存安全）；**死锁、竞态条件（逻辑竞争）、饥饿、活锁**依然可能发生，编译器管不了。本章专门有几节讲这些（见 [死锁](#死锁deadlock) 和 [数据竞争 vs 竞态条件](#数据竞争-vs-竞态条件)）。

### Rust 的线程模型：1:1

标准库用 **1:1 模型**：一个 Rust 线程 = 一个操作系统（OS）线程（macOS 上就是 pthread）。创建线程要付出系统调用和栈内存的成本（默认约 2 MiB 虚拟栈），线程之间切换由操作系统调度。

不同语言的线程模型对比：

| 语言 | 模型 | 备注 |
|---|---|---|
| Rust `std::thread` | 1:1 OS 线程 | 想要别的模型用 async（第 17 章）或第三方 crate |
| Java（21 之前） | 1:1 | Java 21 虚拟线程是 M:N |
| Go | M:N（goroutine 由运行时调度到少量 OS 线程上） | 开销很小，但有运行时 |
| Swift / ObjC（GCD） | 线程池 + 队列 | 你不直接管理线程，只提交任务 |
| Python | 1:1，但有 GIL，同一时刻只有一个线程跑 Python 字节码 | CPU 密集任务用多进程 |
| JavaScript | 单线程事件循环 + Worker | Worker 之间只能消息传递 |

> 🧠 对比：Rust 没有内置运行时，也没有 GCD 那样的全局线程池。「提交任务给线程池」这件事在 Rust 里是**库**干的：自己写（本章 `p02_worker_pool`）、用 [`rayon`](https://docs.rs/rayon)（数据并行，`e16_rayon`）、或用 `tokio`（异步任务，第 17 章）。

### 线程 vs 进程

| | 线程（thread） | 进程（process） |
|---|---|---|
| 内存 | 同一进程内共享地址空间 | 各自独立，需要 IPC（管道、socket、共享内存）通信 |
| 创建成本 | 较低 | 较高 |
| 崩溃影响 | 线程 panic 只影响自己（`join` 得到 `Err`）；但内存损坏/`abort` 会带走整个进程 | 一个进程崩溃不影响别的进程 |
| Rust 里 | `std::thread` | `std::process::Command`（第 12 章附近、`x02-std-tour.md`） |

选择：需要**隔离**（插件、不可信代码、可能崩溃的第三方库）→ 进程；需要**共享内存、低延迟通信** → 线程。

### 并发工具箱一览

本章按「从简单到复杂」介绍这些工具，先看全局，后面各节逐个展开：

| 想做什么 | 首选工具 | 在哪一节 |
|---|---|---|
| 让一件事在后台跑，最后拿结果 | `thread::spawn` + `join` | 16.1 |
| 并行处理一个切片/数组，借用局部数据 | `thread::scope` | 16.1 |
| 线程之间传数据 | `mpsc::channel` / `sync_channel` | 16.2 |
| 多个线程读写同一个值 | `Arc<Mutex<T>>` / `Arc<RwLock<T>>` | 16.3 |
| 只是一个计数器/标志 | `Atomic*` | 16.3 |
| 等某个条件成立 | `Condvar`（或通道） | 16.3 |
| 全局只初始化一次 | `LazyLock` / `OnceLock` | 16.3 |
| 每个线程一份 | `thread_local!` | 16.3 |
| 数据并行（`iter` → `par_iter`） | `rayon`（第三方） | 16.5 |
| 成千上万个 IO 任务 | `async` + `tokio`（第三方） | 第 17 章 |

---

## 16.1 用线程同时运行代码（Using Threads to Run Code Simultaneously）

> 配套演示：`c16_thread_spawn_join`、`c16_thread_move_closure`、`c16_thread_scope`、`c16_thread_builder_panic`、`c16_thread_park`

### 用 spawn 创建新线程（Creating a New Thread with spawn）

`thread::spawn` 接收一个闭包，在新线程里运行它，**立刻**返回一个 `JoinHandle<T>`，不会等线程跑完。

```rust
use std::thread;
use std::time::Duration;

fn main() {
    thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {i} from the spawned thread!");
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..5 {
        println!("hi number {i} from the main thread!");
        thread::sleep(Duration::from_millis(1));
    }
}
```

一次典型的输出（**每次运行都可能不同**，下面是官方书里的样子；你可能只看到主线程的输出）：

```text
hi number 1 from the main thread!
hi number 1 from the spawned thread!
hi number 2 from the main thread!
hi number 2 from the spawned thread!
hi number 3 from the main thread!
hi number 3 from the spawned thread!
hi number 4 from the main thread!
hi number 4 from the spawned thread!
hi number 5 from the spawned thread!
```

三件事要记住：

1. **线程间的执行顺序由操作系统决定**，没有任何保证。`thread::sleep` 只是让出时间片，不是同步手段。
2. **主线程结束 = 整个进程结束**。子线程说好打印到 9，结果打印到 5 就被带走了。
3. 上面的子线程甚至**可能一行都没来得及打印**。

> 🧠 对比：这和 C/Java 的 `main` 返回就退出进程一致（Java 里的非守护线程除外：JVM 会等所有非守护线程结束；Rust 没有「守护线程/非守护线程」之分，**所有 spawn 的线程都是「守护」性质**）。Swift 的 `Thread.detachNewThread` / GCD 全局队列的任务同样不会阻止进程退出。

> 💡 小知识：丢掉 `JoinHandle` 不会终止线程，只是「分离」（detach）：线程继续跑，但没人能等它或拿它的返回值了。`c16_thread_spawn_join` 的步骤 7 演示了没 join 的线程被进程退出带走。

### 用 join 等待线程结束（Waiting for All Threads to Finish）

`spawn` 返回的 `JoinHandle<T>` 是**拥有所有权的值**；对它调用 `join()` 会**阻塞当前线程**，直到对应线程结束，并返回 `Result<T, Box<dyn Any + Send>>`——`Ok` 里是子线程闭包的返回值。

```rust
use std::thread;
use std::time::Duration;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {i} from the spawned thread!");
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..5 {
        println!("hi number {i} from the main thread!");
        thread::sleep(Duration::from_millis(1));
    }

    handle.join().unwrap(); // 主线程在这里等子线程跑完
}
```

现在子线程一定会打印完 1..9，两个循环的输出交错出现（顺序仍不固定）。

#### join 放在哪里很重要

把 `handle.join().unwrap()` 挪到主线程循环**之前**，主线程会先等子线程全部跑完：

```rust
use std::thread;
use std::time::Duration;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("hi number {i} from the spawned thread!");
            thread::sleep(Duration::from_millis(1));
        }
    });

    handle.join().unwrap(); // ← 先 join：之后的输出不会和子线程交错

    for i in 1..=3 {
        println!("hi number {i} from the main thread!");
        thread::sleep(Duration::from_millis(1));
    }
}
```

```text
hi number 1 from the spawned thread!
hi number 2 from the spawned thread!
hi number 3 from the spawned thread!
hi number 1 from the main thread!
hi number 2 from the main thread!
hi number 3 from the main thread!
```

这个差别不只是输出顺序，更是**性能**问题：`spawn` 之后马上 `join` 等于白白开了线程。`c16_thread_spawn_join` 的步骤 2 用两个各睡 100ms 的线程实测：

```text
串行（spawn 后立刻 join）耗时 ≥ 200ms ? true
并行（先 spawn 再 join）比串行快 ? true
```

正确的批量写法：**先把所有线程都 spawn 出去，收集到 `Vec<JoinHandle<T>>`，再统一 join**：

```rust
use std::thread;

fn main() {
    let handles: Vec<thread::JoinHandle<u64>> = (1..=4u64)
        .map(|n| thread::spawn(move || n * n)) // 先全部 spawn
        .collect();

    // 再依次 join：结果顺序 = spawn 顺序，和谁先跑完无关
    let results: Vec<u64> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!("{results:?}");
    assert_eq!(results, [1, 4, 9, 16]);
}
```

```text
[1, 4, 9, 16]
```

> ⚠️ 坑：`join` 取走 `self`——**一个 `JoinHandle` 只能 join 一次**。再 join 就是 E0382：
>
> ```rust,compile_fail,E0382
> use std::thread;
>
> fn main() {
>     let handle = thread::spawn(|| 1 + 1);
>     let a = handle.join();
>     let b = handle.join();
>     println!("{a:?} {b:?}");
> }
> ```
>
> ```text
> error[E0382]: use of moved value: `handle`
>    --> src/main.rs:6:13
>     |
>   4 |     let handle = thread::spawn(|| 1 + 1);
>     |         ------ move occurs because `handle` has type `JoinHandle<i32>`, which does not implement the `Copy` trait
>   5 |     let a = handle.join();
>     |                    ------ `handle` moved due to this method call
>   6 |     let b = handle.join();
>     |             ^^^^^^ value used here after move
>     |
> note: `JoinHandle::<T>::join` takes ownership of the receiver `self`, which moves `handle`
> ```

`is_finished()` 可以在**不阻塞**的情况下问线程是否已经结束；对已结束的线程 `join` 会立刻返回：

```rust
use std::thread;
use std::time::Duration;

fn main() {
    let handle = thread::spawn(|| thread::sleep(Duration::from_millis(60)));
    println!("刚 spawn 完, is_finished = {}", handle.is_finished()); // false
    thread::sleep(Duration::from_millis(200));
    println!("200ms 后,    is_finished = {}", handle.is_finished()); // true
    handle.join().unwrap();
}
```

> 🔍 想不起名字时：「等线程结束」= `JoinHandle::join`；「线程是否结束」= `is_finished`；「线程返回值」= `join()` 返回的 `Result<T, _>`；Java 里的 `Thread.join()` / `Future.get()`、Go 的 `sync.WaitGroup`、Swift 的 `DispatchGroup.wait()` 对应的都是它。

### 在线程里使用 move 闭包（Using move Closures with Threads）

在子线程里使用主线程的变量，闭包必须**捕获**它们。默认情况下闭包按需要**借用**（只读用到就借 `&`），但 `thread::spawn` 无法知道子线程会活多久，所以不允许借用局部变量。看官方的例子：

```rust,compile_fail,E0373
use std::thread;

fn main() {
    let v = vec![1, 2, 3];

    let handle = thread::spawn(|| {
        println!("Here's a vector: {v:?}");
    });

    handle.join().unwrap();
}
```

```text
error[E0373]: closure may outlive the current function, but it borrows `v`, which is owned by the current function
 --> src/main.rs:6:32
  |
6 |     let handle = thread::spawn(|| {
  |                                ^^ may outlive borrowed value `v`
7 |         println!("Here's a vector: {v:?}");
  |                                     - `v` is borrowed here
  |
note: function requires argument type to outlive `'static`
 --> src/main.rs:6:18
  |
6 |       let handle = thread::spawn(|| {
  |  __________________^
7 | |         println!("Here's a vector: {v:?}");
8 | |     });
  | |______^
help: to force the closure to take ownership of `v` (and any other referenced variables), use the `move` keyword
  |
6 |     let handle = thread::spawn(move || {
  |                                ++++
```

编译器不知道子线程要活多久，如果允许借用，主线程完全可能在子线程用到 `v` 之前就 `drop(v)`（官方的 Listing 16-4）。这里 `thread::spawn` 的签名要求闭包是 `'static`——它里面不能含有对局部变量的引用。

加上 `move`，闭包**取得所用变量的所有权**：

```rust
use std::thread;

fn main() {
    let v = vec![1, 2, 3];

    let handle = thread::spawn(move || {
        println!("Here's a vector: {v:?}"); // v 现在属于这个闭包（也就是这个线程）
    });

    handle.join().unwrap();
}
```

`move` 并没有「绕过」所有权规则。如果在 `move` 之后主线程还想用 `v`，规则照样生效：

```rust,compile_fail,E0382
use std::thread;

fn main() {
    let v = vec![1, 2, 3];

    let handle = thread::spawn(move || {
        println!("Here's a vector: {v:?}");
    });

    drop(v); // oh no!

    handle.join().unwrap();
}
```

```text
error[E0382]: use of moved value: `v`
  --> src/main.rs:10:10
   |
 4 |     let v = vec![1, 2, 3];
   |         - move occurs because `v` has type `Vec<i32>`, which does not implement the `Copy` trait
 5 |
 6 |     let handle = thread::spawn(move || {
   |                                ------- value moved into closure here
 7 |         println!("Here's a vector: {v:?}");
   |                                     - variable moved due to use in closure
...
10 |     drop(v); // oh no!
   |          ^ value used here after move
   |
help: consider cloning the value before moving it into the closure
```

这就是 Rust 的好处：**同一份所有权规则，在单线程里防悬垂引用，在多线程里防数据竞争**。

下面把 `move` 的几种常见形态一次说清（演示：`c16_thread_move_closure`）：

**1. 想继续使用？先 `clone`，再 move 那份拷贝。**

```rust
use std::thread;

fn main() {
    let v = vec![10, 20, 30];
    let v_for_thread = v.clone();
    let handle = thread::spawn(move || {
        let sum: i32 = v_for_thread.iter().sum();
        println!("子线程算出 sum = {sum}");
    });
    handle.join().unwrap();
    println!("主线程仍然拥有自己的 v = {v:?}");
}
```

**2. `Copy` 类型被 move 时是拷贝**，原变量还能用：

```rust
use std::thread;

fn main() {
    let x = 5;
    let handle = thread::spawn(move || x * 2);
    println!("子线程返回 {}, 主线程的 x 仍然是 {x}", handle.join().unwrap());
}
```

**3. 循环里 spawn：每轮用自己的一份。** 忘了 `clone` 就会在第二轮遇到「value moved into closure in previous iteration of loop」（见 16.3）。

```rust
use std::thread;

fn main() {
    let names = vec![String::from("alice"), String::from("bob")];
    let mut handles = Vec::new();
    for id in 0..3 {
        let names = names.clone(); // 同名遮蔽：每轮循环 clone 一份给这一轮的线程
        handles.push(thread::spawn(move || {
            format!("线程 {id} 看到 {} 个名字: {names:?}", names.len())
        }));
    }
    for h in handles {
        println!("{}", h.join().unwrap());
    }
}
```

**4. 把所有权「还回来」：通过返回值。** 线程里拿到所有权，处理完再 `return`，主线程用 `join()` 取回：

```rust
use std::thread;

fn main() {
    let data = vec![3, 1, 2];
    let handle = thread::spawn(move || {
        let mut data = data;
        data.sort();
        data // 返回 = 所有权通过 join 回到调用者手里
    });
    let sorted = handle.join().unwrap();
    assert_eq!(sorted, [1, 2, 3]);
}
```

**5. 不相交字段捕获（Rust 2021 起）。** `move` 闭包只搬走它**真正用到的字段**，其余字段仍属于主线程：

```rust
use std::thread;

struct Config {
    name: String,
    tags: Vec<String>,
}

fn main() {
    let cfg = Config {
        name: String::from("server"),
        tags: vec![String::from("a"), String::from("b")],
    };
    // 闭包里只用了 cfg.tags，所以 move 只搬走 cfg.tags
    let handle = thread::spawn(move || cfg.tags.len());
    println!("子线程数出 tags 有 {} 个", handle.join().unwrap());
    println!("主线程仍可使用 cfg.name = {:?}", cfg.name);
}
```

> ⚠️ 坑：这个「聪明」的特性有时会坑你：如果你给某个包装类型写了 `unsafe impl Send`，闭包里却写 `wrapper.0.xxx`，闭包只会捕获字段 `wrapper.0`，而不是整个 `wrapper`，包装就白包了。见 16.4 的 `SendPtr`。

**6. `static` / `const` 不用 move**：它们不是局部变量，生命周期天然是 `'static`，不需要被「捕获」：

```rust
use std::thread;

static GREETING: &str = "你好，来自 static";
const LIMIT: usize = 3;

fn main() {
    // 注意：没有 move
    let handle = thread::spawn(|| format!("{GREETING}，LIMIT = {LIMIT}"));
    println!("{}", handle.join().unwrap());
}
```

**7. 多个线程要共享同一份数据？** `move` 一个 `Vec` 只能搬进一个线程。这时用 `Arc`（16.3 详解）给每个线程一个句柄，或者用下一节的 `thread::scope` 直接借用。

> ⚠️ 坑：看到「为了凑出 `&'static` 引用就 `Box::leak`」的写法要警惕。它把内存永久泄漏，只是把编译错误压下去了，却没有解决「谁拥有这份数据」的问题。共享只读数据用 `Arc`，借用局部变量用 `thread::scope`，全局数据用 `static` / `LazyLock`。

> 🧠 对比：Swift 的 `Task { ... }` / `DispatchQueue.async { ... }` 闭包会**自动 retain** 捕获的对象（引用语义），所以你从来没遇到过「闭包借用了会被释放的东西」；代价是循环引用要自己用 `[weak self]` 处理。Rust 把这件事变成了**编译期**所有权检查：要么 move 进去，要么编译不过，不存在悬垂，也不需要 ARC。C++ 的 `std::thread` 要求你自己保证 `[&]` 捕获的东西活得足够久，这正是 Rust 要避免的坑。

### 线程的返回值与 panic（JoinHandle 的 Result）

线程内部的 `panic!` **只会终止这个线程**，不会让整个进程退出（除非 `panic = "abort"`，见下面）。`join()` 返回的 `Result` 里，`Err` 装着 panic 的 payload（`Box<dyn Any + Send>`）。

```rust
use std::thread;

fn main() {
    let h = thread::spawn(|| {
        panic!("字面量消息"); // payload 的类型是 &'static str
    });
    match h.join() {
        Ok(_) => println!("正常结束"),
        Err(payload) => {
            // 用 downcast_ref 把 Box<dyn Any> 转回具体类型
            if let Some(s) = payload.downcast_ref::<&str>() {
                println!("线程 panic 了，消息: {s}");
            }
        }
    }
}
```

`panic!` 的 payload 类型取决于你怎么写：

| 写法 | payload 类型 | 读取方式 |
|---|---|---|
| `panic!("字面量")` | `&'static str` | `downcast_ref::<&str>()` |
| `panic!("带 {x}")` / `panic!("{}", x)` | `String` | `downcast_ref::<String>()` |
| `std::panic::panic_any(42_i32)` | 任意类型 | `downcast_ref::<i32>()` |
| `v[3]` 越界、`unwrap` 失败等标准库 panic | 通常是 `String` | 同上 |

`c16_thread_builder_panic` 的真实输出（panic 的提示打到 **stderr**，所以和 stdout 的内容分开）：

```text
thread 'panic-str' (1890723) panicked at lab/src/bin/c16_thread_builder_panic.rs:75:13:
字面量消息
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
  payload 类型与内容 -> &str: 字面量消息

thread 'panic-fmt' (1890724) panicked at lab/src/bin/c16_thread_builder_panic.rs:85:13:
带格式的消息 code=42
  payload 类型与内容 -> String: 带格式的消息 code=42

thread 'doomed' (1890726) panicked at lab/src/bin/c16_thread_builder_panic.rs:100:14:
index out of bounds: the len is 0 but the index is 3
  doomed.join() 是 Err ? true
  healthy.join() = "健康线程照常完成"
  主线程仍然活着
```

几个要点：

- 一个线程 panic，**其他线程不受影响**，进程继续跑（`doomed` 越界 panic 了，`healthy` 照常完成）。
- panic 发生时栈会**展开（unwind）**：栈上的值照常 `drop`，所以 RAII 守卫、`MutexGuard` 都会被清理（后者会导致锁「中毒」，见 16.3）。

```text
thread 'unwind' (1890736) panicked at lab/src/bin/c16_thread_builder_panic.rs:113:13:
故意的
  [drop] 资源 B 被销毁（线程名: Some("unwind")）
  [drop] 资源 A 被销毁（线程名: Some("unwind")）
```

- 如果你不关心 panic 原因，只想**把 panic 传播到主线程**：`handle.join().unwrap()`（`unwrap` 一个 `Err` 会让主线程也 panic，信息是 `Any { .. }`，不太好看）；想原样重新抛出：`std::panic::resume_unwind(payload)`。
- 想让线程 panic 变成整个进程退出：在 `Cargo.toml` 里设置 `[profile.release] panic = "abort"`。此时没有 unwind，也没有 `join` 的 `Err`。**用了 `abort` 的程序里，线程的 panic 就是进程崩溃**。

> 🛠️ 社区实践：大多数服务端程序不 `join().unwrap()`，而是把 `Err` 记录日志后让线程「重启」或让整个服务退出，取决于业务。线程池（如本章 `p02_worker_pool`）通常在 worker 里 `catch_unwind` 单个任务，让一个任务的 panic 不会带走整个工人线程。

> ⚠️ 坑：`std::process::exit` 和 `abort` 不展开栈，不会运行 `Drop`；`main` 线程 panic 也**不会**等待其他线程。

### 线程名、ID 与 thread::Builder

`thread::spawn` 创建的线程没有名字。想要名字（调试、panic 信息、日志里一目了然）或自定义**栈大小**，用 `thread::Builder`：

```rust
use std::thread;

fn main() {
    println!("主线程名 = {:?}", thread::current().name()); // Some("main")

    let handle = thread::Builder::new()
        .name("worker-1".to_string())
        .stack_size(64 * 1024 * 1024) // 64 MiB：只是预留虚拟地址空间，用多少才占多少物理内存
        .spawn(|| {
            let t = thread::current();
            format!("我是 {:?}", t.name())
        })
        .expect("系统创建线程失败"); // Builder::spawn 返回 io::Result<JoinHandle<_>>

    println!("{}", handle.join().unwrap());
}
```

```text
主线程名 = Some("main")
我是 Some("worker-1")
```

- `thread::current()` 返回当前线程的 `Thread` 句柄，`.name()` 是 `Option<&str>`，`.id()` 是 `ThreadId`（进程内唯一，格式像 `ThreadId(3)`，具体数字不保证）。
- 普通 `thread::spawn(..)` 创建的线程 `name()` 是 `None`；panic 信息里会显示 `<unnamed>`。
- **`Builder::spawn` 返回 `Result`**：系统资源耗尽（线程数上限、内存）时是 `Err`。而 `thread::spawn` 内部就是 `Builder::new().spawn(..).expect("failed to spawn thread")`，失败会直接 panic。写服务时优先用 `Builder` 自己处理错误。
- **栈大小**：新线程默认栈约 2 MiB（环境变量 `RUST_MIN_STACK` 可改）；主线程的栈由操作系统决定（macOS 上 8 MiB）。深递归（解析嵌套很深的 JSON、递归遍历树）可以给专门的线程开更大的栈。栈溢出**不是 panic**，而是整个进程被 `SIGSEGV`/abort，无法 `catch_unwind`。
- 线程名**不要求唯一**，不能包含 `\0`。

`c16_thread_builder_panic` 的步骤 5 在 64 MiB 栈的线程里做了 10 万层递归求和，成功返回 `5000050000`。

> 🔍 想不起名字时：「给线程起名」= `thread::Builder::name`；「调大线程栈」= `Builder::stack_size`；「当前线程是谁」= `thread::current()`；「线程 id」= `ThreadId`；Java 的 `new Thread(group, runnable, name, stackSize)`、pthread 的 `pthread_attr_setstacksize` 对应的是它。

### sleep / yield_now / park / unpark / available_parallelism

这几个小函数组成线程「让出/等待/唤醒」的基本工具箱（演示：`c16_thread_park`）：

| 函数 | 作用 | 注意 |
|---|---|---|
| `thread::sleep(dur)` | 睡**至少** `dur`（不精确，不占 CPU） | 不是同步手段，别靠它保证顺序 |
| `thread::yield_now()` | 提示调度器「让别的线程先跑」 | 只是提示；自旋等待时用，但多数情况应该用通道/Condvar |
| `thread::park()` | 阻塞当前线程，直到有人对它 `unpark`（或虚假唤醒） | **可能虚假唤醒**，必须循环检查条件 |
| `thread.unpark()` | 唤醒目标线程（给它放一枚「令牌」） | 令牌最多一枚，不累加；先 unpark 再 park 不会丢信号 |
| `thread::park_timeout(dur)` | 带超时的 park | |
| `thread::available_parallelism()` | 建议的并行度（≈ 逻辑核数，考虑 cgroup 限制） | 返回 `io::Result<NonZeroUsize>` |

```rust
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

fn main() {
    let ready = Arc::new(AtomicBool::new(false));
    let ready2 = Arc::clone(&ready);
    let waiter = thread::spawn(move || {
        // 必须写成循环：park 可能无缘无故醒来（spurious wakeup），醒来后要重新检查条件
        while !ready2.load(Ordering::Acquire) {
            thread::park();
        }
        println!("[waiter] 条件满足，继续干活");
    });
    thread::sleep(Duration::from_millis(50)); // 让 waiter 先走到 park
    ready.store(true, Ordering::Release); // 先设条件
    waiter.thread().unpark(); // 再叫醒：即使 waiter 还没 park，令牌也会保留
    waiter.join().unwrap();
}
```

`c16_thread_park` 的步骤 5 验证了「令牌最多一枚」：

```text
有令牌时 park 几乎立刻返回（< 30ms）? true
第二次 park_timeout 等满了 50ms ? true      // 连续 unpark 三次，也只攒下一枚令牌
```

> 💡 小知识：`park/unpark` 是 `Mutex`、`Condvar`、通道、`thread::scope` 等所有标准库同步原语底层的基础（macOS 上用 `__ulock`/pthread，Linux 上用 futex）。你日常多半用不到它，但「自己写一个同步原语」或「让后台线程可被立刻唤醒」（见 `c16_stop_flag` 的 `Ticker`）时会用。

> ⚠️ 坑：`thread::sleep` 的精度取决于操作系统，睡的是「至少」这么久；用 `Instant` 计时判断，而不是假设恰好。测试里用 `sleep` 制造先后顺序是脆弱的（负载高时可能失败），本章的 demo 为了「让你看到现象」才用它，并且都标明了。

`available_parallelism` 的典型用法是**决定线程池大小**：

```rust
use std::thread;

fn main() {
    let n = thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    println!("可以开 {n} 个工作线程"); // 数字因机器而异
    assert!(n >= 1);
}
```

> 🛠️ 社区实践：CPU 密集型任务，线程数 ≈ 核数就够了，再多只是增加切换开销；IO 密集型（等网络/磁盘）可以多开，但更好的选择是 async（第 17 章）。`rayon` 默认就按 `available_parallelism` 开线程池。

### 作用域线程 thread::scope

`thread::spawn` 要求闭包 `'static`，所以必须 `move` + `Arc`。如果你**保证子线程在函数返回前一定结束**，借用就是安全的——这正是 `thread::scope`（Rust 1.63 稳定）做的：scope 结束时**自动 join 所有在它里面 spawn 的线程**，因此子线程可以**直接借用局部变量**。

```rust
use std::thread;

fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];
    let label = String::from("切片");
    let (left, right) = numbers.split_at(3);

    thread::scope(|s| {
        // 闭包没有 move：它借用 left / right / label（不可变借用可以被多个线程同时持有）
        s.spawn(|| println!("线程 A: {label}左半 {left:?} 之和 = {}", left.iter().sum::<i32>()));
        s.spawn(|| println!("线程 B: {label}右半 {right:?} 之和 = {}", right.iter().sum::<i32>()));
    }); // ← 到这里 A、B 一定都结束了

    println!("scope 结束，numbers 仍然可用: {numbers:?}");
}
```

```text
线程 A: 切片左半 [1, 2, 3] 之和 = 6
线程 B: 切片右半 [4, 5, 6] 之和 = 15
scope 结束，numbers 仍然可用: [1, 2, 3, 4, 5, 6]
```

（A、B 的打印顺序不保证。）

scope 的要点：

1. **不需要 `'static`，也不需要 `move`/`Arc`**——借用即可。
2. **可变借用也行**，只要不同线程借的是**不相交**的部分（`chunks_mut` / `split_at_mut`）；同一份数据被两个线程可变借用，借用检查器照样报 E0499：

```rust
use std::thread;

fn main() {
    let mut data = vec![1, 2, 3, 4, 5, 6, 7, 8];
    thread::scope(|s| {
        for chunk in data.chunks_mut(3) {
            // chunk: &mut [i32]，各块互不相交，同时可变借用是合法的
            s.spawn(move || {
                for x in chunk.iter_mut() {
                    *x *= 10;
                }
            });
        }
    });
    println!("{data:?}");
    assert_eq!(data, [10, 20, 30, 40, 50, 60, 70, 80]);
}
```

```rust,compile_fail,E0499
use std::thread;

fn main() {
    let mut data = vec![1, 2, 3];
    thread::scope(|s| {
        s.spawn(|| data.push(4));
        s.spawn(|| data.push(5));
    });
    println!("{data:?}");
}
```

```text
error[E0499]: cannot borrow `data` as mutable more than once at a time
   --> src/main.rs:7:17
    |
  5 |     thread::scope(|s| {
    |                    - has type `&'1 Scope<'1, '_>`
  6 |         s.spawn(|| data.push(4));
    |         ------------------------
    |         |       |  |
    |         |       |  first borrow occurs due to use of `data` in closure
    |         |       first mutable borrow occurs here
    |         argument requires that `data` is borrowed for `'1`
  7 |         s.spawn(|| data.push(5));
    |                 ^^ ---- second borrow occurs due to use of `data` in closure
    |                 |
    |                 second mutable borrow occurs here
```

3. **scope 的返回值就是你闭包的返回值**；`s.spawn` 返回 `ScopedJoinHandle`，可以 `join()` 取结果。

```rust
use std::thread;

fn main() {
    let words = ["rust", "swift", "objective-c"];
    let total_len = thread::scope(|s| {
        let handles: Vec<_> = words.iter().map(|w| s.spawn(move || w.len())).collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum::<usize>()
    });
    println!("三个词的总长度 = {total_len}"); // 4 + 5 + 11 = 20
}
```

4. **没手动 join 的线程如果 panic，scope 结束时会 panic**（消息是 `a scoped thread panicked`）；自己 `join` 了就拿到 `Err`，scope 本身正常返回。

```rust
use std::panic::{self, AssertUnwindSafe};
use std::thread;

fn main() {
    panic::set_hook(Box::new(|_| {})); // 静音，让输出干净
    let outcome = panic::catch_unwind(AssertUnwindSafe(|| {
        thread::scope(|s| {
            s.spawn(|| panic!("子线程出事了")); // 没保存 handle，也没 join
        });
    }));
    let payload = outcome.unwrap_err();
    println!("scope 自己 panic 了: {:?}", payload.downcast_ref::<&str>());
    // 输出: scope 自己 panic 了: Some("a scoped thread panicked")
}
```

5. scope 里同样可以**共享 `Mutex` / 原子变量而不用 `Arc`**，线程结束后还能 `into_inner` 把值拿回来（`c16_thread_scope` 步骤 6）；也可以**嵌套** spawn（`s` 本身是 `&Scope`，可以被拷进子线程再 spawn）。
6. `Builder::spawn_scoped(s, closure)` 是 scope 版的 `Builder::spawn`，可以给作用域线程起名字。
7. 作用域线程**仍然要求闭包是 `Send`**：把 `Rc` 借给它，编译器照样拒绝：

```rust,compile_fail,E0277
use std::rc::Rc;
use std::thread;

fn main() {
    let rc = Rc::new(5);
    thread::scope(|s| {
        s.spawn(|| println!("{rc}"));
    });
}
```

```text
error[E0277]: `Rc<i32>` cannot be shared between threads safely
   --> src/main.rs:7:17
    |
  7 |         s.spawn(|| println!("{rc}"));
    |           ----- ^^^^^^^^^^^^^^^^^^^ `Rc<i32>` cannot be shared between threads safely
    |           |
    |           required by a bound introduced by this call
    |
    = help: the trait `Sync` is not implemented for `Rc<i32>`
    = note: required for `&Rc<i32>` to implement `Send`
```

> 🧠 对比：这相当于 Swift 的 `withTaskGroup`（结构化并发：子任务不能比作用域活得久）或 GCD 的 `DispatchGroup` + `wait()`，但**由编译器证明**借用有效，而不是靠你记得 wait。C++ 没有对应物（`std::jthread` 在析构时 join，但借用安全仍靠你自己）。

> 🛠️ 社区实践：2022 年 Rust 1.63 稳定 `thread::scope` 之前，大家用 `crossbeam::scope` 做同样的事；现在能用标准库就不要再引入 `crossbeam` 了。**只要子线程不需要比当前函数活得更久，优先用 `thread::scope`**，写起来比 `spawn` + `Arc` + `move` 简单得多。

> 🔍 想不起名字时：「线程里借用局部变量」= `thread::scope`（scoped threads）；老名字 `crossbeam::scope`、`crossbeam_utils::thread::scope`；Swift 里叫「结构化并发」。

---

## 16.2 用消息传递在线程间转移数据（Message Passing）

> 配套演示：`c16_mpsc_basic`、`c16_mpsc_multi_producer`、`c16_sync_channel`、`c16_channel_disconnect`、`c16_actor`

> 「不要通过共享内存来通信；要通过通信来共享内存。」——Go 社区的口号。Rust 的标准库提供同样的选择：线程之间通过**通道（channel）**发送消息，每份数据同一时刻只有一个线程拥有。

通道有两端：**发送端（transmitter，`tx`）**和**接收端（receiver，`rx`）**。任何一端被丢弃（drop），通道就「关闭」了。

标准库的通道叫 `mpsc`：**m**ultiple **p**roducer, **s**ingle **c**onsumer——可以有很多发送者，但只能有一个接收者。

### 创建通道、发送与接收（Creating a Channel）

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel(); // 返回 (Sender<T>, Receiver<T>)，类型 T 由后面的 send 推断

    thread::spawn(move || {
        let val = String::from("hi");
        tx.send(val).unwrap(); // tx 被 move 进子线程
    });

    let received = rx.recv().unwrap(); // 阻塞，直到收到消息（或通道关闭）
    println!("Got: {received}");
}
```

```text
Got: hi
```

- `mpsc::channel()` 返回元组 `(Sender<T>, Receiver<T>)`，习惯把它们解构成 `tx` / `rx`。
- `tx.send(v)` 返回 `Result<(), SendError<T>>`：如果接收端已经被 drop，发送失败，**值原样还给你**（`SendError(v)`）。
- `rx.recv()` **阻塞**当前线程直到有消息，返回 `Result<T, RecvError>`；所有发送端都 drop 了且队列已空时返回 `Err`。
- `rx.try_recv()` **不阻塞**：立即返回 `Ok(v)`、`Err(Empty)`（暂时没有）或 `Err(Disconnected)`（永远没有了）。
- 通道是**无界**的（`mpsc::channel`），`send` 永远不阻塞，队列可以涨到耗尽内存；想要「有界 + 背压」用 `sync_channel`（后面一节）。

通道的类型参数要能推断出来，否则 E0282：

```rust,compile_fail,E0282
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel(); // 既没有 send 也没有标注类型
    drop(tx);
    drop(rx);
}
```

```text
error[E0282]: type annotations needed
 --> src/main.rs:4:20
  |
4 |     let (tx, rx) = mpsc::channel();
  |                    ^^^^^^^^^^^^^ cannot infer type of the type parameter `T` declared on the function `channel`
  |
help: consider specifying a concrete type for the type parameter `T`
  |
4 |     let (tx, rx) = mpsc::channel::</* Type */>();
  |                                 ++++++++++++++
```

修复：`mpsc::channel::<i32>()` 或 `let (tx, rx): (Sender<i32>, Receiver<i32>) = ...`。

> 🧠 对比：Go 的 `ch := make(chan T)` 可以多发送者**也**可以多接收者，Rust 标准库的 `mpsc` 只能一个接收者（想要多消费者看后面「多消费者」一节）。Swift 里最接近的是 `AsyncStream` 或 `OperationQueue`；Java 的 `BlockingQueue`；ObjC 的 `NSPort` / `dispatch_queue`。

> 🔍 想不起名字时：「线程间发消息」= `std::sync::mpsc`；「阻塞队列」= `channel` / `sync_channel`；第三方的更强版本叫 `crossbeam-channel`、`flume`（见本节末的 🛠️）。

### 通道转移所有权（Transferring Ownership Through Channels）

`send` 会把值 **move** 进通道，发送之后原变量就不能再用了。这是**编译期**防止「发出去以后又改它」的数据竞争：

```rust,compile_fail,E0382
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let val = String::from("hi");
        tx.send(val).unwrap();
        println!("val is {val}"); // ← 发送之后又用
    });

    let received = rx.recv().unwrap();
    println!("Got: {received}");
}
```

```text
error[E0382]: borrow of moved value: `val`
  --> src/main.rs:10:27
   |
 8 |         let val = String::from("hi");
   |             --- move occurs because `val` has type `String`, which does not implement the `Copy` trait
 9 |         tx.send(val).unwrap();
   |                 --- value moved here
10 |         println!("val is {val}");
   |                           ^^^ value borrowed here after move
```

想一想如果允许会怎样：接收线程拿到字符串后修改甚至释放它，发送线程却还在读 `val` → 悬垂指针/数据竞争。Rust 在编译期用所有权挡住了。

> 💡 小知识：发送 `Copy` 类型（整数等）是拷贝，发送者仍可使用原值。发送大对象（`Vec`、`String`、`Box<T>`）只是**移动指针**，不会拷贝整块数据，所以通道传大对象并不贵。

### 发送多个值，把 rx 当迭代器（Sending Multiple Values）

`Receiver<T>` 实现了 `Iterator`（`for x in rx` 等价于不断 `recv()` 直到 `Err`），所以接收端可以直接写成 `for` 循环：

```rust
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        for s in ["one", "two", "three"] {
            tx.send(s.to_string()).unwrap();
            thread::sleep(Duration::from_millis(10)); // 制造「一条条冒出来」的节奏
        }
        // 闭包结束，tx 被 drop → 通道关闭 → 下面的 for 循环结束
    });

    for received in rx {
        println!("Got: {received}");
    }
    println!("循环自然结束：所有发送端都已 drop");
}
```

```text
Got: one
Got: two
Got: three
循环自然结束：所有发送端都已 drop
```

关键：**`for` 循环什么时候结束？当所有 `Sender` 都被 drop 之后**。所以：

- 子线程闭包结束 → 它拿着的 `tx` 被 drop；
- 如果主线程也还握着一个 `tx`（比如 `tx.clone()` 之后忘了 drop 原来那个），循环**永远不会结束**。这是通道使用中最常见的卡死（见下一节）。

三种接收方式：

| 方法 | 阻塞？ | 返回 |
|---|---|---|
| `rx.recv()` | 阻塞直到有消息/关闭 | `Result<T, RecvError>` |
| `rx.try_recv()` | 不阻塞 | `Result<T, TryRecvError>`（`Empty` / `Disconnected`） |
| `rx.recv_timeout(dur)` | 最多等 `dur` | `Result<T, RecvTimeoutError>`（`Timeout` / `Disconnected`） |
| `for x in rx` / `rx.iter()` | 阻塞，直到关闭 | 迭代 `T` |
| `rx.try_iter()` | 不阻塞，只取**当前已有**的 | 迭代 `T`，取空就结束 |

```rust
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel::<i32>();
    println!("{:?}", rx.try_recv()); // Err(Empty)
    tx.send(7).unwrap();
    println!("{:?}", rx.try_recv()); // Ok(7)
    println!("{:?}", rx.try_recv()); // Err(Empty)
}
```

```text
Err(Empty)
Ok(7)
Err(Empty)
```

`try_recv` 适合在**还要做别的事**的循环里轮询（比如游戏主循环、GUI 事件循环：每帧 `try_iter()` 处理完已有的消息再继续画画面）。

### 创建多个生产者（Creating Multiple Producers by Cloning the Transmitter）

`Sender<T>` 实现了 `Clone`：每个生产者线程拿一份克隆。

```rust
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    let tx1 = tx.clone(); // 克隆发送端：指向同一个通道
    thread::spawn(move || {
        for s in ["hi", "from", "the", "thread"] {
            tx1.send(s.to_string()).unwrap();
            thread::sleep(Duration::from_millis(1));
        }
    });

    thread::spawn(move || {
        // 原始的 tx 也被 move 进这个线程，所以主线程不再持有任何发送端
        for s in ["more", "messages", "for", "you"] {
            tx.send(s.to_string()).unwrap();
            thread::sleep(Duration::from_millis(1));
        }
    });

    let mut all: Vec<String> = rx.iter().collect(); // 两个线程都结束后，迭代才会结束
    all.sort(); // 两个线程的消息交错顺序不固定，排序后才稳定
    println!("{all:?}");
    assert_eq!(all.len(), 8);
}
```

两个重要性质（`c16_mpsc_multi_producer` 验证）：

1. **同一个发送者的消息保持先后顺序**，**不同发送者之间交错顺序不确定**。
2. 每个发送端都要 drop，接收端才会看到「通道关闭」。

最常见的写法是「循环里 `clone`，循环后 `drop` 原始 tx」：

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<(usize, u32)>();
    let mut handles = Vec::new();
    for id in 0..3 {
        let tx = tx.clone(); // 每个线程拿自己的一份发送端
        handles.push(thread::spawn(move || {
            for seq in 0..3 {
                tx.send((id, seq)).unwrap();
            }
        }));
    }
    drop(tx); // ★ 关键：主线程手里的原始 tx 也要 drop，否则 rx 永远「还有发送者」
    let mut all: Vec<(usize, u32)> = rx.iter().collect();
    all.sort();
    assert_eq!(all.len(), 9);
    for h in handles {
        h.join().unwrap();
    }
}
```

忘了 `drop(tx)` 会怎样？通道一直「连着」，`recv_timeout` 超时返回 `Timeout` 而不是 `Disconnected`——`c16_mpsc_multi_producer` 的步骤 3 用超时安全地演示（真实程序就是卡死）：

```text
第一次: Ok(1)
第二次: Timeout —— 还有发送端(tx)活着，可能还会来消息
drop(tx) 之后: Disconnected —— 再也不会有消息了
```

> ⚠️ 坑：「循环退不出来」时，**先检查是不是有个 `Sender` 还活着**：主线程里没 drop 的原始 tx、被 move 进某个**永不结束的线程**的 tx、存进了结构体字段的 tx。

### 通道的断开语义与错误类型（Disconnection and Errors）

`c16_channel_disconnect` 把所有情形跑了一遍。规则只有两条：

- **所有 `Sender` 都 drop** → 接收端：已经入队的消息**先被取完**，之后 `recv` 返回 `Err(RecvError)`，迭代器结束。
- **`Receiver` drop** → 发送端：`send` 返回 `Err(SendError(原值))`。

错误类型一览（真实 Display 文本是在 Rust 1.97 上观察到的）：

| 方法 | 错误类型 | 变体 | Display 文本 |
|---|---|---|---|
| `recv()` | `RecvError` | （单元结构） | `receiving on a closed channel` |
| `try_recv()` | `TryRecvError` | `Empty` | `receiving on an empty channel` |
| | | `Disconnected` | `receiving on a closed channel` |
| `recv_timeout(d)` | `RecvTimeoutError` | `Timeout` | `timed out waiting on channel` |
| | | `Disconnected` | `channel is empty and sending half is closed` |
| `send(v)` | `SendError<T>` | `SendError(T)` | `sending on a closed channel` |
| `SyncSender::try_send(v)` | `TrySendError<T>` | `Full(T)` / `Disconnected(T)` | |

```rust
use std::sync::mpsc::{self, RecvTimeoutError, TryRecvError};
use std::time::Duration;

fn main() {
    // 1. 所有 Sender drop：先取完缓冲，再 Err
    let (tx, rx) = mpsc::channel();
    tx.send("a").unwrap();
    tx.send("b").unwrap();
    drop(tx);
    assert_eq!(rx.recv(), Ok("a"));
    assert_eq!(rx.recv(), Ok("b"));
    assert!(rx.recv().is_err()); // RecvError

    // 2. Receiver drop：send 失败，值还给你
    let (tx, rx) = mpsc::channel::<String>();
    drop(rx);
    let err = tx.send(String::from("没人收的信")).unwrap_err();
    assert_eq!(err.0, "没人收的信"); // 原值被还回来
    println!("{err}"); // sending on a closed channel

    // 3. try_recv：Empty 与 Disconnected 的区别
    let (tx, rx) = mpsc::channel::<i32>();
    assert_eq!(rx.try_recv(), Err(TryRecvError::Empty)); // 还有发送者
    drop(tx);
    assert_eq!(rx.try_recv(), Err(TryRecvError::Disconnected)); // 永远没有了

    // 4. recv_timeout
    let (tx, rx) = mpsc::channel::<i32>();
    assert_eq!(rx.recv_timeout(Duration::from_millis(30)), Err(RecvTimeoutError::Timeout));
    drop(tx);
    assert_eq!(rx.recv_timeout(Duration::from_millis(30)), Err(RecvTimeoutError::Disconnected));
}
```

**把「接收端 drop」当作取消信号**是个好用的惯用法：生产者发现 `send` 失败就自己收工，不用额外的停止标志。

```rust
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel::<u32>();
    let producer = thread::spawn(move || {
        let mut sent = 0;
        for i in 0..1000 {
            if tx.send(i).is_err() {
                break; // 对面不要了，别再白忙活
            }
            sent += 1;
            thread::sleep(Duration::from_millis(2));
        }
        sent
    });
    for _ in 0..3 {
        println!("消费者收到 {}", rx.recv().unwrap());
    }
    drop(rx); // 消费者「不想要了」
    let sent = producer.join().unwrap();
    println!("生产者发现断开后停下；发出过的条数 < 1000 ? {}", sent < 1000);
}
```

```text
消费者收到 0
消费者收到 1
消费者收到 2
生产者发现断开后停下；发出过的条数 < 1000 ? true
```

> ⚠️ 坑：对一个已经断开的通道 `rx.recv().unwrap()` 会让线程 panic（`called Result::unwrap() on an Err value: RecvError`）。**在工作线程里，`recv()` 返回 `Err` 通常不是错误，而是「该下班了」**，要用 `match` / `let Ok(x) = ... else { break }` / `for x in rx` 优雅处理，不要 `unwrap`。

> ⚠️ 坑：对一个接收端已被 drop 的通道 `tx.send(v).unwrap()`，同样会 panic。**生产者要决定怎么处理「没人收」**：忽略（`let _ = tx.send(..)`）、停止（`if tx.send(..).is_err() { break }`）、记日志。

### 有界通道 sync_channel：背压与会合（Bounded Channels and Backpressure）

`mpsc::channel()` 无界：生产者比消费者快时，队列无限增长。`mpsc::sync_channel(n)` 创建**有界**通道：队列里最多 `n` 条，**满了 `send` 就阻塞**，直到消费者取走一条。这就是**背压（backpressure）**：慢的消费者自动拖慢生产者，系统的内存占用有上限。

| | `channel()` | `sync_channel(n)` |
|---|---|---|
| 发送端类型 | `Sender<T>` | `SyncSender<T>` |
| 容量 | 无界 | `n` |
| `send` 会阻塞吗 | 从不 | 队列满时 |
| 非阻塞发送 | （不需要） | `try_send` → `Err(TrySendError::Full(v))` |
| 失控风险 | 内存可能耗尽 | 可能因为 `send` 阻塞而死锁（环形依赖时） |

```rust
use std::sync::mpsc::{self, TrySendError};

fn main() {
    let (tx, rx) = mpsc::sync_channel::<i32>(2);
    assert_eq!(tx.try_send(1), Ok(()));
    assert_eq!(tx.try_send(2), Ok(()));
    match tx.try_send(3) {
        Err(TrySendError::Full(v)) => println!("容量 2 已满，{v} 被退回"),
        other => panic!("意外: {other:?}"),
    }
    assert_eq!(rx.recv(), Ok(1)); // 取走一个
    assert_eq!(tx.try_send(3), Ok(())); // 现在有位置了
}
```

`c16_sync_channel` 的步骤 2 用同一个「慢消费者」对比无界与有界（`ITEMS = 20`，`CAP = 2`，消费者每条睡 10ms）：

```text
无界: 生产者几乎瞬间发完（< 消费总时长的一半）? true
无界: 积压最多接近 20 条（> 5 条）? true
有界(cap=2): 生产者被消费者拖慢（耗时 ≥ (ITEMS-CAP-2)×delay）? true
有界(cap=2): 积压不超过 cap+1 = 3 ? true
```

**`sync_channel(0)`：rendezvous（会合）通道**——没有缓冲区，`send` 要一直阻塞到有人 `recv` 才返回，发送和接收「握手」同步。适合需要确认「对方已经拿到了」的场合。

```rust
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    let (tx, rx) = mpsc::sync_channel::<&str>(0);
    let sender = thread::spawn(move || {
        let t = Instant::now();
        tx.send("握手").unwrap(); // 阻塞，直到主线程 recv
        t.elapsed()
    });
    thread::sleep(Duration::from_millis(80)); // 故意晚点接收
    println!("主线程终于 recv: {:?}", rx.recv().unwrap());
    let blocked_for = sender.join().unwrap();
    println!("发送方被阻塞了 ≥ 60ms ? {}", blocked_for >= Duration::from_millis(60));
}
```

```text
主线程终于 recv: "握手"
发送方被阻塞了 ≥ 60ms ? true
```

> 🛠️ 社区实践：任何「生产者—消费者」管线都应该**默认用有界通道**。无界队列是内存泄漏的温床（消费者一旦卡住，生产者把内存吃光）。容量怎么选？从较小的值（几十~几千）开始，用监控观察队列水位。`c16_pipeline` 里所有的级间通道都是 `sync_channel(4)`。

> ⚠️ 坑：有界通道可以因为**环形依赖**死锁：线程 A 往满的通道 X 里 `send`（等 B 取），线程 B 往满的通道 Y 里 `send`（等 A 取），互相等待。设计成**单向流水线**（DAG）就不会。

### 通道里放什么：枚举、闭包、回信地址

**枚举**：用 `enum` 表示「消息协议」，`match` 保证你处理了每一种消息，新增变体编译器会提醒你：

```rust
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

#[derive(Debug)]
enum Msg {
    Text(String),
    Number(i64),
    Quit,
}

fn main() {
    let (tx, rx): (Sender<Msg>, Receiver<Msg>) = mpsc::channel();
    let producer = thread::spawn(move || {
        tx.send(Msg::Text("你好".into())).unwrap();
        tx.send(Msg::Number(42)).unwrap();
        tx.send(Msg::Quit).unwrap();
    });
    loop {
        match rx.recv().unwrap() {
            Msg::Text(s) => println!("文本: {s}"),
            Msg::Number(n) => println!("数字: {n}"),
            Msg::Quit => {
                println!("收到 Quit，退出循环");
                break;
            }
        }
    }
    producer.join().unwrap();
}
```

**闭包**：`Box<dyn FnOnce() + Send>` 是「一个可以在别的线程上执行一次的任务」，线程池就是这个原理（第 21 章 web server、`p02_worker_pool`）：

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    type Job = Box<dyn FnOnce() -> String + Send>;
    let (tx, rx) = mpsc::channel::<Job>();
    let worker = thread::spawn(move || {
        for job in rx {
            println!("worker 执行任务 -> {}", job());
        }
    });
    for i in 1..=3 {
        tx.send(Box::new(move || format!("任务 #{i} 完成"))).unwrap();
    }
    drop(tx); // 关闭通道，worker 的 for 循环才会结束
    worker.join().unwrap();
}
```

```text
worker 执行任务 -> 任务 #1 完成
worker 执行任务 -> 任务 #2 完成
worker 执行任务 -> 任务 #3 完成
```

**回信地址（request/response）**：把一个 `Sender` 放进消息里，对方处理完用它把结果送回来。这是后面 Actor 的基础：

```rust
use std::sync::mpsc::{self, Sender};
use std::thread;

fn main() {
    let (req_tx, req_rx) = mpsc::channel::<(i32, Sender<i32>)>();
    let server = thread::spawn(move || {
        for (n, reply) in req_rx {
            reply.send(n * n).unwrap(); // 每个请求自带一个「回信通道」
        }
    });
    for n in [3, 4, 5] {
        let (reply_tx, reply_rx) = mpsc::channel();
        req_tx.send((n, reply_tx)).unwrap();
        println!("请求 {n} → 响应 {}", reply_rx.recv().unwrap());
    }
    drop(req_tx);
    server.join().unwrap();
}
```

```text
请求 3 → 响应 9
请求 4 → 响应 16
请求 5 → 响应 25
```

### 多个消费者：Receiver 不能 Clone

`mpsc` 是**单**消费者：`Receiver` 没有 `Clone`，也不是 `Sync`（不能多个线程同时 `&rx.recv()`）：

```rust,compile_fail,E0599
use std::sync::mpsc;

fn main() {
    let (_tx, rx) = mpsc::channel::<i32>();
    let rx2 = rx.clone(); // 想要第二个消费者？
    drop(rx2);
}
```

```text
error[E0599]: no method named `clone` found for struct `std::sync::mpsc::Receiver<T>` in the current scope
 --> src/main.rs:5:18
  |
5 |     let rx2 = rx.clone();
  |                  ^^^^^ method not found in `std::sync::mpsc::Receiver<i32>`
```

想要多个 worker 抢同一个队列里的任务，有三条路：

1. **`Arc<Mutex<Receiver<T>>>`**：标准库方案，每个 worker 轮流锁住 Receiver 来 `recv`（官方第 21 章、`p02_worker_pool` 用的就是它）。
2. **每个 worker 一个通道**，由分发者轮流（round-robin）或按 key 分发。
3. **换成多消费者通道**：`crossbeam-channel` / `flume`（见 🛠️）。

```rust
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<u32>();
    let rx = Arc::new(Mutex::new(rx));
    let (done_tx, done_rx) = mpsc::channel::<u32>();
    let mut workers = Vec::new();
    for _id in 0..3 {
        let rx = Arc::clone(&rx);
        let done_tx = done_tx.clone();
        workers.push(thread::spawn(move || {
            loop {
                // 先把「取任务」做完、锁随即释放，再去处理任务
                let msg = rx.lock().unwrap().recv(); // 临时 MutexGuard 在这条语句结束时就 drop 了
                match msg {
                    Ok(n) => done_tx.send(n * 10).unwrap(),
                    Err(_) => break, // 通道关闭 → 收工
                }
            }
        }));
    }
    drop(done_tx);
    for n in 1..=6 {
        tx.send(n).unwrap();
    }
    drop(tx); // 关闭任务通道，worker 们才会退出
    let mut results: Vec<u32> = done_rx.iter().collect();
    results.sort(); // 哪个 worker 处理哪个任务不固定，但结果集合固定
    println!("{results:?}");
    for w in workers {
        w.join().unwrap();
    }
}
```

```text
[10, 20, 30, 40, 50, 60]
```

> ⚠️ 坑（线程池里的经典错误）：写成 `while let Ok(job) = rx.lock().unwrap().recv() { 处理(job) }`，`MutexGuard` 这个临时值会活到**整个循环体结束**——处理任务的时候锁还握在手里，其他 worker 全被挡住，「并行」退化成串行。正确写法是 `let msg = rx.lock().unwrap().recv();`（守卫在分号处释放）再处理。这和 16.3 末尾讲的「临时守卫的存活范围」是同一个坑。

> 🛠️ 社区实践：
> - [`crossbeam-channel`](https://docs.rs/crossbeam-channel)：多生产者**多消费者**、`select!` 同时等多个通道、`bounded` / `unbounded` / `never` / `tick` / `after`，性能也更好。**标准库 mpsc 自 Rust 1.67 起内部就是 crossbeam 的实现**，所以差别主要在功能而不是速度。
> - [`flume`](https://docs.rs/flume)：同样 MPMC，API 更接近标准库，还同时支持同步和 async。
> - 在 `tokio` 里用 `tokio::sync::mpsc` / `oneshot` / `broadcast` / `watch`：它们的 `recv().await` 不阻塞线程（见 [ch17-async.md](ch17-async.md)）。**不要在 async 代码里使用 `std::sync::mpsc` 的阻塞 `recv()`**。
>
> ```rust,ignore
> // crossbeam-channel：多个消费者共享一个 Receiver（Cargo.toml: crossbeam-channel = "0.5"）
> use crossbeam_channel::{bounded, select};
>
> let (tx, rx) = bounded::<u32>(16);
> let rx2 = rx.clone(); // Receiver 可以 Clone！
> std::thread::spawn(move || for job in rx2 { /* worker 1 */ });
> std::thread::spawn(move || for job in rx { /* worker 2 */ });
>
> // select! 同时等多个通道
> select! {
>     recv(rx_a) -> msg => println!("a: {msg:?}"),
>     recv(rx_b) -> msg => println!("b: {msg:?}"),
>     default(std::time::Duration::from_millis(100)) => println!("超时"),
> }
> ```

### Actor 风格：让一个线程独占状态，别人发命令

和 `Arc<Mutex<State>>` 相对的另一种思路是**共享无共享（shared-nothing）**：状态只属于一个线程（普通的局部变量，**没有锁**），其他线程只能通过通道给它发**命令**。这就是 Actor 模型的精神：

- 状态只有一个主人 → 天然没有数据竞争，也没有「两把锁的顺序」问题；
- 命令用 `enum` 表示（编译器检查有没有处理每种命令）；
- 需要结果的命令携带一个**回信 `Sender`**（上面的 request/response）；
- 对外包一层「句柄（handle）」，用普通方法隐藏通道细节，句柄 `Clone` 就是 `Sender::clone`；
- 所有句柄 drop → 通道关闭 → actor 的 `for cmd in rx` 循环自然结束 → 线程退出（还能通过 `join` 返回最终状态）。

`c16_actor` 的核心代码（省略部分细节，完整版见文件）：

```rust
use std::collections::HashMap;
use std::sync::mpsc::{self, Sender};
use std::thread;

enum Cmd {
    Deposit { name: String, amount: i64 },
    Balance { name: String, reply: Sender<i64> },
}

#[derive(Clone)]
struct BankHandle {
    tx: Sender<Cmd>,
}

impl BankHandle {
    fn deposit(&self, name: &str, amount: i64) {
        self.tx.send(Cmd::Deposit { name: name.to_string(), amount }).unwrap();
    }
    fn balance(&self, name: &str) -> i64 {
        let (reply, answer) = mpsc::channel();
        self.tx.send(Cmd::Balance { name: name.to_string(), reply }).unwrap();
        answer.recv().unwrap()
    }
}

fn spawn_bank() -> BankHandle {
    let (tx, rx) = mpsc::channel::<Cmd>();
    thread::spawn(move || {
        // 状态是线程的局部变量：普通 HashMap，没有 Arc、没有 Mutex
        let mut accounts: HashMap<String, i64> = HashMap::new();
        for cmd in rx {
            match cmd {
                Cmd::Deposit { name, amount } => *accounts.entry(name).or_insert(0) += amount,
                Cmd::Balance { name, reply } => {
                    let _ = reply.send(accounts.get(&name).copied().unwrap_or(0));
                }
            }
        }
    });
    BankHandle { tx }
}

fn main() {
    let bank = spawn_bank();
    let clients: Vec<_> = (0..4)
        .map(|_| {
            let bank = bank.clone();
            thread::spawn(move || {
                for _ in 0..250 {
                    bank.deposit("shared", 1);
                }
            })
        })
        .collect();
    for c in clients {
        c.join().unwrap();
    }
    println!("{}", bank.balance("shared")); // 1000：没有锁，也没有丢更新
}
```

```text
1000
```

`c16_actor` 里的完整版还演示了：带 `Result` 的取款、`recv_timeout` 防止永远等回信、`Shutdown` 命令、actor 关闭后句柄返回 `ActorGone`、以及「所有句柄 drop 后 actor 自己退出并通过 `join` 交出最终状态」：

```text
alice 余额 = 100
取 30: Ok(70)
取 500: Err("余额不足：现有 70，要取 500")
4 个线程 × 250 次存款后 shared = 1000
先存 10，取 15: Err("余额不足：现有 10，要取 15")
再存 10，取 15: Ok(5)
actor 线程退出，最终状态: [("alice", 70), ("bob", 50), ("seq", 5), ("shared", 1000)]
actor 关闭后再 deposit: Err(Gone)
```

> 🧠 对比：
> - **Swift**：`actor Bank { var accounts: [String: Int] ... }` 编译器保证同一时刻只有一个任务在 actor 内执行，外部调用 `await bank.deposit(..)`。Rust 里的 Actor 是你自己用线程 + 通道**手搭**的，没有语法糖，但原理一样。
> - **Go**：「confinement」模式——一个 goroutine 持有 map，其他 goroutine 通过 channel 请求它。
> - **Erlang/Elixir**：actor 是整个语言的并发模型（`GenServer`）。
> - **ObjC/GCD**：「用一个串行队列保护状态」（serial `DispatchQueue`），本质一样：把对状态的所有访问**串行化**到一个执行上下文里。

> 🛠️ 社区实践：真实项目里手写 actor 最常用在 async 里（`tokio::spawn` + `mpsc` + `oneshot` 回信），crate 有 [`actix`](https://actix.rs/)、[`ractor`](https://github.com/slawlor/ractor)、[`kameo`](https://github.com/tqwewe/kameo)。同步线程版的 actor 适合「一个资源（硬件设备、数据库连接、单线程的 C 库）必须只被一个线程访问」的场景。

> ⚠️ 坑：actor 的邮箱是 FIFO，**一条命令跑得久，后面的命令都得排队**。别在 actor 里做长时间阻塞操作；需要时把重活派给别的线程。

### 通道 vs 共享状态：怎么选

| | 消息传递（通道/actor） | 共享状态（`Arc<Mutex<T>>`） |
|---|---|---|
| 数据流向 | 清晰的单向/请求响应 | 任何线程随时读写 |
| 所有权 | 随消息转移（天然无竞争） | 共享，靠锁串行 |
| 死锁风险 | 低（但有界通道环形依赖会） | 有（多把锁顺序问题） |
| 适合 | 流水线、任务分发、事件、有明确「主人」的资源 | 小而快的共享计数/缓存/配置，读多写少 |
| 开销 | 每条消息有入队出队成本 | 持锁时间短时更快 |

经验法则：**先考虑通道**（更容易想清楚）；共享的只是一个计数器、一个缓存或一份读多写少的配置时，用锁/原子更直接。两者可以混用。

---

## 16.3 共享状态并发（Shared-State Concurrency）

> 配套演示：`c16_mutex_basic`、`c16_mutex_arc_counter`、`c16_mutex_poison`、`c16_rwlock`、`c16_condvar`、`c16_barrier`、`c16_once_lazy`、`c16_atomics_counter`、`c16_atomics_ordering`、`c16_stop_flag`、`c16_race_condition`、`c16_deadlock_trylock`、`c16_lock_granularity`、`c16_thread_local`

消息传递的另一面：**多个线程访问同一块内存**。通道的所有权是「谁发谁放手」，共享状态则是「大家都能碰，所以必须轮流碰」。Rust 的做法：**共享只能通过同步类型**（`Mutex` / `RwLock` / 原子 / ……），而且**锁把数据包在里面**，你不拿锁就够不到数据。

### 互斥锁 Mutex<T>：一次只让一个线程访问（Controlling Access with Mutexes）

**互斥锁（mutual exclusion，mutex）**：任一时刻只允许一个线程访问数据。想访问先**获取（acquire）锁**，用完**释放（release）锁**。被保护的代码段叫**临界区（critical section）**。

用 C/Java 写的话，锁和它保护的数据是**分开的两个东西**，你得自己记得「访问 `balance` 前先 lock」，忘了也编译得过。Rust 的 `Mutex<T>` 把 `T` **装在锁里面**，不拿到锁就根本碰不到 `T`——忘了加锁是**编译错误**，而不是运行时偶发 bug。更妙的是，**释放锁不用你记**：守卫离开作用域就自动释放（RAII）。

> 🧠 对比：
> | 语言 | 写法 | 谁保证你加了锁 |
> |---|---|---|
> | Rust | `let mut g = m.lock().unwrap(); *g += 1;` | 类型系统（数据在锁里） |
> | Swift/ObjC | `let lock = NSLock(); lock.lock(); defer { lock.unlock() }; balance += 1` / `@synchronized(self) { }` / `os_unfair_lock` / 串行 `DispatchQueue` | 你自己 |
> | Swift 5.5+ | `actor Bank { var balance }` | 编译器（actor 隔离） |
> | Java | `synchronized (this) { balance++; }` / `ReentrantLock` | 你自己 |
> | C++ | `std::lock_guard<std::mutex> g(m); balance++;` | 你自己（锁和数据分开） |
> | Go | `mu.Lock(); defer mu.Unlock()` | 你自己 |
>
> 注意 Rust 的 `Mutex` **不可重入**（同一线程第二次 `lock()` 会死锁或 panic），而 Java 的 `synchronized`/`ReentrantLock` 和 ObjC 的 `NSRecursiveLock` 可重入。

> 🔍 想不起名字时：互斥锁 = `std::sync::Mutex`；读写锁 = `RwLock`；「自旋锁」标准库没有（`c16_atomics_ordering` 手写了一个）；「信号量」标准库没有（用 `Mutex<usize>` + `Condvar`，或 `sync_channel` 当信号量，或 tokio 的 `Semaphore`）；「递归锁」标准库没有（`parking_lot::ReentrantMutex`）。

#### Mutex<T> 的 API（The API of Mutex<T>）

先在单线程里熟悉它（官方 Listing 16-12）：

```rust
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(5); // 注意：不是 `let mut m`——通过 &Mutex 就能修改内部数据（内部可变性）

    {
        let mut num = m.lock().unwrap(); // MutexGuard<i32>
        *num = 6; // DerefMut：解引用后赋值
    } // ← num（守卫）在这里 drop，自动解锁

    println!("m = {m:?}");
}
```

```text
m = Mutex { data: 6, poisoned: false, .. }
```

- `Mutex::new(v)` 创建锁，把 `v` 装进去。它是 `const fn`，所以可以直接写 `static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());`，不需要 `lazy_static`。
- `m.lock()` **阻塞**直到拿到锁，返回 `LockResult<MutexGuard<'_, T>>`——也就是 `Result<MutexGuard<T>, PoisonError<MutexGuard<T>>>`。
  - 为什么要 `Result`？因为锁可能**中毒**（持锁的线程 panic 了），见后面。大多数代码直接 `.unwrap()`，含义是「如果别的线程持锁时 panic 了，我也跟着 panic」。
- `MutexGuard<T>` 是**智能指针**：实现了 `Deref` / `DerefMut`，用起来像 `&mut T`；实现了 `Drop`，离开作用域自动解锁。
- **没有 `unlock()` 方法。** 想提前释放：缩小作用域，或 `drop(guard)`。

```rust,compile_fail,E0599
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(5);
    let g = m.lock().unwrap();
    g.unlock(); // 没有这个方法
}
```

```text
error[E0599]: no method named `unlock` found for struct `std::sync::MutexGuard<'_, {integer}>` in the current scope
 --> src/main.rs:6:7
  |
6 |     g.unlock();
  |       ^^^^^^ method not found in `std::sync::MutexGuard<'_, {integer}>`
```

- 把锁里的值**直接当 `T` 用**也不行，编译器会拦住：`let n: i32 = m;` 是 E0308 `expected i32, found Mutex<{integer}>`——这就是「不拿锁就碰不到数据」。

`c16_mutex_basic` 演示了更多用法，真实输出如下：

```rust
use std::sync::{Mutex, TryLockError};

fn main() {
    let m = Mutex::new(6);

    // 临时守卫：一条语句里拿锁、用完即还（分号处守卫 drop）
    *m.lock().unwrap() += 10;
    println!("+= 10 之后: {}", m.lock().unwrap()); // 16

    // 守卫存活期间，锁一直被占着
    let guard = m.lock().unwrap();
    println!("持锁时 Debug 显示: {m:?}"); // Debug 不会去拿锁，所以不会死锁
    match m.try_lock() {
        Err(TryLockError::WouldBlock) => println!("try_lock => WouldBlock：锁被占着"),
        _ => unreachable!(),
    }
    drop(guard); // 提前释放：没有 unlock()，用 drop
    println!("drop(guard) 之后 try_lock 是否成功: {}", m.try_lock().is_ok());

    // Mutex<Vec<T>>：共享的可变集合
    let list = Mutex::new(vec![1, 2, 3]);
    list.lock().unwrap().push(4);
    {
        let mut g = list.lock().unwrap();
        g.retain(|x| x % 2 == 0);
        g.push(100);
    }
    println!("list = {:?}", list.lock().unwrap()); // [2, 4, 100]

    // get_mut / into_inner：独占时不需要真的加锁
    let mut m2 = Mutex::new(String::from("独占"));
    m2.get_mut().unwrap().push_str("访问"); // &mut Mutex → 编译器已保证没有别人
    let s: String = m2.into_inner().unwrap(); // 消费掉 Mutex，拿回 T
    println!("{s}");
}
```

```text
+= 10 之后: 16
持锁时 Debug 显示: Mutex { data: "<locked>", poisoned: false, .. }
try_lock => WouldBlock：锁被占着
drop(guard) 之后 try_lock 是否成功: true
list = [2, 4, 100]
独占访问
```

> ⚠️ 坑（最常见）：**在同一线程里连续两次 `lock()` 同一把锁**。标准库文档写的是「可能死锁，也可能 panic」，没有保证。典型成因：持有守卫时调用了另一个函数，那个函数里又去 `lock()` 同一把锁。

> ⚠️ 坑：`let _ = m.lock().unwrap();` 的 `_` 模式**不绑定变量**，守卫立刻被 drop，锁**一瞬间就释放了**——你以为锁住了其实没有。要持有守卫，必须给它起名：`let _guard = m.lock().unwrap();`（注意是 `_guard`，不是 `_`）。

> 💡 小知识：`MutexGuard` 不是 `Send`（不能把守卫送到别的线程）：有些操作系统要求「谁加的锁必须由谁解锁」。试图这么做是 E0277：
>
> ```rust,compile_fail,E0277
> use std::sync::Mutex;
> use std::thread;
>
> fn main() {
>     let m = Mutex::new(0);
>     let guard = m.lock().unwrap();
>     thread::spawn(move || {
>         println!("{}", *guard);
>     });
> }
> ```
>
> ```text
> error[E0277]: `std::sync::MutexGuard<'_, i32>` cannot be sent between threads safely
>    --> src/main.rs:7:19
>     |
>   7 |       thread::spawn(move || {
>     |       ------------- ^------
>     |       |             |
>     |  _____|_____________within this `{closure@src/main.rs:7:19: 7:26}`
>     | |     |
>     | |     required by a bound introduced by this call
>   8 | |         println!("{}", *guard);
>   9 | |     });
>     | |_____^ `std::sync::MutexGuard<'_, i32>` cannot be sent between threads safely
>     |
>     = help: within `{closure@src/main.rs:7:19: 7:26}`, the trait `Send` is not implemented for `std::sync::MutexGuard<'_, i32>`
> ```

> 🛠️ 社区实践：
> - 用 `Mutex<Vec<T>>` 之类时，把 `lock()` 写成一条**短语句**：`list.lock().unwrap().push(4);`，守卫当场释放，不容易误持有。
> - 把锁和它保护的数据一起封装进一个结构体（`struct Registry { inner: Mutex<Inner> }`），对外只暴露方法，调用者永远拿不到守卫，也就不会写出「持锁调用回调」这类死锁隐患。

#### 在多个线程间共享 Mutex<T>（Sharing a Mutex<T> Between Multiple Threads）

官方的例子：开 10 个线程，每个给同一个计数器 `+1`。第一次尝试：

```rust,compile_fail,E0382
use std::sync::Mutex;
use std::thread;

fn main() {
    let counter = Mutex::new(0);
    let mut handles = vec![];

    for _ in 0..10 {
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
}
```

```text
error[E0382]: use of moved value: `counter`
  --> src/main.rs:9:36
   |
 5 |     let counter = Mutex::new(0);
   |         ------- move occurs because `counter` has type `std::sync::Mutex<i32>`, which does not implement the `Copy` trait
...
 8 |     for _ in 0..10 {
   |     -------------- inside of this loop
 9 |         let handle = thread::spawn(move || {
   |                                    ^^^^^^^ value moved into closure here, in previous iteration of loop
10 |             let mut num = counter.lock().unwrap();
   |                           ------- use occurs due to use in closure
```

`move` 把 `counter` 搬进了第一个线程，第二轮循环就没有了。我们需要**多个所有者**——第 15 章的 `Rc<T>`？

#### 多线程多所有权（Multiple Ownership with Multiple Threads）

试试 `Rc<Mutex<i32>>`：

```rust,compile_fail,E0277
use std::rc::Rc;
use std::sync::Mutex;
use std::thread;

fn main() {
    let counter = Rc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Rc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
}
```

```text
error[E0277]: `Rc<std::sync::Mutex<i32>>` cannot be sent between threads safely
   --> src/main.rs:11:36
    |
 11 |           let handle = thread::spawn(move || {
    |                        ------------- ^------
    |                        |             |
    |  ______________________|_____________within this `{closure@src/main.rs:11:36: 11:43}`
    | |                      |
    | |                      required by a bound introduced by this call
 12 | |             let mut num = counter.lock().unwrap();
 13 | |             *num += 1;
 14 | |         });
    | |_________^ `Rc<std::sync::Mutex<i32>>` cannot be sent between threads safely
    |
    = help: within `{closure@src/main.rs:11:36: 11:43}`, the trait `Send` is not implemented for `Rc<std::sync::Mutex<i32>>`
note: required because it's used within this closure
note: required by a bound in `spawn`
    |
128 |     F: Send + 'static,
    |        ^^^^ required by this bound in `spawn`
```

关键行：**the trait `Send` is not implemented for `Rc<Mutex<i32>>`**。`Rc<T>` 的引用计数是**普通整数加减**，两个线程同时 `clone` 会让计数出错（泄漏或提前释放）。`Rc` 为单线程优化（不付原子操作的代价），所以编译器**不允许它跨线程**。这就是 16.4 要讲的 `Send` 的作用。

#### 原子引用计数 Arc<T>（Atomic Reference Counting with Arc<T>）

`Arc<T>`（**A**tomically **R**eference **C**ounted）和 `Rc<T>` API 完全一致，但引用计数用**原子操作**，所以可以跨线程；代价是每次 clone/drop 都要一次原子操作，比 `Rc` 慢一点。

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter); // 引用计数 +1，数据不拷贝
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        }); // num（守卫）在这里 drop → 解锁；counter（Arc）也在这里 drop → 计数 -1
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());
    println!("所有线程结束后 strong_count = {}", Arc::strong_count(&counter));
}
```

```text
Result: 10
所有线程结束后 strong_count = 1
```

这就是 `Arc<Mutex<T>>`：**`Arc` 管「谁拥有」，`Mutex` 管「谁在改」**。这是 Rust 里最经典的共享可变状态组合。

`c16_mutex_arc_counter` 里的更多技巧（真实输出）：

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // Arc::strong_count：看引用计数怎么变
    let shared = Arc::new(Mutex::new(0));
    println!("创建后: strong = {}", Arc::strong_count(&shared)); // 1
    let a = Arc::clone(&shared);
    let b = Arc::clone(&shared);
    println!("clone 两次后: strong = {}", Arc::strong_count(&shared)); // 3
    drop((a, b));
    println!("drop 之后: strong = {}", Arc::strong_count(&shared)); // 1

    // Arc<T> 是只读的：写时复制 Arc::make_mut；独占时 Arc::get_mut
    let mut data = Arc::new(vec![1, 2, 3]);
    println!("独占时 get_mut 成功: {}", Arc::get_mut(&mut data).is_some()); // true
    let other = Arc::clone(&data);
    println!("有别人共享时 get_mut 失败: {}", Arc::get_mut(&mut data).is_none()); // true
    Arc::make_mut(&mut data).push(4); // 有共享 → 先克隆一份数据，我的 Arc 指向新副本
    println!("make_mut 之后 data = {data:?}, 另一个句柄仍是 {other:?}");
    println!("两个 Arc 指向同一块内存吗? {}", Arc::ptr_eq(&data, &other)); // false

    // 拿回所有权：Arc::try_unwrap / Arc::into_inner
    let total = Arc::new(Mutex::new(0));
    let hs: Vec<_> = (1..=5)
        .map(|i| {
            let total = Arc::clone(&total);
            thread::spawn(move || *total.lock().unwrap() += i)
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    // 此时只剩主线程这一个 Arc，可以安全地「拆包」：Arc → Mutex → i32
    let value = Arc::try_unwrap(total).expect("还有别人持有 Arc").into_inner().unwrap();
    println!("拆包后的最终值 = {value}"); // 15

    let x = Arc::new(5);
    let y = Arc::clone(&x);
    println!("还有共享时 try_unwrap => {:?}", Arc::try_unwrap(x)); // Err(5)：Arc 原样还给你
    println!("只剩一个时 into_inner => {:?}", Arc::into_inner(y)); // Some(5)
}
```

```text
创建后: strong = 1
clone 两次后: strong = 3
drop 之后: strong = 1
独占时 get_mut 成功: true
有别人共享时 get_mut 失败: true
make_mut 之后 data = [1, 2, 3, 4], 另一个句柄仍是 [1, 2, 3]
两个 Arc 指向同一块内存吗? false
拆包后的最终值 = 15
还有共享时 try_unwrap => Err(5)
只剩一个时 into_inner => Some(5)
```

- **惯用法**：写 `Arc::clone(&a)` 而不是 `a.clone()`，一眼看出这是「只加引用计数」的廉价克隆，而不是深拷贝。
- **`Arc<T>` 只给你 `&T`**。想改里面的东西，要么 `T` 自己有内部可变性（`Mutex` / `RwLock` / 原子），要么用 `Arc::make_mut`（写时复制）。直接 `Arc<Vec<_>>.push(..)` 是 E0596：

```rust,compile_fail,E0596
use std::sync::Arc;

fn main() {
    let data = Arc::new(vec![1, 2, 3]);
    data.push(4);
}
```

```text
error[E0596]: cannot borrow data in an `Arc` as mutable
 --> src/main.rs:5:5
  |
5 |     data.push(4);
  |     ^^^^ cannot borrow as mutable
  |
  = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Arc<Vec<i32>>`
```

- **`Arc<T>: Send` 要求 `T: Send + Sync`**。`Arc<Cell<i32>>` 编译不过（`Cell` 不是 `Sync`）：

```rust,compile_fail,E0277
use std::cell::Cell;
use std::sync::Arc;
use std::thread;

fn main() {
    let c = Arc::new(Cell::new(0));
    let c2 = Arc::clone(&c);
    thread::spawn(move || c2.set(1)).join().unwrap();
    println!("{}", c.get());
}
```

```text
error[E0277]: `Cell<i32>` cannot be shared between threads safely
   --> src/main.rs:8:19
    |
  8 |     thread::spawn(move || c2.set(1)).join().unwrap();
    |     ------------- ^^^^^^^^^^^^^^^^^ `Cell<i32>` cannot be shared between threads safely
    |     |
    |     required by a bound introduced by this call
    |
    = help: the trait `Sync` is not implemented for `Cell<i32>`
    = note: if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicI32` instead
    = note: required for `Arc<Cell<i32>>` to implement `Send`
```

注意编译器顺手告诉你：想在多线程里别名+修改，用 `RwLock` 或 `AtomicI32`。

**收集结果的三种套路**（`c16_mutex_arc_counter` 步骤 3，三种结果相同 `[0, 1, 4, 9]`）：

| 套路 | 写法 | 何时用 |
|---|---|---|
| A. 共享 `Arc<Mutex<Vec<T>>>` | 每个线程 `bucket.lock().unwrap().push(x)` | 结果要在运行中被多方读取 |
| B. 通道收集 | 线程 `tx.send(x)`，主线程 `rx.iter().collect()` | 结果陆续产生、想边收边处理 |
| C. `join` 返回值 | `h.join().unwrap()` | **最简单，能用就用它**：线程各算各的，最后汇总 |

> ⚠️ 坑：`Arc<Mutex<T>>` 不能防止**循环引用**（`Arc` 之间互相持有会泄漏，和 `Rc` 一样）；解决办法同样是 `Weak`（`Arc::downgrade`）。

> 🧠 对比：`Arc<T>` ≈ C++ 的 `std::shared_ptr<T>`（原子引用计数）≈ Swift 的类引用（ARC 本身就是原子的，所以 Swift 对象天然「Arc」，代价你一直在付）。Rust 让你**选择**：单线程用便宜的 `Rc`，多线程用 `Arc`，选错了编译器报错。

### 比较 RefCell<T>/Rc<T> 与 Mutex<T>/Arc<T>（Similarities Between RefCell<T>/Rc<T> and Mutex<T>/Arc<T>）

`Mutex<T>` 提供**内部可变性**（interior mutability），和第 15 章的 `Cell` / `RefCell` 一样：你可以通过不可变引用 `&Mutex<T>` 修改里面的 `T`。对应关系：

| 单线程 | 多线程 | 作用 |
|---|---|---|
| `Rc<T>` | `Arc<T>` | 共享所有权（引用计数） |
| `RefCell<T>` | `Mutex<T>` / `RwLock<T>` | 内部可变性 |
| `Cell<T>` | `Atomic*` | 简单值的内部可变性 |
| `borrow()` / `borrow_mut()` | `read()` / `lock()` / `write()` | 获取访问权 |
| 借用冲突 → **panic** | 锁冲突 → **阻塞（等待）** | 违反规则时的后果 |
| `Rc<RefCell<T>>` | `Arc<Mutex<T>>` | 经典组合 |
| 引用计数循环 → 内存泄漏 | 加锁顺序循环 → **死锁** | 各自的「环」 |

> ⚠️ 坑：`Rc<RefCell<T>>` 用错了是**运行时 panic**（BorrowMutError），`Arc<Mutex<T>>` 用错了是**卡死或死锁**。后者更难调试（没有 panic 信息，程序只是不动了）。所以多线程里要特别注意「持锁时间」和「加锁顺序」（后面两节）。

> 💡 小知识：编译器是靠 `Send` / `Sync` 来区分它们的：`RefCell<T>` 是 `!Sync`、`Rc<T>` 是 `!Send + !Sync`；`Mutex<T>` 在 `T: Send` 时就是 `Send + Sync`。16.4 会讲清楚。

### try_lock：不想等就别等

`try_lock()` **不阻塞**：拿不到锁立刻返回 `Err(TryLockError::WouldBlock)`；锁中毒时返回 `Err(TryLockError::Poisoned(_))`。用途：

- 「拿得到就更新，拿不到就跳过」（比如定期刷新缓存、打印日志时避免阻塞主流程）；
- 检测死锁迹象、实现带超时的加锁（`c16_deadlock_trylock` 的 `lock_with_timeout`）；
- 在测试里断言「此刻锁没被占」。

```rust
use std::sync::{Mutex, TryLockError};

fn main() {
    let m = Mutex::new(0);
    let g = m.lock().unwrap();
    match m.try_lock() {
        Ok(_) => println!("拿到了"),
        Err(TryLockError::WouldBlock) => println!("锁被占着，我先去干别的"),
        Err(TryLockError::Poisoned(_)) => println!("中毒了"),
    }
    drop(g);
    assert!(m.try_lock().is_ok());
}
```

```text
锁被占着，我先去干别的
```

标准库的 `Mutex` **没有带超时的 `lock_timeout`**；需要的话自己用 `try_lock` + `sleep` 循环，或用 `parking_lot::Mutex::try_lock_for`。

### Mutex 中毒（Poisoning）

线程**持有锁时 panic**，这把 `Mutex` 就被标记为「**中毒（poisoned）**」：之后所有 `lock()` 都返回 `Err(PoisonError)`。意图：持锁线程可能只改了一半数据，不变量被破坏，后来者应该知道。（`c16_mutex_poison`）

```rust
use std::panic;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

fn main() {
    panic::set_hook(Box::new(|_| {})); // 屏蔽 panic 打印，让输出干净

    let m = Arc::new(Mutex::new(0));
    let m2 = Arc::clone(&m);
    let r = thread::spawn(move || {
        let mut g = m2.lock().unwrap();
        *g += 1;
        panic!("持有锁时出事了"); // g 在展开时被 drop；因为正处于 panicking，锁被标记中毒
    })
    .join();
    println!("子线程 join 是 Err ? {}", r.is_err());
    println!("m.is_poisoned() = {}", m.is_poisoned());

    // lock() 返回 Err(PoisonError)，但守卫和数据都还在：into_inner 取出
    match m.lock() {
        Ok(_) => println!("Ok（不应该发生）"),
        Err(poisoned) => {
            let guard = poisoned.into_inner();
            println!("拿到中毒的守卫，里面的值 = {}", *guard);
        }
    }
    // 常见惯用法：不在乎中毒，直接忽略它
    let v = *m.lock().unwrap_or_else(PoisonError::into_inner);
    println!("unwrap_or_else(PoisonError::into_inner) => {v}");
    println!("Display: {}", m.lock().unwrap_err());

    // 确认数据没问题后「解毒」
    m.clear_poison();
    println!("clear_poison 之后 is_poisoned = {}", m.is_poisoned());
}
```

```text
子线程 join 是 Err ? true
m.is_poisoned() = true
拿到中毒的守卫，里面的值 = 1
unwrap_or_else(PoisonError::into_inner) => 1
Display: poisoned lock: another task failed inside
clear_poison 之后 is_poisoned = false
```

要点：

- **中毒是警告，不是封印**：`PoisonError::into_inner()` 给你守卫，数据照样能读写。
- 守卫是在 **panic 期间被 drop** 才中毒；正常持锁、正常释放不会（`c16_mutex_poison` 步骤 7）。
- `is_poisoned()`（查询）、`clear_poison()`（清除，Rust 1.77+）、`try_lock` 的 `TryLockError::Poisoned`、`Mutex::into_inner` / `get_mut`（也返回 `LockResult`）都要处理。
- `.lock().unwrap()` 在中毒后会 panic，这是**有意的传染**：一个线程崩了，其他用同一把锁的线程也崩，避免带着坏数据继续跑。

`c16_mutex_poison` 步骤 5 演示了为什么需要它：不变量 `a + b == 100`，线程转账转到一半 panic：

```text
强行读出: a = 50, b = 40, a+b = 90  ← 不变量被破坏了！
```

> ⚠️ 坑：看到网上到处都是 `.lock().unwrap_or_else(|e| e.into_inner())`，要明白它**无视了**「数据可能处于不一致状态」的警告。适合：数据本身是「每次访问都自洽」的（计数器、缓存、日志缓冲）；不适合：多个字段需要保持关系的结构。

> 🧠 对比：Java、C++、Go、Swift 的锁都**没有**中毒机制，线程崩溃时锁被（或不被）释放，数据状态听天由命。Rust 标准库选择了更保守的做法；争议很大，所以：

> 🛠️ 社区实践：[`parking_lot`](https://docs.rs/parking_lot) 的 `Mutex` / `RwLock` **没有中毒**，`lock()` 直接返回守卫（不用 `unwrap`），体积更小（1 字节）、通常更快，还带 `try_lock_for` / 死锁检测 / 公平锁 / 递归锁等。很多项目（包括 `tokio` 内部、`rustc`）都在用它。代价：多一个依赖，且失去中毒这层警告。
>
> ```rust,ignore
> // Cargo.toml: parking_lot = "0.12"
> use parking_lot::Mutex;
> let m = Mutex::new(0);
> *m.lock() += 1; // 没有 unwrap，没有 Result
> ```

> 🔍 想不起名字时：「锁中毒」= `PoisonError` / `is_poisoned` / `clear_poison`；「持锁线程崩溃后别的线程怎么办」就是它；`parking_lot` 的卖点之一就是「no poisoning」。

### RwLock<T>：读写锁，多读单写

`Mutex` 对读和写**一视同仁**：读也要排队。`RwLock<T>`（read-write lock）区分两种访问：

- `read()`：**读锁**，可以被**很多线程同时**持有（返回 `RwLockReadGuard`，只能当 `&T` 用）；
- `write()`：**写锁**，必须**独占**——持有时没有任何读者，也没有别的写者（返回 `RwLockWriteGuard`，可当 `&mut T` 用）。

这正是借用规则的运行时版本：**要么多个 `&T`，要么一个 `&mut T`**。适合**读多写少**的数据（配置、路由表、缓存）。

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::Duration;

fn main() {
    let config = Arc::new(RwLock::new(vec![1, 2, 3]));
    let now_reading = Arc::new(AtomicUsize::new(0)); // 此刻有几个读者在读
    let max_reading = Arc::new(AtomicUsize::new(0)); // 历史最大同时读者数

    let readers: Vec<_> = (0..3)
        .map(|_| {
            let (config, now, max) =
                (Arc::clone(&config), Arc::clone(&now_reading), Arc::clone(&max_reading));
            thread::spawn(move || {
                let guard = config.read().unwrap(); // 读锁：三个线程可以同时持有
                let n = now.fetch_add(1, Ordering::SeqCst) + 1;
                max.fetch_max(n, Ordering::SeqCst);
                thread::sleep(Duration::from_millis(80)); // 持锁一会儿，让大家有机会重叠
                now.fetch_sub(1, Ordering::SeqCst);
                guard.len()
            })
        })
        .collect();
    let lens: Vec<usize> = readers.into_iter().map(|h| h.join().unwrap()).collect();
    println!("三个读者读到的长度: {lens:?}");
    println!("历史上最多同时有 {} 个读者", max_reading.load(Ordering::SeqCst));

    config.write().unwrap().push(4); // 写者：独占
    println!("写者追加后: {:?}", config.read().unwrap());
}
```

```text
三个读者读到的长度: [3, 3, 3]
历史上最多同时有 3 个读者
写者追加后: [1, 2, 3, 4]
```

**耗时对比**（`c16_rwlock` 步骤 2：4 个读者各持锁 50ms）：`Mutex` 串行，≥ 200ms；`RwLock` 并行，约 50ms：

```text
Mutex 串行 ≥ 200ms ? true
RwLock 并行，明显更快 ? true
```

坑与细节：

1. **读锁不能升级成写锁**：同一线程持有读锁时再调用 `write()`，会**永远等自己释放读锁**（死锁）。必须先 `drop` 读守卫，再去拿写锁，并在写锁里**重新检查条件**（释放和重新加锁之间别人可能已经改过）。

```rust
use std::sync::{RwLock, TryLockError};

fn main() {
    let lock = RwLock::new(10);

    let r = lock.read().unwrap();
    println!("持有读锁时，再来一个读: try_read ok = {}", lock.try_read().is_ok()); // true
    match lock.try_write() {
        Err(TryLockError::WouldBlock) => println!("持有读锁时 try_write => WouldBlock"),
        _ => unreachable!(),
    }
    // 如果这里写 lock.write().unwrap()，当前线程会永远等自己释放读锁 → 死锁
    drop(r); // 必须先释放读锁，再去拿写锁

    // 「先读后写」的正确姿势：读完立刻释放，写锁里再确认一次（double-check）
    let need_update = *lock.read().unwrap() < 100; // 读守卫是临时值，语句结束就释放了
    if need_update {
        let mut w = lock.write().unwrap();
        if *w < 100 {
            *w = 100;
        }
    }
    println!("double-check 之后: {}", lock.read().unwrap());
}
```

```text
持有读锁时，再来一个读: try_read ok = true
持有读锁时 try_write => WouldBlock
double-check 之后: 100
```

2. **写者饥饿 / 公平性取决于平台**：标准库文档明确说「优先策略取决于操作系统的实现」。在 macOS（本书作者的机器）上，有写者在排队时，新来的读者**会被挡住**（写者优先）。这意味着：**同一线程持有一个读锁时又去拿第二个读锁（递归读）可能死锁**（中间插进了一个写者）。`c16_rwlock` 步骤 4 的真实观察：

```text
本机观察：写者排队时新来的 try_read 是否成功 = false（std 文档: 优先策略取决于平台，不要依赖它）
```

   所以：**不要递归地拿读锁**；不要依赖某个平台上的公平性。

3. 中毒：**只有「写守卫」panic 才会让 `RwLock` 中毒**，读守卫 panic 不会（`c16_rwlock` 步骤 5 验证）。
4. `RwLock<T>` 要求 `T: Send + Sync` 才是 `Sync`（因为多个读者同时拿到 `&T`）；`Mutex<T>` 只要 `T: Send`。
5. 写多读少或临界区很短时，`RwLock` 的簿记开销比 `Mutex` **更大**，反而更慢。**先测再换**。

> 🧠 对比：Java 的 `ReentrantReadWriteLock`（可重入，可降级）、C++ 的 `std::shared_mutex`、pthread 的 `pthread_rwlock_t`、Swift 里常用 `DispatchQueue(label:, attributes: .concurrent)` + `.barrier` 写。Rust 标准库的 `RwLock` **不可重入、不支持升降级**。

> 🛠️ 社区实践：读极多写极少的「配置热更新」更常用 [`arc-swap`](https://docs.rs/arc-swap)（读完全无锁，写时整体替换 `Arc<Config>`）；`parking_lot::RwLock` 支持升级读锁（`upgradable_read`）和公平策略。

### Condvar：等待某个条件成立

`Mutex` 解决「别同时改」，**`Condvar`（条件变量，condition variable）解决「等某件事发生」**——不用忙等（`while !ready {}` 烧 CPU）。线程在条件不满足时**睡眠**，别的线程改变状态后**唤醒**它。

规则：`Condvar` **总是和一个 `Mutex` 配对**——`Mutex` 里存**状态**，`Condvar` 负责通知「状态变了，来看看」。

```rust
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let pair2 = Arc::clone(&pair);

    let waiter = thread::spawn(move || {
        let (lock, cvar) = &*pair2;
        let guard = lock.lock().unwrap();
        println!("[waiter] 开始等待 ready");
        // wait_while：条件为 true 就一直睡；醒来后自动重新检查（处理虚假唤醒）
        // 等价于手写：while !*guard { guard = cvar.wait(guard).unwrap(); }
        let _guard = cvar.wait_while(guard, |ready| !*ready).unwrap();
        println!("[waiter] 醒来，ready = true");
    });

    thread::sleep(Duration::from_millis(50)); // 让 waiter 先睡下（仅为输出顺序稳定）
    {
        let (lock, cvar) = &*pair;
        *lock.lock().unwrap() = true; // 先改状态（在锁里）
        cvar.notify_one(); // 再通知
        println!("[main]   已设置 ready 并通知");
    }
    waiter.join().unwrap();
}
```

```text
[waiter] 开始等待 ready
[main]   已设置 ready 并通知
[waiter] 醒来，ready = true
```

**API 一览**（演示：`c16_condvar`）：

| 方法 | 说明 |
|---|---|
| `cvar.wait(guard)` | **原子地**「解锁 + 睡眠」；被唤醒后**重新加锁**才返回新的 `guard` |
| `cvar.wait_while(guard, \|s\| 条件)` | 条件为 `true` 就继续睡，推荐的写法 |
| `cvar.wait_timeout(guard, dur)` | 带超时，返回 `(guard, WaitTimeoutResult)`，`.timed_out()` |
| `cvar.wait_timeout_while(guard, dur, \|s\| 条件)` | 带超时的 `wait_while` |
| `cvar.notify_one()` | 唤醒**一个**等待者 |
| `cvar.notify_all()` | 唤醒**所有**等待者 |

**三条铁律：**

1. **永远在循环里等（或用 `wait_while`）。** 存在**虚假唤醒（spurious wakeup）**：没人 notify，`wait` 也可能返回。醒来 ≠ 条件成立，必须重新检查。
2. **状态存在 `Mutex` 里，不存在 `Condvar` 里。** `Condvar` 本身**不记事**：先 `notify` 后 `wait`，通知就丢了（没人在等的 `notify` 直接蒸发）。如果状态在 `Mutex` 里是 `true`，后来的 `wait_while` 看到条件已满足就**根本不会睡**。
3. **改状态要在持锁时改**，然后再 `notify`（持不持锁 notify 都可以，但改状态必须持锁）。

```rust
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

fn main() {
    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let (lock, cvar) = &*pair;

    cvar.notify_one(); // 没人在等 → 这次通知直接蒸发
    let guard = lock.lock().unwrap();
    let (guard, res) = cvar.wait_timeout(guard, Duration::from_millis(100)).unwrap();
    println!("wait_timeout 超时了吗? {}（通知早就丢了）", res.timed_out());
    drop(guard);

    // 对比：状态存在 Mutex 里时，即使「通知在等待之前」也没问题
    *lock.lock().unwrap() = true;
    cvar.notify_one();
    let t = Instant::now();
    let guard = cvar.wait_while(lock.lock().unwrap(), |ready| !*ready).unwrap();
    println!("状态已是 true 时 wait_while 不会睡（< 30ms 返回）? {}", t.elapsed() < Duration::from_millis(30));
    drop(guard); // 必须先放锁：下面还要再 lock()
}
```

```text
wait_timeout 超时了吗? true（通知早就丢了）
状态已是 true 时 wait_while 不会睡（< 30ms 返回）? true
```

> ⚠️ 坑：自己和自己死锁——`let guard = cvar.wait_while(lock.lock().unwrap(), ...)` 拿到的 `guard` 还活着时，再调用 `lock.lock()` 会等自己。`c16_condvar` 开发过程中真的踩过这个坑（忘了 `drop(guard)`）。

**`notify_one` vs `notify_all`**（`c16_condvar` 步骤 3）：发一张「通行证」并 `notify_one`，三个等待者里**只有一个**放行；再发两张并 `notify_all`，剩下的全放行：

```text
发 1 张通行证 + notify_one：通过了 1 个线程
再发 2 张 + notify_all：最终共通过 3 个线程
```

选哪个？一个事件只够一个等待者处理（队列里来了一个任务）→ `notify_one`；状态变化对所有人都有意义（「开始」「关闭」「配置已更新」）→ `notify_all`。拿不准用 `notify_all`，多余的唤醒只是多检查一次条件。

**经典应用：有界阻塞队列**（一把锁 + 两个条件变量 `not_empty` / `not_full`）。`c16_condvar` 步骤 5 实现了完整版，核心：

```rust
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex};

struct BoundedQueue<T> {
    state: Mutex<State<T>>,
    not_empty: Condvar, // 队列非空了 → 唤醒消费者
    not_full: Condvar,  // 队列有空位了 → 唤醒生产者
}

struct State<T> {
    items: VecDeque<T>,
    cap: usize,
    closed: bool, // 生产者全部结束的信号
}

impl<T> BoundedQueue<T> {
    fn new(cap: usize) -> Self {
        BoundedQueue {
            state: Mutex::new(State { items: VecDeque::new(), cap, closed: false }),
            not_empty: Condvar::new(),
            not_full: Condvar::new(),
        }
    }

    fn push(&self, item: T) {
        let mut st = self.state.lock().unwrap();
        st = self.not_full.wait_while(st, |s| s.items.len() >= s.cap).unwrap();
        st.items.push_back(item);
        self.not_empty.notify_one();
    }

    /// None 表示「队列已关闭且已取空」
    fn pop(&self) -> Option<T> {
        let mut st = self.state.lock().unwrap();
        st = self.not_empty.wait_while(st, |s| s.items.is_empty() && !s.closed).unwrap();
        let item = st.items.pop_front();
        if item.is_some() {
            self.not_full.notify_one();
        }
        item
    }

    fn close(&self) {
        self.state.lock().unwrap().closed = true;
        self.not_empty.notify_all(); // 所有睡着的消费者都得醒来看看：该收工了
    }
}

fn main() {
    let q = BoundedQueue::new(2);
    q.push(1);
    q.push(2);
    q.close();
    assert_eq!(q.pop(), Some(1));
    assert_eq!(q.pop(), Some(2));
    assert_eq!(q.pop(), None); // 已关闭且已空
}
```

跑完整个版本（2 个生产者 × 10 条，2 个消费者，容量 3）的结果：

```text
共处理 20 条，总和 = 10900
前 5 条（排序后）: [0, 10, 20, 30, 40]
```

> 🧠 对比：`Condvar` ≈ pthread 的 `pthread_cond_t`、Java 的 `Object.wait/notify` / `Condition.await/signal`、C++ 的 `std::condition_variable`；Swift 里是 `NSCondition`；GCD 里更常用 `DispatchSemaphore` / `DispatchGroup`。**大多数时候用通道更简单**：上面的有界队列就是 `sync_channel` 的手写版，实际项目里直接用 `sync_channel`。

> 🔍 想不起名字时：「等某个条件」= `Condvar`；「虚假唤醒」= spurious wakeup；「信号量」没有现成的，用 `Mutex<usize>` + `Condvar` 自己写；「倒计时门闩」（CountDownLatch）= `Barrier` 或 `Mutex<usize>` + `Condvar`。

### Barrier：大家都到齐再继续

`Barrier::new(n)`：`n` 个线程都调用了 `wait()` 才会一起放行；先到的线程在这里阻塞。屏障可以**重复使用**，适合「分阶段」的并行计算（阶段 1 全算完才能进阶段 2）。每轮恰有一个线程的 `wait()` 返回 `BarrierWaitResult::is_leader() == true`，可以让它做汇总。

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    // 三个线程：阶段 1 全部完成之后才开始阶段 2
    let barrier = Arc::new(Barrier::new(3));
    let log = Arc::new(Mutex::new(Vec::<(u32, usize)>::new())); // (阶段, 线程号)
    let handles: Vec<_> = (0..3usize)
        .map(|id| {
            let (barrier, log) = (Arc::clone(&barrier), Arc::clone(&log));
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(30 * (3 - id) as u64)); // 阶段 1：耗时不同
                log.lock().unwrap().push((1, id));
                barrier.wait(); // ← 都到齐才放行
                log.lock().unwrap().push((2, id)); // 阶段 2
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let phases: Vec<u32> = log.lock().unwrap().iter().map(|(p, _)| *p).collect();
    println!("日志里的阶段序列: {phases:?}");
    assert!(phases.windows(2).all(|w| w[0] <= w[1])); // 所有阶段 1 都排在阶段 2 前面

    // 重复使用 + is_leader：每一轮恰好一个 leader
    let barrier = Arc::new(Barrier::new(4));
    let leaders = Arc::new(AtomicUsize::new(0));
    let hs: Vec<_> = (0..4)
        .map(|_| {
            let (barrier, leaders) = (Arc::clone(&barrier), Arc::clone(&leaders));
            thread::spawn(move || {
                for _ in 0..3 {
                    if barrier.wait().is_leader() {
                        leaders.fetch_add(1, Ordering::SeqCst);
                    }
                }
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    println!("3 轮里 leader 一共出现 {} 次", leaders.load(Ordering::SeqCst)); // 3
}
```

```text
日志里的阶段序列: [1, 1, 1, 2, 2, 2]
3 轮里 leader 一共出现 3 次
```

`c16_barrier` 的步骤 3 还演示了「用屏障把读和写分开」的经典用法：每个线程持有一个数，每轮「读左邻居的值 → `wait()` → 写自己 → `wait()`」，没有屏障时有的线程读到本轮刚写的新值，有的读到旧值，结果不确定：

```text
初始 [1, 2, 3, 4] 经过 2 轮「加左邻居」后: [12, 8, 8, 12]
```

> ⚠️ 坑：`Barrier::new(n)` 的 `n` 必须**等于真正会调用 `wait` 的线程数**。`Barrier::new(3)` 却只有 2 个线程 wait，这 2 个线程永远等不到第 3 个——标准库的 `Barrier` **没有超时版本**，也**不能中途减少人数**。

> 🧠 对比：Java 的 `CyclicBarrier` / `CountDownLatch`、C++20 的 `std::barrier` / `std::latch`、GCD 的 `dispatch_barrier_async`（语义不同：它是队列里的「栅栏任务」）、pthread 的 `pthread_barrier_t`。

> 🛠️ 社区实践：「分阶段并行」在 `rayon` 里就是多个 `par_iter` 顺序执行，每个 `par_iter` 结束就是一次隐式屏障，几乎不用手写 `Barrier`。`Barrier` 常见于**测试**里：让多个线程同时起跑（制造冲突）。`c16_race_condition` 就用它把「危险的交错」固定下来。

### Once / OnceLock / LazyLock：线程安全的「只初始化一次」

三个层次（`c16_once_lazy`）：

| 类型 | 存值？ | 初始化时机 | 典型用途 |
|---|---|---|---|
| `Once` | 否，只管「某段代码只运行一次」 | `call_once(\|\| ..)` | 初始化 C 库、安装全局钩子 |
| `OnceLock<T>` | 是，一个一次性的「格子」 | `get_or_init(\|\| ..)` / `set(v)` | 值**取决于运行时输入**（命令行参数、配置文件），或者想自己控制初始化时机 |
| `LazyLock<T>` | 是，格子 + 初始化闭包 | **第一次解引用** | 声明处就能写出初始化代码的全局惰性单例 |

单线程对应物：`std::cell::OnceCell<T>` / `LazyCell<T>`（不是 `Sync`，不用原子操作，更便宜）。`LazyLock` / `LazyCell` / `OnceLock` 自 Rust 1.80（`OnceLock` 是 1.70）起在标准库里稳定，**取代第三方的 `lazy_static!` 和 `once_cell::sync::Lazy`**，新代码不要再引入它们。

```rust
use std::collections::HashMap;
use std::sync::{LazyLock, Once, OnceLock};
use std::thread;
use std::time::Duration;

static INIT: Once = Once::new();

/// 全局惰性查表：第一次解引用时才构造；之后所有线程共享同一张表（只读）
static TABLE: LazyLock<HashMap<&'static str, u32>> = LazyLock::new(|| {
    println!("[LazyLock] 正在构建 TABLE（这行只会出现一次）");
    thread::sleep(Duration::from_millis(30)); // 假装构建很慢
    HashMap::from([("one", 1), ("two", 2), ("three", 3)])
});

/// 值要等运行时输入才知道 → OnceLock，在 main 里 set 一次
static WORKERS: OnceLock<usize> = OnceLock::new();

fn main() {
    // Once：4 个线程同时到达，只有一个会执行闭包，其余的等它结束
    let hs: Vec<_> = (0..4)
        .map(|i| {
            thread::spawn(move || {
                INIT.call_once(|| println!("[Once] 线程 {i} 执行了一次性初始化"));
                INIT.is_completed()
            })
        })
        .collect();
    assert!(hs.into_iter().all(|h| h.join().unwrap()));

    // OnceLock：运行时输入
    println!("初始化之前 get() = {:?}", WORKERS.get()); // None
    WORKERS.set(4).expect("只应初始化一次"); // 假装 4 是从命令行解析来的
    println!("之后 get() = {:?}，再 set = {:?}", WORKERS.get(), WORKERS.set(8)); // 第二次 set 被拒绝，值还给你

    // LazyLock：三个线程同时第一次访问，只构建一次
    let hs: Vec<_> = (0..3).map(|_| thread::spawn(|| TABLE.get("two").copied())).collect();
    let got: Vec<Option<u32>> = hs.into_iter().map(|h| h.join().unwrap()).collect();
    println!("三个线程查 \"two\": {got:?}");
    println!("再查 \"three\" = {:?}（不会再构建）", TABLE.get("three"));
}
```

```text
[Once] 线程 0 执行了一次性初始化
初始化之前 get() = None
之后 get() = Some(4)，再 set = Err(8)
[LazyLock] 正在构建 TABLE（这行只会出现一次）
三个线程查 "two": [Some(2), Some(2), Some(2)]
再查 "three" = Some(3)（不会再构建）
```

（`[Once]` 那行里线程编号 `i` 具体是几不固定，但恰好打印一行。）

怎么选：**初始化内容在声明处就确定 → `LazyLock`（首选）**；**要等运行时输入 → `OnceLock`**，在 `main` 里 `set` 一次，别处 `get()`；只想「运行一段代码一次」不存值 → `Once`。

`OnceLock` 的其他 API：`get_or_init`（多线程同时调用，闭包**只运行一次**，大家拿到同一个引用）、`set`（已初始化则返回 `Err(你给的值)`）、`get_mut` / `take` / `into_inner`（独占时）。

**初始化时 panic**：

- `Once`：**中毒**，之后的 `call_once` 都会 panic；`call_once_force` 可以「强行重试」，闭包参数 `state.is_poisoned()` 告诉你之前是否中毒；
- `LazyLock`：中毒（后续解引用都 panic）；
- `OnceLock`：**保持未初始化**，可以再次 `get_or_init` 重试，不中毒。

```text
第一次 call_once 里 panic，线程 join 是 Err: true
Once 之后 is_completed = false
call_once_force 重试，之前中毒了吗? true
强行重试成功后 is_completed = true
OnceLock：第一次 get_or_init 里 panic: true，get = None
OnceLock：再来一次 get_or_init = 7（正常成功，没有中毒）
```

> 🧠 对比：`dispatch_once`（ObjC/GCD；Swift 里 `static let` 与全局变量**默认就是线程安全的惰性初始化**，等价于 `LazyLock`）、Java 的静态初始化器 / holder idiom、C++11 的函数内 `static`（magic statics）、Go 的 `sync.Once` / `sync.OnceValue`。

> 🛠️ 社区实践：全局可变状态不要滥用。需要「全局的、可变的」东西时：`static X: LazyLock<Mutex<T>>`（或 `static X: Mutex<T> = Mutex::new(..)`，只要 `new` 是 `const fn`）；纯只读配置用 `LazyLock<Config>`；日志/监控这类基础设施用 `tracing` 的全局 subscriber。老代码里的 `lazy_static!` 和 `once_cell::sync::Lazy` 可以机械地换成 `LazyLock`。

> 🔍 想不起名字时：「懒加载全局变量」= `LazyLock`；「只执行一次」= `Once`；「set 一次的 static」= `OnceLock`；老名字 `lazy_static!`、`once_cell`、`dispatch_once`、`sync.Once`。

### 原子类型 Atomic*：不用锁的共享计数器与标志

**原子类型（atomic types）**直接使用 CPU 的原子指令：对单个整数/布尔/指针做「读-改-写」时**不可分割**，其他线程永远看不到「改了一半」的状态。它们在 `std::sync::atomic` 里：`AtomicBool`、`AtomicI8..AtomicI64`、`AtomicU8..AtomicU64`、`AtomicIsize`、`AtomicUsize`、`AtomicPtr<T>`。

共同特点：

- 都是 `Sync`，靠 `&AtomicUsize` 就能共享（配合 `thread::scope` 连 `Arc` 都不用，或放进 `static`）；
- `new` 是 `const fn`：`static NEXT_ID: AtomicUsize = AtomicUsize::new(1);`
- 修改方法都取 `&self`（内部可变性）；
- 每个操作都要传 **`Ordering`** 参数（下一小节解释）。

方法一览（`c16_atomics_counter` 步骤 5 的真实输出）：

| 方法 | 作用 | 返回 |
|---|---|---|
| `load(ord)` / `store(v, ord)` | 读 / 写 | 当前值 / () |
| `swap(v, ord)` | 换成 `v` | **旧值** |
| `fetch_add` / `fetch_sub(v, ord)` | 加 / 减 | **旧值** |
| `fetch_and` / `fetch_or` / `fetch_xor` / `fetch_nand` | 位运算（`AtomicBool` 也有） | 旧值 |
| `fetch_max` / `fetch_min` | 取较大 / 较小值 | 旧值 |
| `compare_exchange(cur, new, ok_ord, fail_ord)` | **CAS**：当前值 == `cur` 才换成 `new` | `Ok(旧值)` / `Err(实际当前值)` |
| `compare_exchange_weak(..)` | 同上，但允许「虚假失败」；循环里用，在 ARM 上更快 | 同上 |
| `fetch_update(set_ord, fetch_ord, \|v\| Option<新值>)` | 用闭包描述读-改-写，内部自动 CAS 重试 | `Ok(旧值)` / `Err(当前值)` |
| `get_mut()` / `into_inner()` | 独占时直接读写，不需要原子指令 | |

```rust
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::thread;

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

fn next_id() -> usize {
    // 只需要「每次拿到不同的数」，不依赖与其他内存的先后关系 → Relaxed 就够
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

fn main() {
    // 8 个线程各加 10 万次，一次不丢（scope：借用 &AtomicUsize，不需要 Arc）
    let counter = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..100_000 {
                    counter.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("期望 800000，实际 {}", counter.load(Ordering::Relaxed));

    // 其它常用方法
    let n = AtomicI64::new(10);
    println!("swap(20) 返回旧值 {}，现在 {}", n.swap(20, Ordering::SeqCst), n.load(Ordering::SeqCst));
    println!("fetch_sub(5) 返回旧值 {}，现在 {}", n.fetch_sub(5, Ordering::SeqCst), n.load(Ordering::SeqCst));
    println!("fetch_max(100) 返回旧值 {}，现在 {}", n.fetch_max(100, Ordering::SeqCst), n.load(Ordering::SeqCst));

    // fetch_update：用闭包描述读-改-写（例：饱和减法，到 0 不再减）
    let level = AtomicUsize::new(3);
    for _ in 0..5 {
        print!(" {:?}", level.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |v| v.checked_sub(1)));
    }
    println!();

    // static 原子变量做全局 id 生成器
    let ids: Vec<usize> = (0..3).map(|_| next_id()).collect();
    println!("连续取 3 个 id: {ids:?}");
}
```

```text
期望 800000，实际 800000
swap(20) 返回旧值 10，现在 20
fetch_sub(5) 返回旧值 20，现在 15
fetch_max(100) 返回旧值 15，现在 100
 Ok(3) Ok(2) Ok(1) Err(0) Err(0)
连续取 3 个 id: [1, 2, 3]
```

> ⚠️ 坑（**最重要的一条**）：**每一步单独是原子的，不等于合起来是原子的。** `let v = c.load(..); c.store(v + 1, ..);` 会**丢更新**（两个线程读到同一个 `v`，各写一次 `v+1`，只加了 1）。这里没有数据竞争（每次访问都是原子的），出问题的是**逻辑竞争**。要用 `fetch_add` / `compare_exchange` / `fetch_update` 这种**一条指令完成读-改-写**的方法。`c16_atomics_counter` 步骤 2 实测 8 线程 × 10 万次，结果几乎必然小于 80 万（每次数字都不同）。

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let counter = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..100_000 {
                    let v = counter.load(Ordering::SeqCst); // 读
                    counter.store(v + 1, Ordering::SeqCst); // 写：这两步之间别的线程可能插进来
                }
            });
        }
    });
    let got = counter.load(Ordering::SeqCst);
    println!("丢了更新? {}（具体数字每次不同）", got < 8 * 100_000); // 多核机器上几乎必然是 true
}
```

**compare_exchange（CAS）：无锁算法的基石。**「如果当前值等于 `expected`，就换成 `new`；失败了告诉我现在是多少」。两个典型用法：

```rust
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::thread;

fn main() {
    // 场景一：抢「第一名」。8 个线程同时 CAS(false → true)，恰好一个成功
    let claimed = AtomicBool::new(false);
    let winners = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                if claimed.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_ok() {
                    winners.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("成功者数量 = {}", winners.load(Ordering::Relaxed)); // 1

    // 场景二：CAS 循环——手写「原子地取最大值」（标准库有现成的 fetch_max，这里展示套路）
    let max = AtomicI64::new(0);
    thread::scope(|s| {
        for t in 0..8i64 {
            let max = &max;
            s.spawn(move || {
                let candidate = t * 10 + 7;
                let mut cur = max.load(Ordering::Relaxed);
                loop {
                    if candidate <= cur {
                        break; // 已经有更大的了
                    }
                    match max.compare_exchange_weak(cur, candidate, Ordering::Relaxed, Ordering::Relaxed) {
                        Ok(_) => break,
                        Err(actual) => cur = actual, // 被别人抢先改了：用最新值重试
                    }
                }
            });
        }
    });
    println!("CAS 循环求最大值 = {}", max.load(Ordering::Relaxed)); // 77
}
```

```text
成功者数量 = 1
CAS 循环求最大值 = 77
```

> 💡 小知识：CAS 循环的模式永远是「读当前值 → 算新值 → CAS，失败就用失败返回的实际值重来」。它是**无锁（lock-free）**的：某个线程被挂起不会阻塞其他线程。但**ABA 问题**（值从 A 变 B 又变回 A，CAS 以为没变过）会在指针型无锁结构里咬人，实际项目请用成熟的库（`crossbeam-epoch`、`crossbeam-queue`），不要自己写无锁数据结构。

#### Ordering：内存序，通俗版

每个原子操作都要你传一个 `Ordering`。先弄清它回答的是什么问题。

**原子性**保证这**一个变量**上的读改写不被撕裂；**内存序**回答另一件事：**这次操作与「别的内存读写」之间的先后关系，别的线程能观察到吗？** 编译器和 CPU 为了性能会重排指令（尤其是 ARM / Apple Silicon，比 x86 弱得多），内存序就是你告诉它们「这里不许乱重排」的方式。

| `Ordering` | 谁用 | 含义（一句话） |
|---|---|---|
| `Relaxed` | 任何操作 | 只保证这个变量自己的原子性，**不保证**和别的内存操作之间的先后 |
| `Release` | 写（store）/ 读改写的写半边 | 「我**之前**的所有写入，对读到我这次写入的人**可见**」 |
| `Acquire` | 读（load）/ 读改写的读半边 | 「读到那个值后，我能看到写者在 Release 之前的所有写入」 |
| `AcqRel` | 读改写（`compare_exchange`、`fetch_add`…） | 同时是 Acquire 和 Release |
| `SeqCst` | 任何操作 | 在 Acq/Rel 之上再加：**所有 SeqCst 操作排成一个全局统一的先后顺序** |

**选择口诀：**

- 纯计数器、id 生成器、统计数字（别的线程不靠它来判断其他数据）→ **`Relaxed`**
- 「先准备好数据，再用一个标志告诉别人」→ 写标志 **`Release`**，读标志 **`Acquire`**
- 不想动脑、拿不准 → **`SeqCst`**（代价通常很小，先保证正确，测出瓶颈再放松）
- `compare_exchange` 要传两个：成功时的序、失败时的序（失败相当于一次 load，只能是 `Relaxed` / `Acquire` / `SeqCst`，且不能比成功的序更强）

**发布（publish）例子**（`c16_atomics_ordering` 步骤 2）：

```rust
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

static PAYLOAD_A: AtomicU64 = AtomicU64::new(0);
static PAYLOAD_B: AtomicU64 = AtomicU64::new(0);
static READY: AtomicBool = AtomicBool::new(false);

fn main() {
    let consumer = thread::spawn(|| {
        // 自旋等待标志；Acquire 读到 true 之后，写者在 Release 之前的写入一定可见
        while !READY.load(Ordering::Acquire) {
            std::hint::spin_loop();
        }
        // 这两个数据读用 Relaxed 就行：可见性已经由 READY 的 Acquire 保证
        (PAYLOAD_A.load(Ordering::Relaxed), PAYLOAD_B.load(Ordering::Relaxed))
    });
    thread::sleep(Duration::from_millis(30)); // 让消费者先开始自旋（非必需）
    PAYLOAD_A.store(42, Ordering::Relaxed); // 先写数据
    PAYLOAD_B.store(1337, Ordering::Relaxed);
    READY.store(true, Ordering::Release); // 最后亮旗：Release 把上面两次写「打包发布」
    let (a, b) = consumer.join().unwrap();
    println!("消费者看到: a = {a}, b = {b}");
    assert_eq!((a, b), (42, 1337));
}
```

```text
消费者看到: a = 42, b = 1337
```

如果把 `READY` 的两端都改成 `Relaxed`，**消费者可能读到 `READY == true` 却读到旧的 `0`**：CPU 可以把写 `READY` 重排到写 `PAYLOAD` 之前。x86 的内存模型较强，这种 bug 在 x86 上几乎看不到，**在 ARM（含 Apple Silicon）上才可能出现**——「在我机器上好好的」的经典来源。`c16_atomics_ordering` 带参数 `-- stress` 可以用 Dekker 试验尝试「抓」弱序下的违例（结果不固定，默认不跑）。

**SeqCst 的全局顺序**（Dekker 式试验：线程 1 `x=1; r1=y`，线程 2 `y=1; r2=x`）：

```text
SeqCst 3000 轮，「双方都没看到对方」的次数 = 0（必为 0）
```

用 `SeqCst` 时 `r1 == 0 && r2 == 0` 绝不可能；用 `Release/Acquire` 时理论上可能。需要这类「所有线程对先后顺序达成一致」的场景（比如互斥算法）才需要 SeqCst。

**手写自旋锁**（`c16_atomics_ordering` 步骤 4）：`lock` 用 `Acquire`，`unlock` 用 `Release`——正好对应「进临界区 / 出临界区」，保证上一个持锁者的写入对下一个持锁者可见。它同时是 `unsafe impl Sync` 的预告（16.4）：

```rust
use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

/// 一个最小自旋锁：只为了展示 Acquire/Release；真实项目请用 Mutex（会睡眠，不烧 CPU）
struct SpinLock<T> {
    locked: AtomicBool,
    data: UnsafeCell<T>,
}

// SAFETY: 只有成功拿到 `locked`（compare_exchange false→true）的线程才会访问 `data`，
// 因此同一时刻至多一个线程触碰 T；T 只需要能被「送到」别的线程（Send），不需要 Sync。
// Acquire/Release 保证上一个持锁者的写入对下一个持锁者可见。
unsafe impl<T: Send> Sync for SpinLock<T> {}

struct SpinGuard<'a, T> {
    lock: &'a SpinLock<T>,
}

impl<T> SpinLock<T> {
    const fn new(value: T) -> Self {
        SpinLock { locked: AtomicBool::new(false), data: UnsafeCell::new(value) }
    }

    fn lock(&self) -> SpinGuard<'_, T> {
        // Acquire：成功拿到锁之后，能看到前一个持锁者在 Release 之前做的所有写入
        while self.locked.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
            std::hint::spin_loop();
        }
        SpinGuard { lock: self }
    }
}

impl<T> Deref for SpinGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: 守卫存在 ⇒ 当前线程持有锁 ⇒ 独占访问
        unsafe { &*self.lock.data.get() }
    }
}

impl<T> DerefMut for SpinGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: 同上；&mut self 保证同一个守卫不会产生两个并存的 &mut
        unsafe { &mut *self.lock.data.get() }
    }
}

impl<T> Drop for SpinGuard<'_, T> {
    fn drop(&mut self) {
        // Release：之前对数据的所有写入，对下一个 Acquire 拿到锁的线程可见
        self.lock.locked.store(false, Ordering::Release);
    }
}

static LOCK: SpinLock<u64> = SpinLock::new(0);

fn main() {
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..10_000 {
                    let mut g = LOCK.lock();
                    *g += 1; // 临界区：非原子的普通加法，却是安全的
                }
            });
        }
    });
    println!("4 线程 × 10000 次，自旋锁保护下的计数 = {}", *LOCK.lock());
    assert_eq!(*LOCK.lock(), 40_000);
}
```

```text
4 线程 × 10000 次，自旋锁保护下的计数 = 40000
```

去掉那一行 `unsafe impl<T: Send> Sync for SpinLock<T> {}`，`static LOCK` 就编译不过——`UnsafeCell` 不是 `Sync`，编译器不会替你相信「我用原子标志保护了它」。这正是 `Mutex` 内部的做法，只是它用的是操作系统的睡眠/唤醒（futex / `__ulock`）而不是空转。

**原子 vs 锁怎么选：**

| | 原子类型 | Mutex / RwLock |
|---|---|---|
| 能保护什么 | **一个**机器字（整数/布尔/指针） | 任意大的数据，多个字段要保持一致 |
| 阻塞？ | 从不阻塞（lock-free / wait-free） | 竞争时睡眠等待 |
| 难度 | 内存序难、容易写出「看似对」的错码 | 简单 |
| 死锁 | 不会 | 会 |
| 适合 | 计数器、标志、id、引用计数、状态机的一个状态字 | 其它一切 |

> 🛠️ 社区实践：
> - 先写 `Mutex`，**测到它是瓶颈**才换原子。「用原子写个无锁队列」几乎总是个坏主意。
> - 想验证自己写的原子/无锁代码，用 [`loom`](https://docs.rs/loom)（穷举所有可能的线程交错与内存序重排）和 `cargo miri`（检测未定义行为、数据竞争）。
> - 推荐读 Mara Bos 的免费书 [*Rust Atomics and Locks*](https://marabos.nl/atomics/)，本节是它的极简摘要。
> - 标准库的 Rust 内存模型基本沿用 **C++20 的内存模型**，所以 C++ 的 `memory_order_*` 资料全部适用。没有 `memory_order_consume`。

> 🧠 对比：Swift 的原子类型在 `Synchronization` 模块里（`Atomic<Int>`，Swift 6 / iOS 18+），之前靠 `OSAtomic*` / `os_unfair_lock` / `atomic_fetch_add`（C 的 `stdatomic.h`）；Java 的 `AtomicInteger` / `AtomicReference`（Java 的内存模型默认类似 SeqCst，因此没有 `Ordering` 参数）；Go 的 `sync/atomic`（同样是 SeqCst 语义）。**Rust 把选择权交给你，所以多了一个参数**。

> 🔍 想不起名字时：「原子计数器」= `AtomicUsize::fetch_add`；「比较并交换」= `compare_exchange`（CAS）；「内存屏障」= `atomic::fence`（几乎用不到）；「volatile」≠ 原子，Rust 的 `volatile` 只用于内存映射 IO（`ptr::read_volatile`），**不能**用来做线程同步。

### 停止标志与优雅关闭（Stopping Background Threads）

Rust **没有**强行终止线程的 API（那会跳过 `Drop`、留下半截状态、让锁永远不释放）。停止是**协作式**的：线程自己定期检查信号，看到就收工。`c16_stop_flag` 演示了四种做法：

**1. `Arc<AtomicBool>` 停止标志**（最小的信号，`Relaxed` 就够——它是唯一要传达的信息）：

```rust
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

fn main() {
    let stop = Arc::new(AtomicBool::new(false));
    let worker = {
        let stop = Arc::clone(&stop);
        thread::spawn(move || {
            let mut n = 0u64;
            while !stop.load(Ordering::Relaxed) {
                n += 1;
                thread::sleep(Duration::from_millis(5));
            }
            n // 返回「干了多少轮」
        })
    };
    thread::sleep(Duration::from_millis(60));
    stop.store(true, Ordering::Relaxed); // 发出停止信号
    let rounds = worker.join().unwrap();
    println!("worker 已停止，干过活（rounds > 0）? {}", rounds > 0);
}
```

```text
worker 已停止，干过活（rounds > 0）? true
```

**2. 停止延迟：别在 `sleep` 里睡太久。** 循环每轮 `sleep(300ms)`，停止信号最多要等 300ms 才被看到；改成 `recv_timeout(300ms)`（把通道的发送端 drop 掉就是停止信号），或 `park_timeout` + `unpark`，**几乎立刻响应**（实测）：

```text
sleep 循环：停止延迟 ≥ 100ms ? true
recv_timeout：停止延迟 < 100ms ? true
```

**3. scope 里借用标志**，一个标志停所有 worker，不需要 `Arc`：

```rust
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

fn main() {
    let stop = AtomicBool::new(false);
    let total = AtomicU64::new(0);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                while !stop.load(Ordering::Relaxed) {
                    total.fetch_add(1, Ordering::Relaxed);
                    thread::sleep(Duration::from_millis(2));
                }
            });
        }
        thread::sleep(Duration::from_millis(40));
        stop.store(true, Ordering::Relaxed); // 一次 store，四个线程都能看到
    }); // scope 结束时自动 join 全部
    assert!(total.load(Ordering::Relaxed) > 0);
}
```

**4. RAII 守卫：句柄 drop 时自动停止并 join。** 把「发信号 + 唤醒 + join」写进 `Drop`，后台任务的生命周期就和一个值绑定了——**丢掉句柄 = 优雅关闭**，即使中途 `?` 提前返回或 panic 也会清理：

```rust
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

struct Ticker {
    stop: Arc<AtomicBool>,
    ticks: Arc<AtomicU64>,
    handle: Option<JoinHandle<()>>,
}

impl Ticker {
    fn start(period: Duration) -> Ticker {
        let stop = Arc::new(AtomicBool::new(false));
        let ticks = Arc::new(AtomicU64::new(0));
        let handle = {
            let (stop, ticks) = (Arc::clone(&stop), Arc::clone(&ticks));
            thread::spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    ticks.fetch_add(1, Ordering::Relaxed);
                    thread::park_timeout(period); // 可被 unpark 立刻叫醒的「睡眠」
                }
            })
        };
        Ticker { stop, ticks, handle: Some(handle) }
    }
}

impl Drop for Ticker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            h.thread().unpark(); // 叫醒它，别让它把剩下的 park_timeout 睡完
            h.join().unwrap();
        }
    }
}

fn main() {
    let ticker = Ticker::start(Duration::from_secs(10)); // 周期很长：如果不能被叫醒，drop 会等 10 秒
    thread::sleep(Duration::from_millis(50));
    println!("后台已经滴答过 {} 次", ticker.ticks.load(Ordering::Relaxed));
    drop(ticker); // 几乎立即返回
}
```

```text
后台已经滴答过 1 次
```

- **什么时候 `Relaxed` 不够？** 如果停止之后还要读取别的线程「在停止前写好的数据」，请用 `Release` 写 + `Acquire` 读。
- 把 `JoinHandle` 放进 `Option` 再 `take()`，是在 `Drop::drop(&mut self)` 里 `join`（`join` 需要 `self` 所有权）的惯用法——线程池的 `Drop` 也是这样写的（`p02_worker_pool`）。
- 异步世界的同类物：`tokio_util::sync::CancellationToken`（见 [ch17-async.md](ch17-async.md)）。

> 🧠 对比：Java 的 `Thread.interrupt()` + `isInterrupted()`（协作式）、Go 的 `context.Context` / `done` channel、Swift 的 `Task.isCancelled` / `Task.cancel()`、GCD 的 `DispatchWorkItem.cancel()` + `isCancelled`——全是「协作式取消」，没有哪个语言推荐强杀线程。

### 数据竞争 vs 竞态条件（Data Race vs Race Condition）

这是整章最容易混淆、也最重要的一对概念（`c16_race_condition`）：

| | **数据竞争（data race）** | **竞态条件（race condition）** |
|---|---|---|
| 定义 | 两个线程**无同步**地访问同一内存，且至少一个在**写** | 程序结果取决于线程**执行的先后顺序** |
| 性质 | 内存模型层面的**未定义行为**（C/C++/Rust 里） | **逻辑错误**，每一步单独看都「合法」 |
| 安全 Rust 里能出现吗 | **不能**。借用规则 + `Send`/`Sync` 在编译期挡住了 | **能**，编译器管不了 |
| 典型症状 | 读到撕裂的值、崩溃、诡异的内存损坏 | 余额透支、重复初始化、丢失更新 |
| 怎么避免 | 用同步类型（`Mutex`/原子/通道） | 让「检查 + 行动」处于**同一个临界区** |

**check-then-act（先检查后行动，TOCTOU）**：每次加锁都对，合起来却错：

```rust
use std::sync::{Arc, Barrier, Mutex};
use std::thread;

/// 有 bug 的取款：检查和扣款分成两次加锁
fn withdraw_buggy(balance: &Mutex<i64>, amount: i64, barrier: &Barrier) -> bool {
    let enough = *balance.lock().unwrap() >= amount; // 第一次加锁：检查（语句结束，锁释放）
    barrier.wait(); // 人为制造「两个线程都已检查完」的交错（真实情况是偶尔发生）
    if enough {
        *balance.lock().unwrap() -= amount; // 第二次加锁：扣款。此时余额可能早已不够了
        true
    } else {
        false
    }
}

/// 修复：整个「检查 + 扣款」在同一个守卫下完成
fn withdraw_fixed(balance: &Mutex<i64>, amount: i64) -> bool {
    let mut bal = balance.lock().unwrap(); // 守卫活到函数结束
    if *bal >= amount {
        *bal -= amount;
        true
    } else {
        false
    }
}

fn main() {
    let balance = Arc::new(Mutex::new(100i64));
    let barrier = Arc::new(Barrier::new(2));
    let hs: Vec<_> = (0..2)
        .map(|_| {
            let (balance, barrier) = (Arc::clone(&balance), Arc::clone(&barrier));
            thread::spawn(move || withdraw_buggy(&balance, 80, &barrier))
        })
        .collect();
    let ok = hs.into_iter().map(|h| h.join().unwrap()).filter(|ok| *ok).count();
    println!("buggy: 成功取款 {ok} 次，最终余额 = {}", balance.lock().unwrap());

    let balance = Arc::new(Mutex::new(100i64));
    let hs: Vec<_> = (0..2)
        .map(|_| {
            let balance = Arc::clone(&balance);
            thread::spawn(move || withdraw_fixed(&balance, 80))
        })
        .collect();
    let ok = hs.into_iter().map(|h| h.join().unwrap()).filter(|ok| *ok).count();
    println!("fixed: 成功取款 {ok} 次，最终余额 = {}", balance.lock().unwrap());
}
```

```text
buggy: 成功取款 2 次，最终余额 = -60
fixed: 成功取款 1 次，最终余额 = 20
```

这里用 `Barrier` 把「危险的交错」固定下来，所以每次运行结果相同；**真实世界里这个交错只是偶尔发生**，这正是竞态条件难复现的原因。

另外两个常见变种（都在 `c16_race_condition` 里）：

- **丢失更新**：`let v = *m.lock().unwrap(); *m.lock().unwrap() = v + 1;` 两个线程各加一次，结果是 1 而不是 2（输出：`两个线程各加一次，结果 = 1（期望 2）`）。正确写法 `*m.lock().unwrap() += 1;` 读-改-写都在同一个临时守卫里。
- **缓存「没有就初始化」**：`if !map.contains_key(k) { 昂贵初始化(); map.insert(k, v); }`，`contains_key` 和 `insert` 之间两个线程都通过了检查，昂贵的初始化跑了 2 次（输出：`有 bug 的版本：昂贵初始化执行了 2 次`）。修复用 `entry` API（`map.entry(k).or_insert_with(..)`，一把锁、一个调用里完成），或 `OnceLock` / `LazyLock`（输出：`entry 修复版：昂贵初始化执行了 1 次`）。

> 🔍 想不起名字时：「检查完再操作，中间被人改了」= check-then-act / TOCTOU（time-of-check to time-of-use）；「读了再写，丢了别人的更新」= lost update / read-modify-write race；「只初始化一次」= `Once`/`OnceLock`/`LazyLock`/`entry` API。

> ⚠️ 坑：**锁的作用域就是你的原子性边界**。一条 `let enough = *m.lock().unwrap() >= x;` 之后锁就没了。不要把一个逻辑上不可分的操作拆在两条语句里分别加锁。

> 🧠 对比：Java 的 `synchronized` 方法 / Swift 的 `actor` 方法都是「整个方法作为一个临界区」，天然避免了这类问题；Rust 的锁是细粒度、由你决定边界，自由度高，也更容易出错。

### 死锁（Deadlock）

经典死锁：线程 1 先锁 A 再锁 B，线程 2 先锁 B 再锁 A；各自握着一把，等对方那把，谁也走不了。

**Rust 不能在编译期防止死锁**（内存安全 ≠ 无死锁），标准库也**没有**死锁检测。`c16_deadlock_trylock` 用 `try_lock` 把「永远卡住」变成「检测到并放弃」，所以程序一定会结束：

```rust
use std::sync::{Arc, Barrier, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

/// 在 `limit` 时间内反复 try_lock；拿不到就返回 None（相当于「带超时的 lock」）
fn lock_with_timeout<T>(m: &Mutex<T>, limit: Duration) -> Option<MutexGuard<'_, T>> {
    let start = Instant::now();
    loop {
        if let Ok(g) = m.try_lock() {
            return Some(g);
        }
        if start.elapsed() >= limit {
            return None;
        }
        thread::sleep(Duration::from_millis(2));
    }
}

fn main() {
    let a = Arc::new(Mutex::new(1));
    let b = Arc::new(Mutex::new(2));
    let both_hold_first = Arc::new(Barrier::new(2)); // 确保双方都握住了第一把锁
    let both_failed = Arc::new(Barrier::new(2)); // 确保双方都失败之后才释放（让结果稳定）

    let t1 = {
        let (a, b, h, f) = (Arc::clone(&a), Arc::clone(&b), Arc::clone(&both_hold_first), Arc::clone(&both_failed));
        thread::spawn(move || {
            let _ga = a.lock().unwrap(); // 线程 1：先 A
            h.wait();
            let got_b = lock_with_timeout(&b, Duration::from_millis(100)).is_some(); // 再 B
            f.wait();
            got_b
        })
    };
    let t2 = {
        let (a, b, h, f) = (Arc::clone(&a), Arc::clone(&b), Arc::clone(&both_hold_first), Arc::clone(&both_failed));
        thread::spawn(move || {
            let _gb = b.lock().unwrap(); // 线程 2：先 B
            h.wait();
            let got_a = lock_with_timeout(&a, Duration::from_millis(100)).is_some(); // 再 A
            f.wait();
            got_a
        })
    };
    let (r1, r2) = (t1.join().unwrap(), t2.join().unwrap());
    println!("线程 1 拿到第二把锁(B)了吗? {r1}");
    println!("线程 2 拿到第二把锁(A)了吗? {r2}");
}
```

```text
线程 1 拿到第二把锁(B)了吗? false
线程 2 拿到第二把锁(A)了吗? false
```

双方都超时放弃：这就是死锁的形状。如果第二步用的是 `lock()`，程序就永远卡在这里（这时可以用调试器 `lldb -p <pid>` 然后 `thread backtrace all` 看每个线程停在哪一行，见 [x05-debugging-and-performance.md](x05-debugging-and-performance.md)）。

**死锁的四个必要条件**（打破任意一个就行）：互斥、持有并等待、不可抢占、**循环等待**。实践中最常打破的是最后一个：

**修复 1：全局统一的加锁顺序（最推荐）。** 所有代码都「先 A 后 B」，就不可能形成环。多个同类对象时，按**地址**或**id**排序加锁：

```rust
use std::sync::{Arc, Mutex};
use std::thread;

struct Account {
    id: u32,
    balance: Mutex<i64>,
}

/// 按「内存地址」决定加锁顺序。无论调用方是 transfer(a,b) 还是 transfer(b,a)，
/// 两把锁总是以同样的先后被获取 → 不会形成环 → 不会死锁。
fn transfer(from: &Account, to: &Account, amount: i64) {
    assert!(!std::ptr::eq(from, to), "不能给自己转账（同一把锁锁两次）");
    let (first, second) =
        if (from as *const Account) < (to as *const Account) { (from, to) } else { (to, from) };
    let g1 = first.balance.lock().unwrap();
    let g2 = second.balance.lock().unwrap();
    // 把守卫还原成「from / to」的角色
    let (mut from_bal, mut to_bal) = if std::ptr::eq(first, from) { (g1, g2) } else { (g2, g1) };
    *from_bal -= amount;
    *to_bal += amount;
}

fn main() {
    let acc1 = Arc::new(Account { id: 1, balance: Mutex::new(10_000) });
    let acc2 = Arc::new(Account { id: 2, balance: Mutex::new(10_000) });
    let hs: Vec<_> = (0..2)
        .map(|dir| {
            let (x, y) = (Arc::clone(&acc1), Arc::clone(&acc2));
            thread::spawn(move || {
                for _ in 0..2000 {
                    if dir == 0 {
                        transfer(&x, &y, 1); // 1 → 2
                    } else {
                        transfer(&y, &x, 1); // 2 → 1（顺序与上面相反）
                    }
                }
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    let (b1, b2) = (*acc1.balance.lock().unwrap(), *acc2.balance.lock().unwrap());
    println!("账户 {}: {b1}，账户 {}: {b2}，总额 = {}（守恒）", acc1.id, acc2.id, b1 + b2);
}
```

```text
账户 1: 10000，账户 2: 10000，总额 = 20000（守恒）
```

**修复 2：拿不到就放弃已持有的锁，退让后重试（back-off）。** 打破「持有并等待」。要让不同线程用不同的退让时间，避免两个线程同步重试形成**活锁（livelock）**；这是兜底方案，浪费 CPU：

```rust
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    let a = Arc::new(Mutex::new(0));
    let b = Arc::new(Mutex::new(0));
    let hs: Vec<_> = (0..2u64)
        .map(|i| {
            // 线程 0：先 a 后 b；线程 1：先 b 后 a（顺序相反）
            let (first, second) = if i == 0 { (Arc::clone(&a), Arc::clone(&b)) } else { (Arc::clone(&b), Arc::clone(&a)) };
            thread::spawn(move || loop {
                let g1 = first.lock().unwrap();
                match second.try_lock() {
                    Ok(mut g2) => {
                        *g2 += 1; // 两把锁都拿到了：干活
                        break;
                    }
                    Err(_) => {
                        drop(g1); // 放弃已持有的锁，打破「持有并等待」
                        thread::sleep(Duration::from_millis(1 + i * 3)); // 不同线程退让时间不同
                    }
                }
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    println!("a = {}, b = {}", a.lock().unwrap(), b.lock().unwrap());
}
```

```text
a = 1, b = 1
```

**修复 3：合并成一把锁**（`Mutex<(A, B)>`）：天然没有顺序问题，代价是两个资源不再能被独立并发访问。

另外几点：

- **同一线程重复加锁**也是死锁（自己等自己）：`let _g = m.lock().unwrap(); m.lock()` 可能死锁也可能 panic。`c16_deadlock_trylock` 步骤 5 用 `try_lock` 展示：`WouldBlock（锁被自己占着）`。
- **持锁时调用未知代码**（回调、`Drop`、trait 方法、`println!`/日志——日志库内部可能也有锁）极易形成环。对策：缩小临界区，持锁时**不要**调用外部传进来的闭包。
- 有界通道、`Barrier`、`join` 等待也可以参与死锁，不只是 `Mutex`。
- 不要用 `thread::sleep` 来「解决」死锁。

> 🛠️ 社区实践：`parking_lot` 有 `deadlock_detection` 特性（后台线程周期性检查锁等待图并打印环），开发/测试时打开很有用；`tokio-console`、`loom` 能在测试里暴露锁顺序问题；在调试器里 `thread backtrace all`（lldb）/ `thread apply all bt`（gdb）几乎总能一眼看出死锁。

> 🔍 想不起名字时：「两把锁互相等」= deadlock / 锁顺序反转（lock-order inversion）；「一直重试却谁也过不去」= livelock；「某线程总抢不到」= starvation；`try_lock` + 退让 = back-off。

### 锁的粒度与争用（Lock Granularity and Contention）

锁保护的是**数据**，不是**时间**：持锁期间别的线程全在排队，所以**临界区越短越好**。`c16_lock_granularity`：

**1. 别拿着锁干慢活。** 先在锁里把需要的数据取出来（`clone` / `mem::take` / 拷贝一个小值），释放锁，再慢慢算：

```rust
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

fn slow_work(x: u32) -> u32 {
    thread::sleep(Duration::from_millis(20)); // 假装的「慢活」
    x * 2
}

fn main() {
    let queue = Arc::new(Mutex::new(vec![1u32, 2, 3, 4]));

    let t = Instant::now();
    let hs: Vec<_> = (0..4)
        .map(|_| {
            let queue = Arc::clone(&queue);
            thread::spawn(move || {
                let guard = queue.lock().unwrap();
                let x = guard[0];
                slow_work(x); // ✗ 持锁期间干慢活：其他线程全在排队
                drop(guard);
            })
        })
        .collect();
    hs.into_iter().for_each(|h| h.join().unwrap());
    let bad = t.elapsed();

    let t = Instant::now();
    let hs: Vec<_> = (0..4)
        .map(|_| {
            let queue = Arc::clone(&queue);
            thread::spawn(move || {
                let x = {
                    let guard = queue.lock().unwrap();
                    guard[0] // ✓ 只在锁里读出需要的数据
                }; // 守卫在这里释放
                slow_work(x); // 慢活在锁外
            })
        })
        .collect();
    hs.into_iter().for_each(|h| h.join().unwrap());
    let good = t.elapsed();

    println!("持锁干活（4 × 20ms 串行）≥ 80ms ? {}", bad >= Duration::from_millis(80));
    println!("锁外干活（并行）明显更快 ? {}", good < bad);
}
```

```text
持锁干活（4 × 20ms 串行）≥ 80ms ? true
锁外干活（并行）明显更快 ? true
```

「取出来再处理」的两个常用手法：`let snapshot = m.lock().unwrap().clone();`（快照，处理期间别人仍可写原数据）和 `let batch = std::mem::take(&mut *m.lock().unwrap());`（把整个 `Vec` 换走，原位留下空 `Vec`，适合「攒一批再处理」）。

**2. 减少争用的终极办法：少共享。** 8 个线程各加 20 万次（`c16_lock_granularity` 步骤 3，debug 构建，耗时每次不同，只看相对大小）：

| 方案 | 做法 | 耗时（本机 debug） |
|---|---|---|
| A 全局锁 | 每次 `+1` 都 `lock()` | 237.87ms |
| B 本地累加 | 每个线程先在**局部变量**里加，最后合并一次 | 3.62ms |
| C 分片锁 | `Vec<Mutex<u64>>`，线程按编号落到不同的锁上 | 44.62ms |

B 比 A 快两个数量级。能「各算各的、最后合并」就别共享（`fork-join`/`map-reduce` 的本质，见 16.5）；必须共享时，考虑**分片（sharding）**（`dashmap` 就是分片的 `HashMap`）；只是计数器就用原子。

**3. 临时守卫的存活范围（edition 2024 的变化）。** 守卫是个值，它什么时候 drop 决定了锁什么时候释放。表达式里产生的**临时守卫**可能比你想的活得久：

```rust
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(vec![1, 2, 3]);

    // (a) let 语句：守卫是这条语句里的临时值，分号处释放
    let first = m.lock().unwrap().first().copied();
    println!("(a) let 之后锁已释放? {}（first = {first:?}）", m.try_lock().is_ok()); // true

    // (b) if let 的「体」里：守卫还活着
    if let Some(x) = m.lock().unwrap().first() {
        println!("(b) if let 体内（x = {x}），锁被占着? {}", m.try_lock().is_err()); // true
    }

    // (c) if let ... else：edition 2024 起，条件里的临时值在进入 else 之前就释放了；
    //     2021 及更早版本里，else 分支里它仍然活着（经典死锁来源）
    if let Some(x) = m.lock().unwrap().get(99) {
        println!("不会走到这里 {x}");
    } else {
        println!("(c) else 分支里，锁已释放? {}（edition 2024 → true；2021 → false）", m.try_lock().is_ok());
    }

    // (d) match：条件表达式里的临时值活到整个 match 结束（2024 里依然如此）
    match m.lock().unwrap().len() {
        3 => println!("(d) match 分支内，锁被占着? {}", m.try_lock().is_err()), // true
        _ => unreachable!(),
    }
}
```

```text
(a) let 之后锁已释放? true（first = Some(1)）
(b) if let 体内（x = 1），锁被占着? true
(c) else 分支里，锁已释放? true（edition 2024 → true；2021 → false）
(d) match 分支内，锁被占着? true
```

经验：想早点放锁，就先 `let x = m.lock().unwrap().xxx();` 取出结果，再 `match` / `if`。同样的坑也出现在 `while let Ok(job) = rx.lock().unwrap().recv() { ... }`（守卫活过整个循环体）和 `for x in m.lock().unwrap().iter() { ... }`（守卫活过整个 `for`）。

**4. 不要把 `std::sync::MutexGuard` 持有过 `.await`。** 在 async 代码里这既可能死锁（持锁的任务被挂起，别的任务来争同一把锁），也会让 future 变成 `!Send`。第 17 章讲解：短临界区用 `std::sync::Mutex`（不跨 await），要跨 await 用 `tokio::sync::Mutex`。

### thread_local!：每个线程一份的「全局变量」

`thread_local!` 声明的 `static` **在每个线程里各有一份独立的值**，互不影响，所以**不需要锁**（`c16_thread_local`）。

```rust
use std::cell::{Cell, RefCell};
use std::thread;

thread_local! {
    /// 每个线程一份的计数器。`const { ... }`：初始化是编译期常量，访问时不用检查「是否已初始化」
    static COUNTER: Cell<u32> = const { Cell::new(0) };

    /// 每个线程一份的日志缓冲。非 const 初始化 → 第一次访问时惰性初始化
    static LOG: RefCell<Vec<String>> = RefCell::new(vec![String::from("(线程创建时的初始行)")]);
}

fn bump() -> u32 {
    COUNTER.set(COUNTER.get() + 1); // Cell 的快捷方法：set / get
    COUNTER.get()
}

fn main() {
    bump();
    bump();
    println!("主线程 COUNTER = {}", COUNTER.get()); // 2
    let child = thread::spawn(|| {
        let at_start = COUNTER.get(); // 新线程看到的是初始值 0，而不是主线程的 2
        for _ in 0..5 {
            bump();
        }
        (at_start, COUNTER.get())
    })
    .join()
    .unwrap();
    println!("子线程：开始时 = {}，加 5 次后 = {}", child.0, child.1);
    println!("主线程 COUNTER 仍然 = {}（没被子线程改动）", COUNTER.get());

    // with 与 Cell 的快捷方法
    println!("replace(99) 返回旧值: {}，现在 {}", COUNTER.replace(99), COUNTER.get());
    println!("take() 取走并复位为 Default(0): {}，现在 {}", COUNTER.take(), COUNTER.get());

    // RefCell 的 with_borrow / with_borrow_mut
    LOG.with_borrow_mut(|log| log.push(String::from("主线程写了一行")));
    LOG.with_borrow(|log| println!("主线程的日志（{} 行）: {log:?}", log.len()));
    thread::spawn(|| LOG.with_borrow(|log| println!("子线程的日志（{} 行）: {log:?}", log.len())))
        .join()
        .unwrap();
}
```

```text
主线程 COUNTER = 2
子线程：开始时 = 0，加 5 次后 = 5
主线程 COUNTER 仍然 = 2（没被子线程改动）
replace(99) 返回旧值: 2，现在 99
take() 取走并复位为 Default(0): 99，现在 0
主线程的日志（2 行）: ["(线程创建时的初始行)", "主线程写了一行"]
子线程的日志（1 行）: ["(线程创建时的初始行)"]
```

要点：

- 访问：`KEY.with(|v| ...)`（通用）。`LocalKey<Cell<T>>` 有 `set/get/take/replace` 快捷方法，`LocalKey<RefCell<T>>` 有 `with_borrow/with_borrow_mut/set/take/replace`。
- **值的类型不需要是 `Send`/`Sync`**（它永远不会离开自己的线程）：可以放 `Rc`、`RefCell`、不可跨线程的句柄。
- 懒初始化：线程第一次访问时才运行初始化表达式；`const { ... }` 写法跳过「是否已初始化」检查，更快（clippy 的 `missing_const_for_thread_local` 会提醒你）。
- 线程结束时，它的 thread-local 值被 `drop`（主线程退出时的析构**不保证**会运行，别在里面做必须完成的事）。
- 线程 A 的 thread-local 值**不能被线程 B 读到**；要汇总就让线程把结果作为返回值/消息送出来。
- 访问正在销毁中的 thread-local 会 panic；`try_with` 返回 `Result` 避免它。
- 不用 `thread_local!` 而写 `static COUNTER: Cell<u32> = Cell::new(0);` 是 E0277（`Cell` 不是 `Sync`，static 要求 `Sync`）：

```rust,compile_fail,E0277
use std::cell::Cell;

static COUNTER: Cell<u32> = Cell::new(0);

fn main() {
    COUNTER.set(1);
}
```

```text
error[E0277]: `Cell<u32>` cannot be shared between threads safely
 --> src/main.rs:3:17
  |
3 | static COUNTER: Cell<u32> = Cell::new(0);
  |                 ^^^^^^^^^ `Cell<u32>` cannot be shared between threads safely
  |
  = help: the trait `Sync` is not implemented for `Cell<u32>`
  = note: if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` or `std::sync::atomic::AtomicU32` instead
  = note: shared static variables must have a type that implements `Sync`
```

> 🛠️ 社区实践：thread-local 的典型用途：**每线程的随机数生成器**（`rand::thread_rng()` 内部就是）、**可复用的缓冲区**（避免每次分配）、**每线程的统计计数**（最后合并）、`tracing` 的当前 span 上下文、「当前线程 id」缓存。

> 🧠 对比：C++ 的 `thread_local` 关键字、Java 的 `ThreadLocal<T>`、Swift/Foundation 的 `Thread.current.threadDictionary`、pthread 的 `pthread_key_create`。注意 **async 任务会在线程间迁移**，所以在 `tokio` 里 thread-local 不能当作「任务局部」使用，要用 `tokio::task_local!`（第 17 章）。

---

## 16.4 用 Send 和 Sync 扩展并发（Extensible Concurrency with the Send and Sync Traits）

> 配套演示：`c16_send_sync`

到目前为止，本章几乎所有并发工具（`thread`、`mpsc`、`Mutex`、`Arc`……）都在**标准库**里，不是语言的一部分。唯一内置在语言里的并发概念，是 `std::marker` 里的两个**标记 trait（marker trait）**：`Send` 和 `Sync`。它们让编译器能检查你**自己写的类型**和**第三方库的类型**是否可以安全地用于并发——这正是「无畏并发」背后的机制。

它们是**自动 trait（auto trait）**：没有任何方法，由编译器根据**字段自动推导**——一个类型的所有字段都是 `Send`，它就自动是 `Send`；`Sync` 同理。你几乎不用手写 `impl`。

### Send：允许在线程间转移所有权（Transferring Ownership Between Threads）

> `T: Send` ⇔ 类型 `T` 的**值**可以被**移动**到另一个线程里去。

`thread::spawn` 的签名要求闭包 `F: Send + 'static`，返回值 `T: Send + 'static`：闭包里捕获的每个值都必须是 `Send`，因为它们要被搬进新线程。几乎所有类型都是 `Send`，例外：

- **`Rc<T>`**：引用计数不是原子的。若克隆出来的 `Rc` 被送到别的线程，两个线程可能同时改计数 → 计数错乱。（16.3 的 E0277）
- **裸指针 `*const T` / `*mut T`**：编译器对它指向的东西什么都不保证。
- **`MutexGuard`**：有些系统要求「谁加的锁谁解锁」。
- 任何**包含**上述类型的类型（`Arc<Cell<i32>>` 里的 `Cell` 不是 `Sync`，所以 `Arc<Cell<i32>>` 不是 `Send`）。

### Sync：允许被多个线程同时引用（Accessing from Multiple Threads）

> `T: Sync` ⇔ `&T`（共享引用）可以被**发送**到别的线程。换句话说：`T: Sync` ⇔ `&T: Send`。

直觉：如果多个线程同时拿着 `&T` 读取/操作它是安全的，那 `T` 就是 `Sync`。

- 基本类型、`String`、`Vec<T>`（`T: Sync`）等没有内部可变性的类型都是 `Sync`，因为多个线程同时**只读**不会有问题。
- **有内部可变性但没有同步的类型不是 `Sync`**：`Cell<T>`、`RefCell<T>`（运行时借用计数不是线程安全的）、`Rc<T>`、`mpsc::Receiver<T>`。
- **有内部可变性且带同步的类型是 `Sync`**：`Mutex<T>`、`RwLock<T>`、`Atomic*`、`mpsc::Sender<T>`（1.72 起）。

`Send` 和 `Sync` 两个维度**互相独立**：

| | `Sync` | 非 `Sync` |
|---|---|---|
| **`Send`** | 绝大多数类型：`i32`、`String`、`Arc<Mutex<T>>`、`Mutex<T>`、原子类型 | `Cell<T>`、`RefCell<T>`、`Receiver<T>`：可以**搬走**，但不能**共享引用** |
| **非 `Send`** | `MutexGuard<T>`：不能搬到别的线程，但可以共享它的 `&` | `Rc<T>`、裸指针、`Weak`（`rc::Weak`）：哪儿也去不了 |

#### 两个关键的「规则公式」

- `Arc<T>`：`Send + Sync` ⇔ `T: Send + Sync`。（`Arc` 让**多个线程同时拥有** `&T`，所以要求 `T: Sync`；最后一个线程会在自己那里 drop `T`，所以要求 `T: Send`。）
- `Mutex<T>`：`Send + Sync` ⇔ `T: Send`（注意**只**需要 `T: Send`，不需要 `T: Sync`）。锁保证同一时刻只有一个线程碰 `T`，所以 `T` 不需要被多个线程「同时」引用——这就是为什么 `Arc<Mutex<Cell<i32>>>` 合法而 `Arc<Cell<i32>>` 不合法：**`Mutex` 能把 `!Sync` 的类型变成 `Sync`**。
- `RwLock<T>`：`Sync` ⇔ `T: Send + Sync`（多个读者同时拿 `&T`，所以要 `Sync`）。
- `&T: Send` ⇔ `T: Sync`；`&mut T: Send` ⇔ `T: Send`。

### 一张真实的类型表（编译期探测的结果）

下面这张表**不是手写的**：`c16_send_sync` 用一个编译期探测技巧（见下一小节）对每个类型逐个判断，打印出来：

```text
  ── 两者皆有（放心用）
  i32                            Send ✓  Sync ✓   基本类型
  String                         Send ✓  Sync ✓   拥有所有权的普通数据
  Vec<i32>                       Send ✓  Sync ✓   容器随元素而定
  &'static str                   Send ✓  Sync ✓   共享引用：T: Sync 则 &T: Send
  Arc<i32>                       Send ✓  Sync ✓   Arc<T>: Send+Sync ⇔ T: Send+Sync
  Mutex<i32>                     Send ✓  Sync ✓   Mutex<T>: Sync ⇔ T: Send（锁让「读写」互斥）
  RwLock<Vec<i32>>               Send ✓  Sync ✓   RwLock<T>: Sync ⇔ T: Send+Sync
  Arc<Mutex<Vec<i32>>>           Send ✓  Sync ✓   最常见的共享可变状态
  std::sync::atomic::AtomicUsize Send ✓  Sync ✓   原子类型
  Sender<i32>                    Send ✓  Sync ✓   自 Rust 1.72 起 Sender 也是 Sync
  ── Send 但不是 Sync（可以搬走，不能共享引用）
  Cell<i32>                      Send ✓  Sync ✗   无同步的内部可变性
  RefCell<i32>                   Send ✓  Sync ✗   运行时借用计数不是线程安全的
  Receiver<i32>                  Send ✓  Sync ✗   single consumer：不能多线程同时 recv
  ── 不是 Send 但是 Sync（极少见）
  MutexGuard<'static, i32>       Send ✗  Sync ✓   有些系统要求「谁加锁谁解锁」
  ── 两者皆无（只能待在一个线程里）
  Rc<i32>                        Send ✗  Sync ✗   引用计数不是原子的
  *const i32                     Send ✗  Sync ✗   裸指针：编译器什么都不保证
  *mut i32                       Send ✗  Sync ✗   同上
  Arc<Cell<i32>>                 Send ✗  Sync ✗   Arc<T> 要求 T: Sync，Cell 不满足
  Arc<RefCell<i32>>              Send ✗  Sync ✗   同上
  Box<dyn Fn()>                  Send ✗  Sync ✗   dyn 默认不带 Send/Sync
  Box<dyn Fn() + Send>           Send ✓  Sync ✗   加上 Send 就可以（但还不是 Sync）
  Box<dyn Fn() + Send + Sync>    Send ✓  Sync ✓   两个都加
  std::rc::Weak<i32>             Send ✗  Sync ✗   Rc 的弱引用同样不行
  std::sync::Weak<i32>           Send ✓  Sync ✓   Arc 的弱引用可以
```

> ⚠️ 坑：**`dyn Trait` 默认既不 `Send` 也不 `Sync`**。想把 `Box<dyn Fn()>` 送到别的线程，要写成 `Box<dyn Fn() + Send>`（线程池的 `Job` 类型就是 `Box<dyn FnOnce() + Send + 'static>`）。忘了写 `+ Send` 是线程池代码里最常见的 E0277。

> 🔍 想不起名字时：「这个类型能不能跨线程」= 看它是不是 `Send`；「能不能多线程共享引用」= `Sync`；错误信息里的 `cannot be sent between threads safely` = 缺 `Send`，`cannot be shared between threads safely` = 缺 `Sync`。

### 怎样「查」一个类型是不是 Send / Sync

**1. 在函数签名里写约束（最常用）：**

```rust
use std::sync::{Arc, Mutex};

fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

struct Plain {
    #[allow(dead_code)]
    id: u32,
    #[allow(dead_code)]
    name: String,
}

fn main() {
    assert_send::<Plain>();
    assert_sync::<Plain>();
    assert_send::<Arc<Mutex<i32>>>();
    assert_sync::<Arc<Mutex<i32>>>();
    // assert_send::<std::rc::Rc<i32>>(); // ← 取消注释 → 编译失败 E0277
}
```

在库里，常见做法是写一个「**编译期测试**」确保你的公开类型保持 `Send`/`Sync`，避免将来有人加了个 `Rc` 字段导致使用者全部编译失败：`const _: fn() = || { fn assert_send<T: Send>() {} assert_send::<MyType>(); };`。

**2. 想**打印**出 true/false（而不是让编译失败）：用「探针」技巧。给探针类型同时提供一个 trait 里的默认常量（`false`）和一个**带约束**的固有常量（`true`）；固有常量在约束满足时优先被选中，否则退回 trait 里的 `false`：

```rust
use std::marker::PhantomData;
use std::rc::Rc;

trait NotSend {
    const IS_SEND: bool = false;
}
impl<T: ?Sized> NotSend for T {}
struct ProbeSend<T: ?Sized>(PhantomData<T>);
impl<T: ?Sized + Send> ProbeSend<T> {
    const IS_SEND: bool = true;
}

fn main() {
    println!("i32  Send = {}", ProbeSend::<i32>::IS_SEND); // true
    println!("Rc   Send = {}", ProbeSend::<Rc<i32>>::IS_SEND); // false
    assert!(ProbeSend::<String>::IS_SEND);
    assert!(!ProbeSend::<*const u8>::IS_SEND);
}
```

```text
i32  Send = true
Rc   Send = false
```

（只对**具体类型**有效，对泛型参数无效。`static_assertions` crate 里的 `assert_impl_all!` / `assert_not_impl_any!` 做的是同样的事。）

### 自定义类型：由字段自动推导，以及怎样「故意」把它变成 !Send

```rust
use std::marker::PhantomData;
use std::rc::Rc;

fn assert_send<T: Send>() {}

#[allow(dead_code)]
struct Plain {
    id: u32,
    name: String,
}

#[allow(dead_code)]
struct HasRc {
    shared: Rc<i32>, // 只要有一个字段是 Rc → 整体 !Send !Sync
}

/// 用 PhantomData<*const ()> 给类型打上「!Send + !Sync」的标记，而不改变它的大小
#[allow(dead_code)]
struct MainThreadOnly {
    id: u32,
    _not_send: PhantomData<*const ()>,
}

fn main() {
    assert_send::<Plain>(); // 字段全是 Send+Sync → 自动 Send+Sync
    // assert_send::<HasRc>(); // E0277
    // assert_send::<MainThreadOnly>(); // E0277
    assert_eq!(std::mem::size_of::<MainThreadOnly>(), std::mem::size_of::<u32>()); // PhantomData 不占空间
}
```

`PhantomData<*const ()>`（零大小）是让一个类型 `!Send + !Sync` 的标准技巧：该类型代表「必须留在创建它的线程」的东西——比如只能在主线程使用的 UI 句柄、线程局部的上下文、持有 `thread_local` 引用的令牌。想「只 `!Send` 但保持 `Sync`」之类的细粒度控制，可以对 `PhantomData<*mut ()>`（`!Send + !Sync`）加一个手写的 `unsafe impl Sync`。

> 💡 小知识：想给自己的类型写 `impl !Send for MyType {}`（负实现，negative impl）目前**只能在 nightly** 用；稳定版 Rust 里就是用上面的 `PhantomData<*const ()>` 方式。

### 手动实现 Send 和 Sync 是 unsafe 的（Implementing Send and Sync Manually Is Unsafe）

`Send`/`Sync` 是 **`unsafe trait`**：由字段自动推导出来的结果永远是安全的，但如果你要**手动**为包含裸指针之类的类型声明它们，就等于对编译器说「**我保证**这个类型跨线程是安全的」——保证错了就是未定义行为，编译器不会替你检查。

`c16_send_sync` 的例子：一个包装 `*mut u32` 的类型 `SendPtr`，让三个线程通过它写入一块缓冲区里互不重叠的下标。

没有 `unsafe impl` 时，E0277：

```rust,compile_fail,E0277
use std::thread;

struct SendPtr(*mut u32);

fn main() {
    let mut x = 0u32;
    let p = SendPtr(&mut x);
    thread::spawn(move || {
        let _p = p;
    })
    .join()
    .unwrap();
}
```

```text
error[E0277]: `*mut u32` cannot be sent between threads safely
   --> src/main.rs:8:19
    |
  8 |       thread::spawn(move || {
    |       ------------- ^------
    |       |             |
    |  _____|_____________within this `{closure@src/main.rs:8:19: 8:26}`
    | |     |
    | |     required by a bound introduced by this call
  9 | |         let _p = p;
 10 | |     })
    | |_____^ `*mut u32` cannot be sent between threads safely
    |
    = help: within `{closure@src/main.rs:8:19: 8:26}`, the trait `Send` is not implemented for `*mut u32`
note: required because it appears within the type `SendPtr`
   --> src/main.rs:3:8
    |
  3 | struct SendPtr(*mut u32);
    |        ^^^^^^^
```

加上 `unsafe impl`，**并写清楚安全理由（SAFETY 注释）**：

```rust
use std::thread;

/// 指向一段 u32 缓冲区的裸指针。裸指针默认既不 Send 也不 Sync。
#[derive(Clone, Copy)]
struct SendPtr(*mut u32);

// SAFETY: 本程序保证——
//   1. 指针指向的 Vec 在所有使用它的线程结束之前一直存活（thread::scope 保证）；
//   2. 不同线程只写入互不重叠的下标，没有任何两个线程访问同一个元素；
//   3. 写入期间没有任何其他代码持有这个 Vec 的引用。
// 因此跨线程传递这个指针不会产生数据竞争。编译器无法验证这三点，所以必须 unsafe。
unsafe impl Send for SendPtr {}
unsafe impl Sync for SendPtr {}

impl SendPtr {
    /// # Safety
    /// 调用者必须保证 `i` 在缓冲区范围内，且没有其他线程同时访问下标 `i`。
    unsafe fn write_at(&self, i: usize, v: u32) {
        unsafe { *self.0.add(i) = v };
    }
}

fn main() {
    let mut buffer = vec![0u32; 12];
    let ptr = SendPtr(buffer.as_mut_ptr());
    let len = buffer.len();
    thread::scope(|s| {
        for t in 0..3usize {
            s.spawn(move || {
                // 每个线程只写自己负责的 4 个下标：t*4 .. t*4+4（互不重叠）
                for i in (t * 4)..(t * 4 + 4) {
                    assert!(i < len);
                    // SAFETY: i < len（上面断言），且不同线程的下标区间不相交；buffer 在 scope 结束前一直存活。
                    unsafe { ptr.write_at(i, (t * 100 + i) as u32) };
                }
            });
        }
    });
    println!("{buffer:?}");
}
```

```text
[0, 1, 2, 3, 104, 105, 106, 107, 208, 209, 210, 211]
```

> ⚠️ 坑（**非常隐蔽**）：上面的 `write_at` 是**方法**，闭包里 `ptr.write_at(..)` 会捕获**整个** `ptr`（`SendPtr: Send`）。如果改成直接写 `*ptr.0.add(i) = v`，Rust 2021+ 的「不相交字段捕获」让闭包只捕获字段 `ptr.0`（一个 `*mut u32`），而裸指针不是 `Send`，**你辛苦写的 `unsafe impl Send` 白写了**，编译器报：

```rust,compile_fail,E0277
use std::thread;

struct SendPtr(*mut u32);
unsafe impl Send for SendPtr {}

fn main() {
    let mut x = 0u32;
    let p = SendPtr(&mut x);
    thread::spawn(move || {
        unsafe { *p.0 = 5 }; // 闭包只捕获 p.0（裸指针），而不是整个 p
    })
    .join()
    .unwrap();
}
```

```text
error[E0277]: `*mut u32` cannot be sent between threads safely
   --> src/main.rs:9:19
    |
  9 |     thread::spawn(move || {
    |                   ^^^^^^^ `*mut u32` cannot be sent between threads safely
    |
    = help: within `{closure@src/main.rs:9:19: 9:26}`, the trait `Send` is not implemented for `*mut u32`
note: required because it's used within this closure
```

   修复：通过方法访问（如上），或在闭包里先 `let p = p;` 强制整体捕获。

手写 `unsafe impl Send/Sync` 的几条原则：

1. **优先不写。** 先想想能不能用 `Mutex` / `Arc` / `AtomicPtr` / 通道组合出来。
2. 为**自己拥有的、没有别名的**裸指针（比如手写的链表、FFI 句柄）写 `Send` 通常是合理的；为**有共享别名**的写 `Sync` 要特别小心。
3. 写上 **`// SAFETY:` 注释**，列出你依赖的不变量。
4. 用 `cargo miri test` 和 `loom` 检查。
5. 泛型包装要带约束：`unsafe impl<T: Send> Sync for SpinLock<T> {}`，别写成 `unsafe impl<T> Sync`（那就是无条件放行任何 `T`，包括 `Rc`）。

> 🛠️ 社区实践：标准库的 `Mutex<T>`、`Arc<T>`、`mpsc` 内部都是这样 `unsafe impl` 出来的——**unsafe 被封装在一个小而可审计的抽象里，对外提供安全的 API**。这是 Rust 并发的分工：写 `unsafe` 的人（标准库、`crossbeam`、`parking_lot`）负责证明，用 safe Rust 的人（你）由编译器兜底。

> 🧠 对比：
> - **Swift**：`Sendable` 协议（Swift 5.5+，Swift 6 严格并发检查默认开启）、`@Sendable` 闭包、`@MainActor`、`actor` 隔离、`@unchecked Sendable`（≈ Rust 的 `unsafe impl Send`：「我保证，别查」）。Rust 的 `Send` ≈ `Sendable`，没有「共享可变引用」那一维（`Sync`）单独的名字，因为 Rust 把引用也纳入类型系统。`Sendable` 迁移的痛苦（一大堆警告）就是 Rust 从第一天就在强制的东西。
> - **Java**：没有对应机制，靠 `synchronized` / `volatile` / `java.util.concurrent` 文档约定；`@ThreadSafe` / `@NotThreadSafe` 注解（`javax.annotation.concurrent`）只是注释，编译器不检查。
> - **Go**：没有检查，靠 `-race` 检测器在**运行时**发现数据竞争（只对跑到的路径有效）。
> - **C++**：没有对应物；`std::thread` 接受任何可调用对象，是否线程安全全看你自己。

### Send/Sync 与 'static 的关系

很容易混淆，所以单独列一下：

| | 回答的问题 | 例子 |
|---|---|---|
| `Send` | 这个值能不能**搬**到别的线程 | `Rc<i32>`：满足 `'static`，**不**满足 `Send` |
| `Sync` | 这个值的 `&T` 能不能**共享**给别的线程 | `Cell<i32>`：`Send`，**不**满足 `Sync` |
| `'static` | 这个值里有没有**借用**局部变量（不含非静态引用） | `&'static str`：满足 `'static`；`&String`（指向局部）：不满足 |

`thread::spawn` 同时要求 `Send + 'static`；`thread::scope` 的 `s.spawn` 去掉了 `'static`（线程保证先结束），但仍要求 `Send`。

> 🛠️ 社区实践：在 `tokio` 里，`tokio::spawn(fut)` 要求 `fut: Send + 'static`。「future is not `Send`」是 async Rust 最常见的编译错误，多半是 `Rc`、`RefCell`、`MutexGuard` 被持有过一个 `.await`。这就是 `Send` 在 async 里的体现，第 17 章会详细讲。

---

## 16.5 把零件拼起来：并行计算与常见并发模式

> 配套演示：`c16_fork_join`、`c16_pipeline`、`p02_worker_pool`（旗舰）、`e16_rayon`（lab-ext）

前面的小节每次讲一个零件，这一节看它们怎么组合成「能干活」的模式。

### fork-join：分叉—汇合（`c16_fork_join`）

套路：**把数据切块 → 每块交给一个 scoped 线程 → 各自算出部分结果 → 汇合**。`thread::scope` 让线程直接借用切片，不需要 `Arc`，也不拷贝数据。

```rust
use std::thread;

fn is_prime(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

fn count_primes(range: std::ops::Range<u32>) -> usize {
    range.filter(|&n| is_prime(n)).count()
}

fn main() {
    const N: u32 = 200_000;
    let threads = 4;
    let serial = count_primes(2..N);

    // 静态切块：把 2..N 平均切成 threads 块，每块一个线程
    let chunk = (N - 2).div_ceil(threads as u32);
    let parallel: usize = thread::scope(|s| {
        let handles: Vec<_> = (0..threads as u32)
            .map(|i| {
                let lo = 2 + i * chunk;
                let hi = (lo + chunk).min(N);
                s.spawn(move || count_primes(lo..hi.max(lo)))
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    });
    println!("串行结果 {serial}，并行结果 {parallel}，相等 ? {}", serial == parallel);
    assert_eq!(serial, parallel);
}
```

```text
串行结果 17984，并行结果 17984，相等 ? true
```

`c16_fork_join` 在 `--release` 下的实测（本机 10 核，`N = 2_000_000`，耗时每次不同，只看相对大小；debug 构建的比例类似，只是绝对值大 3~5 倍）：

```text
串行结果 148933，并行结果 148933，相等 ? true
耗时：串行 374.3ms，静态切块 8 线程 43.8ms
动态分配结果 148933，与串行相等 ? true
耗时：动态分配 37.8ms
par_sort 结果与标准库排序一致 ? true
耗时：sort_unstable 43.7ms，par_sort(depth=3) 12.9ms
```

四点经验：

1. **负载均衡**：静态切块里每个线程的工作量可能不同（越大的数越难判断素数，最后一块最慢），**最慢的块决定总时间**。改用**动态分配**——一个 `AtomicUsize` 当「任务游标」，每个线程 `fetch_add(1)` 领下一小块——谁闲谁取，通常更均衡：

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    const BLOCKS: usize = 40;
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let b = next.fetch_add(1, Ordering::Relaxed); // 领一个块号
                if b >= BLOCKS {
                    break;
                }
                // ...处理第 b 块...
                done.fetch_add(1, Ordering::Relaxed);
            });
        }
    });
    assert_eq!(done.load(Ordering::Relaxed), BLOCKS); // 每块恰好被一个线程处理
}
```

2. **map-reduce**：并行单词统计时，每个线程用**本地** `HashMap`，最后再合并，避免共享一个 `Mutex<HashMap>` 的争用（`c16_fork_join` 步骤 3）。
3. **并行写入输出**：`input.chunks(n).zip(output.chunks_mut(n))`，每个线程处理一对不相交的块（步骤 5）。
4. **递归 fork-join**：并行归并排序，`split_at_mut` 得到两半互不重叠的可变借用，一半 `s.spawn`、一半当前线程做，`scope` 结束即汇合；`depth` 限制线程数（`2^depth`）。这就是 `rayon::join` 的原理：

```rust
use std::thread;

fn par_sort(v: &mut [u32], depth: u32) {
    if depth == 0 || v.len() < 4096 {
        v.sort_unstable(); // 小数组/到达深度：串行排序
        return;
    }
    let mid = v.len() / 2;
    {
        let (left, right) = v.split_at_mut(mid); // 两半互不重叠的可变借用
        thread::scope(|s| {
            s.spawn(|| par_sort(left, depth - 1)); // fork：左半交给新线程
            par_sort(right, depth - 1); // 右半在当前线程做（少开一个线程）
        }); // join：scope 结束时两边都排好了
    }
    // 归并：借助临时缓冲
    let mut merged = Vec::with_capacity(v.len());
    let (mut i, mut j) = (0, mid);
    while i < mid && j < v.len() {
        if v[i] <= v[j] {
            merged.push(v[i]);
            i += 1;
        } else {
            merged.push(v[j]);
            j += 1;
        }
    }
    merged.extend_from_slice(&v[i..mid]);
    merged.extend_from_slice(&v[j..]);
    v.copy_from_slice(&merged);
}

fn main() {
    let mut seed: u64 = 12345;
    let mut data: Vec<u32> = (0..50_000)
        .map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as u32
        })
        .collect();
    par_sort(&mut data, 3); // 最多 2^3 = 8 路并行
    assert!(data.windows(2).all(|w| w[0] <= w[1]));
}
```

> ⚠️ 坑：并行**不一定更快**。线程创建、同步、缓存失效都有成本；工作量太小（比如只算几微秒）时并行反而慢。判断标准：先**测**（`Instant` / `criterion`），再决定；先把串行版本的算法优化好。

> 🛠️ 社区实践：手写 `scope + chunks` 适合「简单、一次性」的并行；一旦涉及迭代器链、分块策略、任务窃取（work stealing）、嵌套并行，直接用 [`rayon`](https://docs.rs/rayon)：把 `.iter()` 换成 `.par_iter()`。因为 `Send`/`Sync` 在编译期就卡住了数据竞争，所以这个替换**要么编译不过，要么就是安全的**（见下面的 `e16_rayon`）。

### 流水线：多级线程 + 有界通道 + 级联关闭（`c16_pipeline`）

```text
 generate ──▶ [sync_channel] ──▶ transform ×3 workers ──▶ [sync_channel] ──▶ tag ──▶ [sync_channel] ──▶ sink
 (1 线程)        有界队列        (共享一个 Receiver)          有界队列      (1 线程)      有界队列      (主线程，按序号重排)
```

这个程序把 16.2 的零件全用上了：

- **有界通道**连接每一级：下游慢，上游自动被「背压」拖慢，内存不会无限涨。
- **并行 stage**：3 个 worker 共享 `Arc<Mutex<Receiver<_>>>`，**取任务时短暂持锁，处理时不持锁**。
- **乱序重排**：并行 worker 会把顺序打乱；条目带上序号 `seq`，终点用 `BTreeMap` 做「重排缓冲」，按序交付。
- **关闭是级联的，靠所有权**：生成器发完 → 它的 `SyncSender` drop → worker 的 `recv` 返回 `Err` → worker 退出并 drop 下游发送端 → ……不需要「毒丸」消息，也不需要共享的停止标志。
- **取消也是级联的**：终点提前 drop 接收端 → 上一级 `send` 失败 → 逐级向上游传播。

核心：一个并行 stage 的 worker。

```rust,ignore
// 摘自 c16_pipeline.rs（完整可运行版在文件里）
let workers: Vec<JoinHandle<usize>> = (0..WORKERS)
    .map(|w| {
        let shared_rx = Arc::clone(&shared_rx);
        let mid_tx = mid_tx.clone();
        thread::Builder::new().name(format!("transform-{w}")).spawn(move || {
            let mut done = 0;
            loop {
                // 先取任务（临时守卫在这条语句结束时释放），再去干活：别拿着锁处理！
                let msg = shared_rx.lock().unwrap().recv();
                let Ok(item) = msg else { break }; // 上游关闭 → 收工
                thread::sleep(Duration::from_micros(300 * (item.payload % 5))); // 耗时不均匀
                let out = Item { seq: item.seq, payload: item.payload * item.payload };
                if mid_tx.send(out).is_err() {
                    break; // 下游取消 → 我也收工
                }
                done += 1;
            }
            done
        }).unwrap()
    })
    .collect();
drop(mid_tx);    // 原始发送端必须 drop，否则下游永远等不到「结束」
drop(shared_rx); // 主线程手里的这份 Arc 也要放掉，worker 们全退出后 Receiver 才会被真正销毁
```

真实输出：

```text
── [1] 完整跑一遍：200 个条目 ──
  生成 200，各 worker 处理数之和 = 200，tag 处理 200，终点交付 200
  每个 worker 都分到了活（各自 > 0）? true   （具体谁处理多少不固定）
  前 3 条: ["#000 1² = 1 (奇)", "#001 2² = 4 (偶)", "#002 3² = 9 (奇)"]
  后 2 条: ["#198 199² = 39601 (奇)", "#199 200² = 40000 (偶)"]
  交付顺序与生成顺序完全一致（重排缓冲生效）? true

── [2] 提前取消：终点只要前 10 个就走，上游逐级停下 ──
  终点取到 10 条；计划生成 100000，实际只生成了 < 1000 条? true
  （生成器领先终点的距离受通道容量限制：背压 + 取消，不会白白算完 10 万条）
```

> 🛠️ 社区实践：流水线、`mpsc` + 线程是「少量固定 stage」的好选择；上百个并发 IO 阶段用 async（`tokio` + `Stream`）；CPU 并行的数据流用 `rayon` 或 `crossbeam` 的 channel + scope。

### 旗舰：手写线程池 `p02_worker_pool`

> `cargo run -p lab --bin p02_worker_pool`（只用标准库，约 300 行，建议整个读一遍）

它把本章几乎所有零件拼成一个「能干活」的东西：

```text
                     ┌────────── Arc<Mutex<Receiver<Job>>> ──────────┐
  主线程 ── Job ──►  │ worker-0   worker-1   worker-2   worker-3     │ ──► 结果通道 ──► 主线程汇总
  (Sender<Job>)      └───────────────────────────────────────────────┘
                        ▲ 共享统计：Arc<Mutex<..>> + AtomicUsize
```

| 用到的零件 | 在哪里 | 本章小节 |
|---|---|---|
| `mpsc::channel` | 任务队列（多生产者、单消费者） | 16.2 |
| `Arc<Mutex<Receiver<_>>>` | 让单消费者的 `Receiver` 被多个 worker 轮流抢 | 16.2 多消费者 |
| `Box<dyn FnOnce() + Send + 'static>` | 把任意闭包装成统一的任务类型 `Job` | 16.2 / 16.4 |
| `Arc<Mutex<..>>` / `AtomicUsize` | 共享统计（成功数、panic 数、每个 worker 处理数） | 16.3 |
| `catch_unwind` | 一个任务 panic 不会带走整个 worker 线程 | 16.1 panic |
| `Drop` | 丢掉线程池 = 关闭通道 → worker 取完剩余任务后自然退出 → `join` 全部 | 16.3 停止标志 |
| `thread::Builder` | 给 worker 起名字（`worker-0` …），调试时一目了然 | 16.1 Builder |
| `submit` 返回 `Receiver<T>` | 最简陋的 `JoinHandle` / `Future`：稍后 `recv()` 取结果 | 16.2 回信地址 |

核心骨架（可运行的精简版，完整版在 `p02_worker_pool.rs`）：

```rust
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

type Job = Box<dyn FnOnce() + Send + 'static>;

struct ThreadPool {
    workers: Vec<Option<JoinHandle<()>>>,
    /// `Option` 是为了在 Drop 里能 `take()` 出来并真正 drop 掉发送端
    sender: Option<Sender<Job>>,
}

impl ThreadPool {
    fn new(size: usize) -> ThreadPool {
        assert!(size > 0);
        let (sender, receiver) = mpsc::channel::<Job>();
        // Receiver 不能 Clone：Arc 共享所有权 + Mutex 保证同一时刻只有一个工人在 recv
        let receiver = Arc::new(Mutex::new(receiver));
        let workers = (0..size)
            .map(|id| {
                let receiver = Arc::clone(&receiver);
                Some(
                    thread::Builder::new()
                        .name(format!("worker-{id}"))
                        .spawn(move || loop {
                            // 锁只在 recv() 期间持有：临时的 MutexGuard 在分号处就被丢掉了，
                            // 所以别的工人可以在我执行任务时去抢下一个任务。
                            let message = receiver.lock().unwrap().recv();
                            match message {
                                Ok(job) => job(),
                                Err(_) => break, // 所有 Sender 都 drop 且队列已空 → 收工
                            }
                        })
                        .unwrap(),
                )
            })
            .collect();
        ThreadPool { workers, sender: Some(sender) }
    }

    fn execute<F: FnOnce() + Send + 'static>(&self, job: F) {
        self.sender.as_ref().unwrap().send(Box::new(job)).unwrap();
    }
}

impl Drop for ThreadPool {
    /// 优雅关闭：先关通道，再等工人
    fn drop(&mut self) {
        drop(self.sender.take()); // 已在队列里的任务仍会被取完，之后 recv() 返回 Err
        for w in &mut self.workers {
            if let Some(h) = w.take() {
                h.join().unwrap();
            }
        }
    }
}

fn main() {
    let done = Arc::new(Mutex::new(Vec::new()));
    {
        let pool = ThreadPool::new(3);
        for i in 0..8 {
            let done = Arc::clone(&done);
            pool.execute(move || done.lock().unwrap().push(i * i));
        }
    } // ← pool 在这里 drop：等所有已排队任务做完
    let mut v = done.lock().unwrap().clone();
    v.sort();
    println!("{v:?}");
    assert_eq!(v, [0, 1, 4, 9, 16, 25, 36, 49]);
}
```

```text
[0, 1, 4, 9, 16, 25, 36, 49]
```

`p02_worker_pool` 的真实输出（节选；耗时和各 worker 处理数每次不同）：

```text
=== [2] 并行数质数：把 0..400_000 切成 20 块，结果经通道汇总 ===
  块  0: 2262 个质数
  块  1: 1941 个质数
  块  2: 1854 个质数
  ...（共 20 块）
  并行汇总：400000 以内质数共 33860 个
  单线程结果：33860 个
  ✔ 两种算法结果一致
  耗时（每次运行会略有不同）：单线程 61.614458ms，线程池 35.13175ms

=== [3] submit：提交任务并拿回"取货凭证" ===
  1! = 1  2! = 2  3! = 6  4! = 24  5! = 120

=== [4] 任务 panic：线程池不受影响 ===
    [panic hook] 某个工人线程 panic 了：这个任务故意失败
  panic 之后线程池依然能干活

=== [5] 优雅关闭：先塞 8 个慢任务，再立刻 drop(pool) ===
  调用 drop(pool)，它会等所有已排队任务做完……
    [shutdown] worker-0 已退出
    [shutdown] worker-1 已退出
    [shutdown] worker-2 已退出
    [shutdown] worker-3 已退出
  drop 返回后，慢任务完成数 = 8（应为 8：关闭不丢任务）

=== [6] 统计 ===
  成功 34，panic 1，各工人处理总数 35
```

**三个最容易写错的地方**（都在文件的「试着改改」里）：

1. **忘了关通道**：把 `Drop` 里的 `drop(self.sender.take())` 注释掉，程序**永远卡住**：worker 在 `recv()` 上等新任务，而发送端还活着。
2. **持锁处理任务**：`while let Ok(job) = receiver.lock().unwrap().recv() { job() }`，临时守卫活到循环体结束，所有任务**串行**执行。
3. **`Job` 忘了 `+ Send`**：E0277（`dyn FnOnce() cannot be sent between threads safely`）。需要借用局部变量的任务不能放进池里（`'static` 约束）——要借用请用 `thread::scope`。

> 🧠 对比：官方书第 21 章（`ch21-web-server.md`）会用同样的结构做 web 服务器。GCD 的 `DispatchQueue.global()` 是系统提供的全局线程池，Java 的 `ExecutorService`（`Executors.newFixedThreadPool(n)`）与这里的 `ThreadPool` 几乎一一对应。Rust 标准库没有线程池，因为不同场景的需求差异大（要不要窃取、要不要优先级、阻塞还是异步）。

> 🛠️ 社区实践：生产里别手写线程池，用：**CPU 并行 → `rayon`**（全局线程池，工作窃取）；**异步任务 → `tokio`**；**需要「有界队列 + 超时 + 取消 + 指标」→ `threadpool` / 自己基于 `crossbeam-channel` 包一层**。

### 数据并行：rayon（`e16_rayon`，lab-ext）

> `cargo run -p lab-ext --bin e16_rayon`

[`rayon`](https://docs.rs/rayon) 是 Rust 社区做「数据并行」的事实标准：你写的还是迭代器链，它负责把数据切块、分给线程池里的工人、再把结果合并（**工作窃取** work stealing：忙的线程队列里的任务会被闲的线程「偷」走，自动负载均衡）。因为 `Send` / `Sync` 在编译期就卡住了数据竞争，所以 **`iter()` → `par_iter()` 要么编译不过，要么就是安全的**。

```rust,ignore
// 需要 rayon（lab-ext 里已有）。Cargo.toml: rayon = "1"
use rayon::prelude::*;

let data: Vec<u64> = (1..=2_000_000).collect();
let serial: u64 = data.iter().map(|x| x * x % 7).sum();          // 串行
let parallel: u64 = data.par_iter().map(|x| x * x % 7).sum();    // 只改了 iter → par_iter
```

`e16_rayon` 的真实输出：

```text
=== [1] 三种求和：串行 / thread::scope / rayon ===
  串行            : 4000001
  thread::scope   : 4000001
  rayon par_iter  : 4000001
  ✔ 三者结果一致

=== [2] collect 保序；for_each 的执行顺序不保证 ===
  map + collect（顺序与输入一致）: [1, 4, 9, 16, 25, 36, 49, 64]
  for_each 里用原子计数：1000
  收集到的顺序不定（长度 10），排序后 = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]

=== [3] 并行聚合：reduce / fold ===
  1..=100 求和 = 5050
  所有单词总长度 = 34
  最长单词 = elderberry

=== [4] par_sort / find_any / find_first / any / all ===
  par_sort_unstable 后有序？true
  any(>100000) = true, all(>=0) = true
  find_first(>50000) = Some(50001)（确定）
  find_any(>50000) 找到了吗？true（具体是哪个元素不确定，所以不打印）

=== [5] rayon::join：并行递归 ===
  fib(38) = 39088169（串行与并行一致）
  耗时（每次不同）：串行 1.008649541s，rayon::join 71.541125ms

=== [6] 自定义线程池 ===
  全局池线程数 = 10
  install 内部：线程数 = 2，1..=1000 求和 = 500500

=== [7] rayon::scope：可以借用局部变量的并行任务 ===
  left = [0, 1, 2, 3], right = [0, 10, 20, 30]
  两个各睡 50ms 的任务并行完成，总耗时 小于 100ms (< 100ms 说明确实并行)
```

要点：

- `par_iter().map().collect()` **保持原顺序**；`for_each` 的执行顺序不保证（所以要排序后再打印才稳定）。
- `reduce(|| 单位元, op)`：并行聚合要求操作满足**结合律**，并给出**单位元**（identity 是函数，因为每个工作块都要一份新的）。把 `0` 改成 `1`，结果会随线程数变化——因为单位元会被多次使用。
- `find_first` 保证返回最靠前的匹配；`find_any` 返回任意一个，更快但不确定。
- `rayon::join(a, b)`：并行执行两个闭包，是并行递归（并行归并/快排）的基本积木——本章 `c16_fork_join` 的 `par_sort` 就是它的手写版。**小规模时别并行**（`if n < 24 { return fib(n) }`），任务切换开销会大于计算。
- 在 `par_iter().for_each(|x| vec.push(x))` 里往普通 `Vec` 里 `push` 是 E0596（闭包是 `Fn`，不能可变借用）；改成 `Mutex<Vec<_>>` 能编译，但等于把并行变成了排队，不如 `map().collect()`。
- 元素是 `Rc<u64>` 时 `par_iter()` 不可用：元素必须 `Sync`。

> 🧠 对比：Swift 的 `DispatchQueue.concurrentPerform(iterations:)`（并行 for 循环）、Java 的 `parallelStream()` / `ForkJoinPool`、C++17 的 `std::execution::par`、OpenMP 的 `#pragma omp parallel for`、Go 里没有内置（自己 `WaitGroup` + 切块）。

> 🔍 想不起名字时：「`par_iter`」= rayon；「并行 for」= `par_iter().for_each`；「工作窃取」= work stealing / `rayon` / `ForkJoinPool`；「并行排序」= `par_sort` / `par_sort_unstable`。

---

## 选型指南：我到底该用哪个

按「想做什么」从上往下找，**第一个适用的就是首选**：

| 场景 | 首选 | 备选 / 注意 |
|---|---|---|
| 后台算一个结果，之后拿回来 | `thread::spawn` + `join()` 返回值 | 要借用局部数据 → `thread::scope` |
| 并行处理一个切片 / 数组 | `thread::scope` + `chunks` | 复杂迭代器链 → `rayon::par_iter` |
| 线程间传数据 / 任务分发 | `mpsc::channel`（无界）/ `sync_channel`（有界，**默认选这个**） | 多消费者 → `crossbeam-channel` / `flume` |
| 一个资源必须被单线程独占 | **Actor**：线程独占状态 + 命令通道 | 状态很小很简单 → `Mutex` |
| 多线程读写同一个值（小） | `Arc<Mutex<T>>` | 读多写少 → `RwLock` / `arc-swap` |
| 只是计数器 / 标志 / id | `Atomic*`（`Relaxed`） | 要和其他数据一起同步 → `Release`/`Acquire` 或 `Mutex` |
| 等某个条件成立 | 通道（最简单）；`Condvar`（要在多个状态上等待） | 别 `sleep` 轮询 |
| 多线程分阶段同步 | `Barrier` | rayon 里每个 `par_iter` 结束就是隐式屏障 |
| 全局只初始化一次 | `LazyLock`（固定初始化）/ `OnceLock`（依赖运行时输入） | 不要再用 `lazy_static` / `once_cell` |
| 每线程一份 | `thread_local!` | async 里用 `task_local!` |
| 停止后台线程 | 停止标志（`Arc<AtomicBool>`）/ 通道断开 / `Drop` 守卫 | 没有强杀线程的办法 |
| 大量 IO 并发（成千上万连接） | **async + tokio**（第 17 章） | 线程池 + 阻塞 IO 也能撑到几百~几千并发 |
| CPU 密集的数据并行 | **rayon** | 手写线程池（`p02_worker_pool`）仅用于学习 |
| 需要隔离 / 不可信代码 | 子进程 `std::process::Command` | 线程崩溃（abort）会带走整个进程 |

**线程 vs 线程池 vs thread-per-core vs async**（概念对比）：

| 模型 | 做法 | 优点 | 缺点 | 适合 |
|---|---|---|---|---|
| thread-per-task | 每个任务 `spawn` 一个线程 | 最简单 | 创建开销大；任务数多时爆线程数/内存 | 少量长寿命后台线程 |
| **线程池** | 固定 N 个 worker，任务入队分发（`p02_worker_pool`、`rayon`） | 线程复用、数量受控 | 要自己处理关闭、panic、背压 | CPU 密集、中等数量任务 |
| thread-per-core | 每核一个线程，每个线程独占一份数据，**不共享**，靠消息通信（`glommio`、`monoio`、Seastar 风格） | 无锁、缓存友好 | 架构要整体围绕它设计 | 极致性能的网络服务 |
| async 运行时 | 少量线程跑大量轻量任务，遇到 IO 让出（`tokio`） | 单机可撑几十万连接 | 学习曲线、「函数染色」、阻塞调用会卡住运行时 | IO 密集的服务 |

> 🧠 对比：**Swift / ObjC / GCD / Java / Go 并发工具对照**

| Rust | Swift / ObjC | Java | Go |
|---|---|---|---|
| `thread::spawn` | `Thread.detachNewThread` / `DispatchQueue.global().async` | `new Thread(..).start()` | `go func(){}()`（goroutine 更轻量，M:N） |
| `JoinHandle::join` | `DispatchGroup.wait()` / `Task.value` | `Thread.join()` / `Future.get()` | `sync.WaitGroup.Wait()` |
| `thread::scope` | `withTaskGroup`（结构化并发） | `StructuredTaskScope`（Java 21+ 预览） | `errgroup.Group` |
| `mpsc::channel` | `AsyncStream` / 自己用串行队列 | `BlockingQueue` | `chan T` |
| `Mutex<T>` | `NSLock` / `os_unfair_lock` / `@synchronized` / 串行 `DispatchQueue` | `synchronized` / `ReentrantLock` | `sync.Mutex` |
| `RwLock<T>` | 并发队列 + `.barrier` 写 / `pthread_rwlock_t` | `ReentrantReadWriteLock` | `sync.RWMutex` |
| `Condvar` | `NSCondition` / `DispatchSemaphore` | `Condition` / `wait/notify` | `sync.Cond` |
| `Barrier` | `dispatch_barrier_async`（语义不同） | `CyclicBarrier` | （无，用 `WaitGroup`） |
| `Atomic*` | `Synchronization.Atomic`（Swift 6）/ C `stdatomic.h` | `AtomicInteger` 等 | `sync/atomic` |
| `LazyLock` / `OnceLock` | `static let`（天然线程安全惰性）/ `dispatch_once` | 静态初始化器、holder idiom | `sync.Once` / `sync.OnceValue` |
| `thread_local!` | `Thread.current.threadDictionary` | `ThreadLocal<T>` | （无，刻意没有） |
| `Send` / `Sync` | `Sendable` / `@Sendable` / `@MainActor` | （无，靠约定） | （无，靠 `-race` 运行时检测） |
| Actor（线程 + 命令通道） | `actor` 关键字 | Akka 等库 | confinement + channel |
| `Arc<T>` | 类引用（ARC 本身就是原子的） | 对象引用（GC） | 指针（GC） |
| 线程池 | GCD 全局队列（系统提供） | `ExecutorService` | 运行时调度器（内置） |
| 协作式取消 | `Task.isCancelled` | `Thread.interrupt()` | `context.Context` |

核心差别一句话：**Swift/Java/Go 靠约定、运行时检测或（Swift 6）逐步增强的编译器检查来保证线程安全；Rust 从第一天起就在编译期用所有权 + `Send`/`Sync` 强制保证「没有数据竞争」，代价是你必须明确表达谁拥有、谁共享。**

> 🛠️ 社区实践：在 Rust 项目里，同步线程并发的**常见组合**：`rayon`（数据并行）+ `crossbeam-channel`（需要 select / 多消费者时）+ `parking_lot`（更快的锁）+ `dashmap`（并发 HashMap）+ `arc-swap`（热更新配置）+ `std::thread::scope`（局部并行）。IO 密集服务则是 `tokio` + `tokio::sync::{mpsc, oneshot, Mutex, RwLock, Semaphore, watch, broadcast}`。

---

## 速查表

| 想做什么 | 写法 / 关键字 | 见哪一节 |
|---|---|---|
| 开线程 | `thread::spawn(move \|\| ..)` | 16.1 创建线程 |
| 等线程结束并取返回值 | `handle.join().unwrap()` | 16.1 join |
| 批量开线程再统一等 | `Vec<JoinHandle<T>>` + `into_iter().map(\|h\| h.join())` | 16.1 join 位置 |
| 线程里用主线程的变量 | `move` 闭包；或 `thread::scope` | 16.1 move / scope |
| 线程里借用局部变量 | `thread::scope(\|s\| { s.spawn(\|\| ..); })` | 16.1 scope |
| 给线程起名 / 调栈大小 | `thread::Builder::new().name(..).stack_size(..).spawn(..)` | 16.1 Builder |
| 读线程 panic 消息 | `join()` → `Err(e)` → `e.downcast_ref::<&str>()` / `<String>` | 16.1 panic |
| 当前线程 / id | `thread::current().name()` / `.id()` | 16.1 Builder |
| 建议并行度 | `thread::available_parallelism()` | 16.1 park |
| 挂起 / 唤醒线程 | `thread::park()` / `thread.unpark()` | 16.1 park |
| 线程间发消息 | `let (tx, rx) = mpsc::channel();` | 16.2 通道 |
| 多个生产者 | `tx.clone()`，**别忘了 drop 原始 tx** | 16.2 多生产者 |
| 接收所有消息 | `for x in rx` / `rx.iter()` | 16.2 多个值 |
| 不阻塞 / 带超时接收 | `try_recv` / `recv_timeout` / `try_iter` | 16.2 通道断开 |
| 有界通道 / 背压 | `mpsc::sync_channel(n)`（`n = 0` 是 rendezvous） | 16.2 sync_channel |
| 通道断开怎么判断 | `recv()` 返回 `Err(RecvError)`；`send` 返回 `Err(SendError(v))` | 16.2 断开 |
| 发闭包当任务 | `Box<dyn FnOnce() + Send>` | 16.2 通道里放什么 |
| 请求/响应 | 消息里带 `Sender` 当回信地址 | 16.2 回信地址 |
| 线程独占状态 | Actor：`enum Cmd` + 线程循环 `for cmd in rx` | 16.2 Actor |
| 多个消费者 | `Arc<Mutex<Receiver<T>>>`；或 `crossbeam-channel` | 16.2 多消费者 |
| 互斥锁 | `let g = m.lock().unwrap();` | 16.3 Mutex |
| 不阻塞地尝试加锁 | `m.try_lock()` → `Err(TryLockError::WouldBlock)` | 16.3 try_lock |
| 多线程共享可变值 | `Arc<Mutex<T>>`（`Arc::clone(&a)`） | 16.3 Arc |
| 共享只读数据 | `Arc<T>`（不需要锁） | 16.3 Arc |
| 写时复制 / 拿回所有权 | `Arc::make_mut` / `Arc::try_unwrap` / `Arc::into_inner` | 16.3 Arc |
| 锁中毒怎么处理 | `.lock().unwrap_or_else(PoisonError::into_inner)` / `clear_poison()` | 16.3 中毒 |
| 读多写少 | `RwLock`：`read()` / `write()` | 16.3 RwLock |
| 等条件 | `Condvar`：`wait_while(guard, \|s\| 条件)` + `notify_one/all` | 16.3 Condvar |
| 大家到齐再继续 | `Barrier::new(n)` + `wait()` | 16.3 Barrier |
| 只初始化一次 | `LazyLock`（static 惰性）/ `OnceLock`（`set` / `get_or_init`）/ `Once::call_once` | 16.3 Once |
| 原子计数器 | `AtomicUsize::fetch_add(1, Ordering::Relaxed)` | 16.3 原子 |
| 抢占 / CAS | `compare_exchange(cur, new, ok_ord, fail_ord)` | 16.3 原子 |
| 发布数据给别的线程 | 写标志 `Release`，读标志 `Acquire` | 16.3 Ordering |
| 拿不准内存序 | `Ordering::SeqCst` | 16.3 Ordering |
| 停止后台线程 | `Arc<AtomicBool>` / 通道断开 / `Drop` 里 `join` | 16.3 停止标志 |
| 避免检查-行动竞态 | 检查与行动在**同一个守卫**里；`entry` API | 16.3 竞态条件 |
| 避免死锁 | 全局统一加锁顺序；`try_lock` + 退让；合并锁 | 16.3 死锁 |
| 缩短持锁时间 | 取出数据再干活：`clone` / `mem::take` | 16.3 粒度 |
| 每线程一份变量 | `thread_local! { static X: Cell<u32> = const { Cell::new(0) }; }` | 16.3 thread_local |
| 类型能不能跨线程 | `Send`（搬走）/ `Sync`（共享引用） | 16.4 |
| 断言类型是 Send | `fn assert_send<T: Send>() {}` | 16.4 查询 |
| 让类型 !Send | 加字段 `PhantomData<*const ()>` | 16.4 自定义类型 |
| 手动声明 Send/Sync | `unsafe impl Send for T {}` + `// SAFETY:` | 16.4 unsafe |
| 数据并行 | `rayon::par_iter()` | 16.5 rayon |
| 并行切块 | `thread::scope` + `chunks` / `chunks_mut` | 16.5 fork-join |
| 流水线 | 级间 `sync_channel` + 线程；drop 发送端级联关闭 | 16.5 流水线 |
| 线程池 | `Arc<Mutex<Receiver<Job>>>` + `Drop` 里 join | 16.5 线程池 |

---

## 常见编译错误

本章每个错误都是**真的编译出来**的（Rust 1.97.1，edition 2024）。先看总表，再看最常见的三个。

| 错误码 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| **E0373** | 闭包可能比当前函数活得久，却借用了局部变量 | `thread::spawn(\|\| println!("{v:?}"))` | 加 `move`；或改用 `thread::scope`；共享用 `Arc` |
| **E0382** `use of moved value` | 值已被 `move` 进闭包 / 已被 `send` / 已被 `join` | `move` 之后再用；`tx.send(val)` 之后再用 `val`；在循环里 move 同一个 `Mutex`；`handle.join()` 两次 | `clone()` 一份再 move；循环里 `Arc::clone`；发送前先拷贝需要的数据 |
| **E0277** `cannot be sent between threads safely` | 闭包里捕获了非 `Send` 的值 | `Rc`、裸指针、`MutexGuard`、`Box<dyn Fn()>`（缺 `+ Send`） | `Rc→Arc`；包一层 `unsafe impl Send`（谨慎）；`dyn Fn() + Send`；别把守卫送走 |
| **E0277** `cannot be shared between threads safely` | 非 `Sync` 的类型被多线程共享引用 | `Arc<Cell<i32>>`、`Arc<RefCell<_>>`、`static X: Cell<_>`、scope 里借 `Rc` | `Cell→Atomic*`；`RefCell→Mutex`/`RwLock`；`static` 里用 `thread_local!` |
| **E0499** | 同时有两个可变借用 | scope 里两个线程都 `data.push(..)` | `chunks_mut` / `split_at_mut` 拆开；或用 `Mutex` |
| **E0596** | 通过 `Arc` 拿到的是只读 `&T` | `Arc<Vec<_>>.push(..)` | `Arc<Mutex<Vec<_>>>`；或 `Arc::make_mut` |
| **E0599** | 没有这个方法 | `rx.clone()`、`guard.unlock()` | `Receiver` 不可 `Clone`（改 `Arc<Mutex<Receiver>>` 或 `crossbeam`）；锁用 `drop(guard)` 解 |
| **E0282** | 推断不出类型 | `let (tx, rx) = mpsc::channel();` 且没有 `send` | `mpsc::channel::<T>()` |
| **E0308** | 类型不匹配 | `let n: i32 = mutex;` | 先 `lock().unwrap()` 再解引用 |
| **E0004** | `match` 没覆盖所有变体 | 给命令枚举新增变体，却没改 `match` | 补上分支（这正是用枚举做消息协议的好处） |
| **E0597** | 借用的值活得不够久 | 在 `spawn` 里借用持有守卫的 `data` | 同 E0373 |

**1. E0373**（最常见，闭包借用了局部变量）：

```rust,compile_fail,E0373
use std::sync::Mutex;
use std::thread;

fn main() {
    let m = Mutex::new(0);
    thread::spawn(|| {
        *m.lock().unwrap() += 1;
    });
}
```

```text
error[E0373]: closure may outlive the current function, but it borrows `m`, which is owned by the current function
 --> src/main.rs:6:19
  |
6 |     thread::spawn(|| {
  |                   ^^ may outlive borrowed value `m`
7 |         *m.lock().unwrap() += 1;
  |          - `m` is borrowed here
  |
note: function requires argument type to outlive `'static`
help: to force the closure to take ownership of `m` (and any other referenced variables), use the `move` keyword
  |
6 |     thread::spawn(move || {
  |                   ++++
```

注意：这个例子里加 `move` 也只能让**一个**线程拥有这把锁；要多个线程共享，应该 `Arc<Mutex<_>>`。

**2. E0277：`dyn Fn()` 不是 `Send`**（线程池里最常见）：

```rust,compile_fail,E0277
use std::thread;

fn main() {
    let f: Box<dyn Fn()> = Box::new(|| println!("hi"));
    thread::spawn(move || f()).join().unwrap();
}
```

```text
error[E0277]: `dyn Fn()` cannot be sent between threads safely
   --> src/main.rs:5:19
    |
  5 |     thread::spawn(move || f()).join().unwrap();
    |     ------------- ^^^^^^^^^^^ `dyn Fn()` cannot be sent between threads safely
    |     |
    |     required by a bound introduced by this call
    |
    = help: the trait `Send` is not implemented for `dyn Fn()`
    = note: required for `std::ptr::Unique<dyn Fn()>` to implement `Send`
```

修复：`Box<dyn Fn() + Send>`。

**3. E0004：给消息枚举加了变体，忘了处理**（`c16_actor` 的好处）：

```rust,compile_fail,E0004
enum Cmd {
    Deposit(i64),
    Balance,
    Shutdown,
}

fn handle(cmd: Cmd) {
    match cmd {
        Cmd::Deposit(n) => println!("{n}"),
        Cmd::Balance => println!("balance"),
    }
}

fn main() {
    handle(Cmd::Shutdown);
}
```

```text
error[E0004]: non-exhaustive patterns: `Cmd::Shutdown` not covered
 --> src/main.rs:8:11
  |
8 |     match cmd {
  |           ^^^ pattern `Cmd::Shutdown` not covered
  |
note: `Cmd` defined here
 --> src/main.rs:1:6
  |
1 | enum Cmd {
  |      ^^^
...
4 |     Shutdown,
  |     -------- not covered
  = note: the matched value is of type `Cmd`
```

**4. E0597 + E0373 同时出现**：持有 `MutexGuard` 的变量被借进 `spawn` 的闭包（既是借用，又想跨线程）：

```text
error[E0597]: `data` does not live long enough
   --> src/main.rs:6:17
    |
  5 |       let data = Arc::new(Mutex::new(vec![1, 2, 3]));
    |           ---- binding `data` declared here
  6 |       let guard = data.lock().unwrap();
    |                   ^^^^ borrowed value does not live long enough
  7 |       let h = thread::spawn(|| {
    |  _____________-
  8 | |         println!("{:?}", guard);
  9 | |     });
    | |______- argument requires that `data` is borrowed for `'static`
```

要点：编译器顺着引用链告诉你「`guard` 借用了 `data`，`data` 又要活到 `'static`」。真实代码里应该把需要的数据**clone 出来**（`let snapshot = data.lock().unwrap().clone();`）再 move 进线程，不要把守卫带进线程。

**运行时的「错误」**（不是编译错误，但同样常见）：

| 现象 | 原因 | 对策 |
|---|---|---|
| 程序卡住不动 | 死锁 / 忘了 drop 原始 `tx` / 同一线程两次 `lock()` / `Barrier` 人数不对 / `Condvar` 先 notify 后 wait | 用调试器看每个线程的栈（`thread backtrace all`）；本章对应各节 |
| `called Result::unwrap() on an Err value: PoisonError { .. }` | 别的线程持锁时 panic，锁中毒 | 修复根因；或 `unwrap_or_else(PoisonError::into_inner)` |
| `called Result::unwrap() on an Err value: RecvError` | 所有发送端都 drop 了，你还在 `recv().unwrap()` | `match` / `for x in rx` 优雅处理 |
| `called Result::unwrap() on an Err value: SendError { .. }` | 接收端已 drop 还在 `send().unwrap()` | `if tx.send(..).is_err() { break }` |
| `a scoped thread panicked` | scope 里没 `join` 的线程 panic 了 | 自己 `join` 并处理 `Err`，或修复 panic |
| `already borrowed: BorrowMutError` | 在 `thread_local!` 的 `RefCell` 里嵌套 `with_borrow_mut` | 缩小借用范围 |
| 栈溢出（进程直接崩溃） | 子线程默认栈只有 2 MiB | `Builder::stack_size(..)`；或改迭代 |

---

## 动手实验

按顺序跑，每个都改一改，**故意让它出错**，对照本章的错误码。命令都在仓库根目录。

**线程**

1. `cargo run -p lab --bin c16_thread_spawn_join`：把 `join` 挪到 `spawn` 之前，观察串行/并行耗时判断的变化；把最后一步的 `work(5_000)` 改成 `work(10)`，体会「主线程退出时子线程能不能打印」变得不稳定。
2. `cargo run -p lab --bin c16_thread_move_closure`：删掉步骤 1 的 `move` → **E0373**；在 spawn 之后加 `println!("{v:?}")` → **E0382**。
3. `cargo run -p lab --bin c16_thread_scope`：把 `thread::scope` 换成 `thread::spawn` 并不加 `move` → **E0373**；让两个线程都 `data.push(..)` → **E0499**；在 scope 里借 `Rc` → **E0277**。
4. `cargo run -p lab --bin c16_thread_builder_panic`：把 `panic!("{}", ..)` 换成 `std::panic::panic_any(42_i32)` 看 `downcast_ref` 的变化；把栈改成 `32 * 1024`，递归 10 万层会让整个进程被中止。
5. `cargo run -p lab --bin c16_thread_park`：连续 `unpark` 三次再 `park_timeout` 两次，验证令牌不累加。

**通道**

6. `cargo run -p lab --bin c16_mpsc_basic`：在 `send(val)` 后用 `val` → **E0382**；`mpsc::channel()` 不标类型也不 send → **E0282**；`rx.clone()` → **E0599**。
7. `cargo run -p lab --bin c16_mpsc_multi_producer`：删掉 `drop(tx)`，`for` 会永远不结束（Ctrl-C 退出）；把步骤 5 的 `let msg = rx.lock().unwrap().recv();` 换成 `while let Ok(msg) = rx.lock().unwrap().recv() {` 观察并行退化成串行。
8. `cargo run -p lab --bin c16_sync_channel`：把 `CAP` 改成 1 / 5 / 100，观察积压最大值与生产者耗时。
9. `cargo run -p lab --bin c16_channel_disconnect`：逐步看每种错误类型的 Debug / Display 文本。
10. `cargo run -p lab --bin c16_actor`：给 `Cmd` 加一个变体不处理 → **E0004**。

**锁与同步原语**

11. `cargo run -p lab --bin c16_mutex_basic`：把 `drop(guard)` 删掉再在同线程 `lock()`（会死锁，Ctrl-C）。
12. `cargo run -p lab --bin c16_mutex_arc_counter`：`Arc` 换 `Rc` → **E0277**；删掉 `Arc::clone` → **E0382**；`Arc<Vec>` 直接 `push` → **E0596**。
13. `cargo run -p lab --bin c16_mutex_poison`：把 `unwrap_or_else(PoisonError::into_inner)` 换成 `.unwrap()`，看中毒「传染」。
14. `cargo run -p lab --bin c16_rwlock`：把读者数改成 8 看 Mutex/RwLock 耗时差距；持有读锁时调用 `write()`（死锁）。
15. `cargo run -p lab --bin c16_condvar`：不用循环只 `wait` 一次（理论上思考虚假唤醒）；把 `notify_one` 换成 `notify_all`。
16. `cargo run -p lab --bin c16_barrier`：`Barrier::new(4)` 只开 3 个线程（会永远卡住）。
17. `cargo run -p lab --bin c16_once_lazy`：让 `LazyLock` 的初始化闭包 panic，看第二次访问是否也 panic。

**原子与内存序**

18. `cargo run --release -p lab --bin c16_atomics_counter`：对比 Relaxed / SeqCst / Mutex 耗时；把步骤 2 的线程数/循环次数调小，丢更新变得难复现。
19. `cargo run -p lab --bin c16_atomics_ordering` 和 `cargo run -p lab --bin c16_atomics_ordering -- stress`：看 Dekker 试验在 `SeqCst` 与 `Release/Acquire` 下的差别；去掉 `unsafe impl<T: Send> Sync for SpinLock<T> {}` → **E0277**。
20. `cargo run -p lab --bin c16_stop_flag`：把停止延迟实验的 `sleep(300ms)` 改成 `1000ms`。

**陷阱**

21. `cargo run -p lab --bin c16_race_condition`：删掉 `barrier.wait()`，余额可能是 20 也可能是 -60，体会为什么竞态条件难复现。
22. `cargo run -p lab --bin c16_deadlock_trylock`：把 `try_lock` 重试改成 `lock()` 真正卡死，再用 `lldb -p <pid>` + `thread backtrace all` 看栈。
23. `cargo run -p lab --bin c16_lock_granularity`：去掉 `drop(guard)` 前的 `slow_work` 的位置对比；`if let ... else` 换成 `match` 看 else 分支里锁的状态。

**Send / Sync / thread_local**

24. `cargo run -p lab --bin c16_send_sync`：给 `Plain` 加一个 `Rc<i32>` 字段，看表格里它变成 ✗；去掉 `unsafe impl Send for SendPtr {}` → **E0277**。
25. `cargo run -p lab --bin c16_thread_local`：把 `with_borrow_mut` 嵌套调用 → 运行时 panic。

**综合**

26. `cargo run --release -p lab --bin c16_fork_join`：改 `THREADS`、`BLOCK`，看加速比和动态/静态分配的差异。
27. `cargo run -p lab --bin c16_pipeline`：`CAP` 改成 1/100；`WORKERS` 改成 1；在 worker 里 `panic!` 一次观察级联。
28. `cargo run -p lab --bin p02_worker_pool`：把 `WORKERS` 改成 1 / 8；注释掉 `Drop` 里的 `drop(self.sender.take())`，程序会卡住。
29. `cargo run -p lab-ext --bin e16_rayon`：把 reduce 的单位元 `0` 改成 `1`，结果随线程数变化。

---

## 自测题

**1.** `thread::spawn(|| println!("{v:?}"))` 为什么会报 E0373？加 `move` 之后主线程还能用 `v` 吗？

<details>
<summary>答案</summary>

`thread::spawn` 要求闭包是 `'static`（编译器无法知道子线程会活多久）；不带 `move` 的闭包借用了局部变量 `v`，借用不满足 `'static`。加 `move` 后闭包拿走 `v` 的所有权，主线程**不能再用** `v`（想用就先 `clone`）。`Copy` 类型（如 `i32`）被 move 时是拷贝，主线程仍可用。
</details>

**2.** `thread::scope` 解决了什么问题？它为什么不要求 `'static`、不用 `move`？

<details>
<summary>答案</summary>

让子线程**直接借用**局部变量。scope 保证它里面 spawn 的所有线程在 scope 返回之前一定结束（自动 join），所以借用不会悬垂，不需要 `'static`，也不必 `move` / `Arc`。仍要求闭包是 `Send`；两个线程不能同时可变借用同一数据（E0499），要用 `chunks_mut` / `split_at_mut` 拆开。
</details>

**3.** 子线程 panic 了，主线程会怎样？怎么拿到 panic 的消息？

<details>
<summary>答案</summary>

主线程**不受影响**，继续运行（除非 `panic = "abort"`）。`handle.join()` 返回 `Err(Box<dyn Any + Send>)`，用 `downcast_ref::<&str>()`（`panic!("字面量")`）或 `downcast_ref::<String>()`（`panic!("带 {x}")`）取出消息。panic 时栈会展开，栈上的值照常 `drop`；若正持有 `MutexGuard`，那把锁会中毒。
</details>

**4.** `for x in rx` 一直不结束，最可能的原因是什么？

<details>
<summary>答案</summary>

还有 `Sender` 没被 drop：主线程里 `tx.clone()` 之后忘了 `drop(tx)` 原始发送端、某个永不退出的线程拿着 tx、或 tx 被存进了结构体。迭代只有在**所有**发送端都 drop 后才结束。用 `recv_timeout` 区分：`Timeout`（还有发送端）与 `Disconnected`（全 drop 了）。
</details>

**5.** `mpsc::channel` 与 `mpsc::sync_channel(n)` 的区别？`sync_channel(0)` 是什么？什么时候该用有界通道？

<details>
<summary>答案</summary>

`channel` 无界：`send` 永不阻塞，队列可无限增长。`sync_channel(n)` 有界：队列满时 `send` 阻塞（背压），`try_send` 返回 `Full(值)`。`sync_channel(0)` 是 rendezvous 通道：没有缓冲，`send` 要等到对方 `recv` 才返回。生产者可能比消费者快的流水线/任务队列都应该用有界通道，防止内存无限增长。注意有界通道的环形依赖会死锁。
</details>

**6.** 为什么 `Arc<Mutex<i32>>` 能跨线程，`Rc<Mutex<i32>>` 不行？`Arc<Cell<i32>>` 又为什么不行？

<details>
<summary>答案</summary>

`Rc` 的引用计数是普通整数加减，多线程同时 clone/drop 会错乱，所以 `Rc` 既不是 `Send` 也不是 `Sync`；`Arc` 用原子操作维护计数，当 `T: Send + Sync` 时 `Arc<T>` 是 `Send + Sync`。`Cell<i32>` 有内部可变性却没有同步，不是 `Sync`，所以 `Arc<Cell<i32>>` 不是 `Send`（E0277）。`Mutex<T>` 只要 `T: Send` 就是 `Sync`，所以 `Arc<Mutex<Cell<i32>>>` 合法。
</details>

**7.** 数据竞争和竞态条件有什么区别？Rust 保证哪一个？举一个「每次加锁都正确，结果却错」的例子。

<details>
<summary>答案</summary>

数据竞争：无同步地并发访问同一内存且至少一个写，是未定义行为，**安全 Rust 里不可能出现**。竞态条件：结果取决于线程执行顺序的逻辑错误，Rust 管不了。例子：`let enough = *balance.lock().unwrap() >= 80; ... *balance.lock().unwrap() -= 80;`（检查与扣款分两次加锁，两个线程都通过检查，余额变负）；修复：整个「检查 + 行动」在同一个守卫下完成。
</details>

**8.** 什么是 Mutex 中毒？`PoisonError::into_inner` 能做什么？什么时候不该直接忽略中毒？

<details>
<summary>答案</summary>

线程持锁时 panic，这把 `Mutex` 被标记为中毒，之后 `lock()` 返回 `Err(PoisonError)`。`into_inner()` 取出里面的守卫，数据仍可读写（`clear_poison()` 可清除标志）。如果被保护的数据有多个字段需要保持不变量（如 `a + b == 100`），panic 可能让它处于不一致状态，此时不该无脑忽略，至少要检查/修复。`parking_lot::Mutex` 没有中毒机制。
</details>

**9.** `Condvar` 为什么必须在循环里 wait（或用 `wait_while`）？先 `notify` 后 `wait` 会怎样？

<details>
<summary>答案</summary>

因为存在**虚假唤醒**（没人 notify 也可能醒来），而且被唤醒到真正拿到锁之间条件可能又被别人改了，所以醒来后必须重新检查条件。`Condvar` 不记事：没有等待者时的 `notify` 直接丢失；因此**状态要存在配套的 `Mutex` 里**，`wait_while` 发现条件已经满足就不会睡。
</details>

**10.** `Ordering::Relaxed`、`Release/Acquire`、`SeqCst` 各适合什么场景？为什么用 Relaxed 写发布标志在 ARM 上可能出错？

<details>
<summary>答案</summary>

`Relaxed`：只要原子性（计数器、id 生成器、纯停止标志）。`Release`（写）+`Acquire`（读）：发布数据——写者在 Release 之前的所有写入，读者读到该值之后一定可见。`SeqCst`：再加全局统一顺序，拿不准时用它。用 `Relaxed` 写标志时，CPU 可以把「写标志」重排到「写数据」之前；x86 内存模型强，通常看不出来，ARM（含 Apple Silicon）更弱，读者可能看到标志为 true 却读到旧数据。
</details>

**11.** `Send` 和 `Sync` 的定义是什么？`T: Sync` 与 `&T: Send` 什么关系？举出「`Send` 但不是 `Sync`」和「`Sync` 但不是 `Send`」的类型各一个。

<details>
<summary>答案</summary>

`Send`：值可以被移动到另一个线程；`Sync`：`&T` 可以被共享给另一个线程，`T: Sync ⇔ &T: Send`。`Cell<T>` / `RefCell<T>` / `Receiver<T>` 是 `Send` 不是 `Sync`；`MutexGuard<T>`（`T: Sync`）是 `Sync` 不是 `Send`。两者都是自动 trait，由字段推导；手动实现需要 `unsafe impl`。
</details>

**12.** 给包装了 `*mut u32` 的结构体 `SendPtr` 写了 `unsafe impl Send`，闭包里写 `*p.0 = 5` 仍然报 E0277，为什么？怎么办？

<details>
<summary>答案</summary>

Rust 2021+ 的闭包「不相交字段捕获」：闭包里只用了 `p.0`，所以只捕获 `p.0`（裸指针，非 `Send`），而不是整个 `p`。修复：通过方法访问（`p.write_at(..)` 会捕获整个 `p`），或在闭包里先 `let p = p;` 强制整体捕获。
</details>

---

## 关键词索引

（按字母顺序；括号里是所在小节）

- `Acquire` / `AcqRel` / `Release` / `Relaxed` / `SeqCst`：内存序（16.3 Ordering）
- actor：线程独占状态 + 命令通道（16.2 Actor；`c16_actor`）
- `Arc` / `Arc::clone` / `Arc::make_mut` / `Arc::try_unwrap` / `Arc::into_inner` / `Arc::strong_count` / `Arc::ptr_eq` / `Arc::get_mut`：原子引用计数（16.3 Arc）
- `Atomic*`（`AtomicBool`、`AtomicUsize`、`AtomicI64`、`AtomicU64`、`AtomicPtr`）：原子类型（16.3 原子类型）
- `available_parallelism`：建议并行度（16.1 park）
- backpressure / 背压：有界通道（16.2 sync_channel）
- `Barrier` / `BarrierWaitResult::is_leader`：屏障（16.3 Barrier）
- `catch_unwind` / `resume_unwind` / `panic_any`：捕获/重抛 panic（16.1 panic）
- `compare_exchange` / `compare_exchange_weak`：CAS（16.3 原子类型）
- `Condvar` / `wait` / `wait_while` / `wait_timeout` / `wait_timeout_while` / `notify_one` / `notify_all`：条件变量（16.3 Condvar）
- `crossbeam-channel`：多消费者通道（16.2 🛠️）
- data race / 数据竞争：（16.0；16.3 数据竞争 vs 竞态条件）
- deadlock / 死锁：（16.3 死锁）
- `Drop`（停止并 join）：（16.3 停止标志；16.5 线程池）
- `fence`：内存栅栏（16.3 Ordering 注）
- `fetch_add` / `fetch_sub` / `fetch_max` / `fetch_min` / `fetch_and` / `fetch_or` / `fetch_xor` / `fetch_update` / `swap`：原子读改写（16.3 原子类型）
- fork-join：分叉汇合（16.5）
- `is_finished`：（16.1 join）
- `join` / `JoinHandle`：（16.1 join）
- `LazyLock` / `LazyCell`：惰性初始化（16.3 Once）
- livelock / 活锁：（16.3 死锁）
- lock granularity / 锁粒度：（16.3 锁的粒度）
- `loom` / `miri`：并发测试/检测工具（16.3 原子 🛠️）
- `Mutex` / `MutexGuard` / `lock` / `try_lock` / `TryLockError` / `get_mut` / `into_inner`：互斥锁（16.3 Mutex）
- `move` 闭包：（16.1 move）
- `mpsc` / `channel` / `Sender` / `Receiver` / `send` / `recv` / `try_recv` / `recv_timeout` / `try_iter` / `iter`：通道（16.2）
- `Once` / `OnceLock` / `OnceCell` / `call_once` / `call_once_force` / `get_or_init`：只初始化一次（16.3 Once）
- `parking_lot`：更快的锁、无中毒（16.3 中毒 🛠️）
- `park` / `unpark` / `park_timeout`：线程挂起/唤醒（16.1 park）
- `PhantomData<*const ()>`：让类型 `!Send`（16.4 自定义类型）
- pipeline / 流水线：（16.5）
- `PoisonError` / `is_poisoned` / `clear_poison`：中毒（16.3 中毒）
- race condition / 竞态条件：（16.3 数据竞争 vs 竞态条件）
- `rayon` / `par_iter` / `rayon::join`：数据并行（16.5）
- `RecvError` / `RecvTimeoutError` / `SendError` / `TryRecvError` / `TrySendError`：通道错误（16.2 断开）
- `Rc`（不是 `Send`）：（16.3 多所有权；16.4）
- `RwLock` / `read` / `write` / `try_read` / `try_write`：读写锁（16.3 RwLock）
- `scope` / `ScopedJoinHandle` / `spawn_scoped`：作用域线程（16.1 scope）
- `Send` / `Sync` / `unsafe impl Send`：（16.4）
- `sleep` / `yield_now`：（16.1 park）
- `spawn` / `Builder` / `name` / `stack_size`：创建线程（16.1）
- `static` + `Mutex::new`（const）：全局锁（16.3 Mutex）
- stop flag / 停止标志：（16.3 停止标志）
- `sync_channel` / `SyncSender`：有界通道（16.2 sync_channel）
- `thread::current` / `ThreadId`：（16.1 Builder）
- `thread_local!` / `LocalKey` / `with` / `with_borrow` / `with_borrow_mut`：（16.3 thread_local）
- thread pool / 线程池：（16.5；选型指南）
- TOCTOU / check-then-act：（16.3 竞态条件）
- 虚假唤醒（spurious wakeup）：（16.1 park；16.3 Condvar）

---

## 扩展阅读

**官方**

- [The Rust Book Ch16：Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html)
- [std::thread](https://doc.rust-lang.org/std/thread/)、[std::sync](https://doc.rust-lang.org/std/sync/)（模块文档里有 `Mutex` 中毒、`Condvar`、`mpsc` 的详细说明）、[std::sync::atomic](https://doc.rust-lang.org/std/sync/atomic/)（含 `Ordering` 说明）
- [Rustonomicon：Concurrency / Send and Sync / Atomics](https://doc.rust-lang.org/nomicon/concurrency.html)
- [Rust Reference：Memory model](https://doc.rust-lang.org/reference/memory-model.html)、[Behavior considered undefined（含数据竞争）](https://doc.rust-lang.org/reference/behavior-considered-undefined.html)
- [Rust by Example：Threads](https://doc.rust-lang.org/rust-by-example/std_misc/threads.html)

**书与文章**

- Mara Bos，[*Rust Atomics and Locks*](https://marabos.nl/atomics/)（免费在线；原子、内存序、自己写 `Mutex` / `Condvar` / `Arc` / channel，**最推荐**）
- Jon Gjengset，[*Rust for Rustaceans*](https://rust-for-rustaceans.com/) 并发章；YouTube 上 Jon 的 *Crust of Rust* 系列（`Send` / `Sync` / `atomics` / `channels`）
- Aaron Turon，[Fearless Concurrency with Rust](https://blog.rust-lang.org/2015/04/10/Fearless-Concurrency.html)（官方博客，这个名字的由来）
- Alice Ryhl，[Async: What is blocking?](https://ryhl.io/blog/async-what-is-blocking/)（阻塞 vs 异步，承接第 17 章）
- Herb Sutter，*The Free Lunch Is Over*（为什么要并发）；C++ 内存模型资料（`cppreference: std::memory_order`）对 Rust 的 `Ordering` 完全适用

**社区 crate（都不在本章 lab 里，仅提及）**

- [`rayon`](https://docs.rs/rayon)：数据并行（`e16_rayon` 演示）
- [`crossbeam`](https://docs.rs/crossbeam)：`crossbeam-channel`（MPMC + `select!`）、`crossbeam-epoch`（无锁内存回收）、`crossbeam-queue`、`crossbeam-utils`（`CachePadded`、`Backoff`）
- [`parking_lot`](https://docs.rs/parking_lot)：更小更快的 `Mutex` / `RwLock` / `Condvar`，无中毒，带死锁检测
- [`flume`](https://docs.rs/flume)：同步/异步通用的 MPMC 通道
- [`dashmap`](https://docs.rs/dashmap)：分片的并发 `HashMap`
- [`arc-swap`](https://docs.rs/arc-swap)：无锁热更新的 `Arc<T>`
- [`loom`](https://docs.rs/loom)：并发代码模型检查；`cargo miri`：数据竞争/未定义行为检测
- [`tokio`](https://docs.rs/tokio)：异步运行时（见 [ch17-async.md](ch17-async.md)）；[`tokio-console`](https://github.com/tokio-rs/console)
- [`threadpool`](https://docs.rs/threadpool)、[`scoped-threadpool`](https://docs.rs/scoped_threadpool)：简单线程池（生产里更常用 `rayon`）

**本仓库里的相关材料**

- 上一章 [ch15-smart-pointers.md](ch15-smart-pointers.md)（`Rc` / `RefCell` / `Drop`）；下一章 [ch17-async.md](ch17-async.md)（async、`tokio`、`Send` 在 async 中的体现、`tokio::sync` 各种通道）
- [x01-idioms-and-patterns.md](x01-idioms-and-patterns.md)（RAII 守卫、typestate 等惯用法）、[x05-debugging-and-performance.md](x05-debugging-and-performance.md)（用 lldb 查看卡住的线程、性能剖析）、[x06-error-museum.md](x06-error-museum.md)（更多编译错误）
