# 第 21 章 · 最终项目：从零写一个多线程 Web 服务器（附：官方书附录 A–G）

> 对应官方：[Final Project: Building a Multithreaded Web Server](https://doc.rust-lang.org/book/ch21-00-final-project-a-web-server.html)（[21-01 单线程服务器](https://doc.rust-lang.org/book/ch21-01-single-threaded.html)、[21-02 升级为多线程](https://doc.rust-lang.org/book/ch21-02-multithreaded.html)、[21-03 优雅关闭与清理](https://doc.rust-lang.org/book/ch21-03-graceful-shutdown-and-cleanup.html)）＋ [附录 A–G](https://doc.rust-lang.org/book/appendix-00.html)
>
> 配套演示：
> - `cargo run -p lab --bin c21_tcp_basics`（TCP 监听与读写最小闭环）
> - `cargo run -p lab --bin c21_http_parse`（HTTP 请求/响应就是文本）
> - `cargo run -p lab --bin c21_job_boxing`（`Box<dyn FnOnce + Send>` + channel + `Arc<Mutex<Receiver>>`）
> - `cargo run -p lab --bin p05_web_server`（旗舰：单线程 → 线程池 → 优雅关闭，自带客户端自测，自己退出）
> - `cargo run -p lab --bin p05_web_server -- serve 7878`（真服务模式，浏览器访问 `http://127.0.0.1:7878/`，Ctrl-C 结束）
>
> 难度：进阶　阅读时间：约 90 分钟（项目部分 50 分钟，附录当字典查）

这一章是官方书的"毕业设计"：不借助任何第三方 crate，只用标准库把前面学的东西串起来——**所有权、借用、`Box<dyn Trait>`、闭包、`Arc<Mutex<_>>`、channel、`Drop`**——做一个能同时处理多个请求的 HTTP 服务器。

本章分两部分：

- **第一部分**：项目（对应 21-01 / 21-02 / 21-03），重点是"怎么想"，不只是"怎么抄"。
- **第二部分**：官方书附录 A–G。关键字、运算符符号表、可派生 trait、开发工具、edition、翻译、Nightly。其中 E、G、D 的深入内容分别放在 [x07](x07-editions-and-new-features.md) 与 [x05](x05-debugging-and-performance.md)，这里给出可查阅的摘要。

> 🧠 对比：iOS 里你多半不会手写线程池，而是用 `DispatchQueue` / `OperationQueue`（GCD）。这一章等于亲手实现了一个最简版的并发队列：任务入队（`execute`），一组 worker 线程出队执行。理解了它，再看 GCD、`tokio` 的 worker 线程、`rayon` 的线程池，都是同一个模型。

## 本章你会学到

- 用 `TcpListener` / `TcpStream` 接收连接，读写字节
- HTTP/1.1 请求与响应的文本格式，以及为什么 `Content-Length` 要按字节算
- 根据请求行选择不同响应，并把重复代码重构掉
- 一个慢请求如何拖垮单线程服务器
- 线程池的设计：任务队列（channel）+ 固定数量的 worker
- "编译器驱动开发"：先写想要的调用方式，让编译器告诉你缺什么
- `Job = Box<dyn FnOnce() + Send + 'static>` 每个约束为什么需要
- `Arc<Mutex<Receiver>>`，以及 `while let` 持锁的经典坑
- 用 `Drop` 实现优雅关闭：先关通道，再 `join`
- 附录 A–G 的速查内容

---

# 第一部分：项目

## 21.1 构建单线程 Web 服务器

先把目标定小：监听本机 TCP 端口，收到浏览器请求就返回一个 HTML 页面。

HTTP 与 TCP 的关系：**TCP** 负责"可靠地传一串字节"，**HTTP** 规定这串字节里写什么。HTTP 是文本协议，浏览器和服务器之间传的就是一行一行的文字。

### 监听 TCP 连接（Listening to the TCP Connection）

```rust,no_run
use std::net::TcpListener;

fn main() {
    // 绑定地址 127.0.0.1（只有本机能连）、端口 7878。
    // 端口 7878 的由来：手机键盘上 "rust" 对应 7878。
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

    // incoming() 是一个"无限迭代器"：每个元素是一次连接尝试，类型 io::Result<TcpStream>
    for stream in listener.incoming() {
        let stream = stream.unwrap();
        println!("连接已建立：{:?}", stream.peer_addr());
    }
}
```

关键点：

- `bind` 返回 `Result`，因为可能失败：端口被占用（`AddrInUse`），或者端口号 < 1024 没有 root 权限。官方书里用 `unwrap` 简化，真实项目要处理。
- **`TcpListener::bind` 虽然叫 bind，但在别的语言里叫 `connect`/`listen`**。Rust 沿用 Unix 习惯：`bind` 后即处于监听状态。
- 连接尝试 `Result` 可能是 `Err`（比如达到操作系统打开连接数上限）。
- `stream` 离开作用域时被 `Drop`，连接就**关闭**了。浏览器看到"连接被重置"之类的提示很正常（我们还没写响应）。

> ⚠️ 坑：**绑定地址决定了谁能访问你**。`127.0.0.1` = 只有本机；`0.0.0.0` = 所有网卡，局域网/公网（取决于防火墙）都能访问。学习阶段永远绑 `127.0.0.1`。本章所有配套演示都只绑回环地址。

> 🛠️ 社区实践：端口填 `0` 让系统分配一个空闲端口，再用 `listener.local_addr()` 读回来，是写测试（和本章的自测）的标准做法，避免固定端口冲突。见 `c21_tcp_basics`。

> 🧠 对比：Swift/ObjC 里对应的是 `NWListener`（Network.framework）或古老的 `CFSocket`/`NSStream`；Python 的 `socket.bind/listen/accept`；Go 的 `net.Listen`。

### 读取请求（Reading the Request）

```rust,no_run
use std::io::{BufReader, prelude::*};
use std::net::{TcpListener, TcpStream};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    for stream in listener.incoming() {
        let stream = stream.unwrap();
        handle_connection(stream);
    }
}

fn handle_connection(stream: TcpStream) {
    // BufReader 提供缓冲和按行读取 lines()；&stream 因为 &TcpStream 也实现了 Read
    let buf_reader = BufReader::new(&stream);
    let http_request: Vec<_> = buf_reader
        .lines()
        .map(|result| result.unwrap())
        .take_while(|line| !line.is_empty()) // 空行 = 请求头结束
        .collect();

    println!("Request: {http_request:#?}");
}
```

几个细节：

- `use std::io::prelude::*` 引入 `Read`、`Write`、`BufRead` 等 trait。没有它们 `lines()`、`write_all` 之类的方法**看不见**（E0599，见本章「常见编译错误」）。
- `take_while(|line| !line.is_empty())`：HTTP 请求头以一个**空行**结束；如果不在这里停，`lines()` 会一直等浏览器继续发数据（浏览器要等响应，不会再发，于是卡住）。
- 浏览器访问 `http://127.0.0.1:7878/` 会看到终端打印请求，通常还会再来一次 `/favicon.ico`。

### 仔细看看 HTTP 请求（Looking More Closely at an HTTP Request）

一个 HTTP 请求长这样（`\r\n` 是回车换行，HTTP 规定的行结束符）：

```text
GET / HTTP/1.1\r\n
Host: 127.0.0.1:7878\r\n
User-Agent: Mozilla/5.0 ...\r\n
Accept: text/html,...\r\n
\r\n
[可选的 body]
```

- **请求行**：`方法 路径 协议版本`。`GET` = 取数据，`POST` = 提交数据……
- **请求头**：`名字: 值`，每行一个。
- **空行**：头结束。
- **body**：GET 通常没有；POST 有，长度由 `Content-Length` 头给出。

`c21_http_parse` 用 `split_once("\r\n\r\n")` 把头和 body 分开，再 `split(' ')` 拆请求行，输出结构化的 `Request`，请先运行它感受一下。

> 💡 小知识：HTTP/1.1 默认 keep-alive（长连接），一个 TCP 连接可以连续发多个请求。本章为了简单，每个响应后都关闭连接（响应里写 `Connection: close`）。

### 写响应（Writing a Response）

响应格式：

```text
HTTP/1.1 200 OK\r\n
Content-Length: 5\r\n
\r\n
hello
```

```rust,no_run
use std::io::prelude::*;
use std::net::TcpStream;

fn handle_connection(mut stream: TcpStream) {
    let response = "HTTP/1.1 200 OK\r\n\r\n";
    stream.write_all(response.as_bytes()).unwrap();
}
fn main() {
    let _ = handle_connection;
}
```

- `stream` 现在要 `mut`：写入会改变内部状态。
- `write_all` 写入**所有**字节，写不完会继续写直到完成或出错（比 `write` 更省心）。
- `as_bytes()` 把 `&str` 变成 `&[u8]`，因为 TCP 只认字节。

### 返回真正的 HTML（Returning Real HTML）

在项目根建 `hello.html`：

```text
<!DOCTYPE html>
<html lang="zh">
  <head><meta charset="utf-8"><title>你好</title></head>
  <body><h1>你好！</h1><p>这是 Rust 写的服务器。</p></body>
</html>
```

```rust,no_run
use std::{fs, io::prelude::*, net::TcpStream};

fn handle_connection(mut stream: TcpStream) {
    let status_line = "HTTP/1.1 200 OK";
    let contents = fs::read_to_string("hello.html").unwrap();
    let length = contents.len(); // len() = 字节数

    let response = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");
    stream.write_all(response.as_bytes()).unwrap();
}
fn main() {
    let _ = handle_connection;
}
```

> ⚠️ 坑：**`Content-Length` 是字节数，不是字符数**。`contents.len()` 对 `String` 返回字节数，正好；但写成 `contents.chars().count()` 就会截断中文页面。`c21_http_parse` 里 "你好" 是 2 个字符、6 字节。

> ⚠️ 坑：响应头里最好加 `Content-Type: text/html; charset=utf-8`，否则有的浏览器会按 Latin-1 解码，中文变乱码。`p05_web_server` 里就加了。

### 验证请求并选择性响应（Validating the Request and Selectively Responding）

目前不管请求什么路径都返回同一页。改成：`GET /` 返回 hello.html，其它返回 404 页：

```rust,no_run
use std::{
    fs,
    io::{BufReader, prelude::*},
    net::TcpStream,
};

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    // 只读第一行：请求行。next() -> Option<io::Result<String>>，两层 unwrap
    let request_line = buf_reader.lines().next().unwrap().unwrap();

    if request_line == "GET / HTTP/1.1" {
        let contents = fs::read_to_string("hello.html").unwrap();
        let length = contents.len();
        let response =
            format!("HTTP/1.1 200 OK\r\nContent-Length: {length}\r\n\r\n{contents}");
        stream.write_all(response.as_bytes()).unwrap();
    } else {
        let contents = fs::read_to_string("404.html").unwrap();
        let length = contents.len();
        let response =
            format!("HTTP/1.1 404 NOT FOUND\r\nContent-Length: {length}\r\n\r\n{contents}");
        stream.write_all(response.as_bytes()).unwrap();
    }
}
fn main() {
    let _ = handle_connection;
}
```

### 重构（Refactoring）

两个分支几乎一样，只有"状态行"和"文件名"不同。用 `match` + 元组解构提取：

```rust,no_run
use std::{
    fs,
    io::{BufReader, prelude::*},
    net::TcpStream,
};

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();

    let (status_line, filename) = if request_line == "GET / HTTP/1.1" {
        ("HTTP/1.1 200 OK", "hello.html")
    } else {
        ("HTTP/1.1 404 NOT FOUND", "404.html")
    };

    let contents = fs::read_to_string(filename).unwrap();
    let length = contents.len();
    let response = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");
    stream.write_all(response.as_bytes()).unwrap();
}
fn main() {
    let _ = handle_connection;
}
```

> 🛠️ 社区实践：真实项目不会手写 HTTP 解析。同步的有 `tiny_http`；异步生态里最常用的是 `axum`（建立在 `hyper` + `tokio` 之上）、`actix-web`、`warp`。手写这一遍的价值是理解它们底下在干什么。见 [x03-community-crates.md](x03-community-crates.md)。

> 🛠️ 社区实践：`p05_web_server` 里的 `handle_connection` 是**泛型** `fn handle_connection<S: Read + Write>(stream: S)`。这样测试时可以传 `std::io::Cursor` 或自制的内存缓冲，不必真开端口。接受 `impl Read + Write` 而不是具体类型，是 Rust 里让代码可测试的常用手法。

## 21.2 把单线程服务器升级为多线程

### 模拟慢请求（Simulating a Slow Request）

加一个 `/sleep` 路径，处理时睡一会儿：

```rust,no_run
use std::{
    io::{BufReader, prelude::*},
    net::TcpStream,
    thread,
    time::Duration,
};

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();

    let (status_line, body) = match &request_line[..] {
        "GET / HTTP/1.1" => ("HTTP/1.1 200 OK", "首页"),
        "GET /sleep HTTP/1.1" => {
            thread::sleep(Duration::from_secs(5));
            ("HTTP/1.1 200 OK", "睡醒了")
        }
        _ => ("HTTP/1.1 404 NOT FOUND", "404"),
    };
    let response = format!(
        "{status_line}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes()).unwrap();
}
fn main() {
    let _ = handle_connection;
}
```

`match &request_line[..]`：`match` 不会自动把 `String` 当 `&str` 比较，所以先切成整段切片 `&request_line[..]`。

在浏览器里先开 `/sleep`，马上再开 `/`：第二个页面要等 5 秒才出来——单线程一次只处理一个连接，后面的请求排队。

**亲手看**：`cargo run -p lab --bin p05_web_server` 的阶段 1 就是这个现象。本机实测（睡 200ms）：

```text
=== 阶段 1：单线程（官方 21-01）===
监听 127.0.0.1:51803
GET /        -> ("HTTP/1.1 200 OK", "<h1>你好，Rust 服务器</h1>")
GET /nothing -> ("HTTP/1.1 404 NOT FOUND", "<h1>404：没这个页面</h1>")
4 个并发 /sleep 总耗时 812.417833ms（≈ 4×200ms：一个接一个）
```

### 用线程池提高吞吐量（Improving Throughput with a Thread Pool）

**线程池**：事先启动固定数量的线程，等着领任务。请求来了，把"处理这个请求"丢给池子，池里空闲线程取走执行。

为什么不是"每个请求开一个线程"？

#### 为每个请求生成一个线程（Spawning a Thread for Each Request）

最直接的写法：

```rust,no_run
use std::net::{TcpListener, TcpStream};
use std::thread;

fn handle_connection(_stream: TcpStream) {}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    for stream in listener.incoming() {
        let stream = stream.unwrap();
        thread::spawn(|| {
            handle_connection(stream); // stream 被按值使用，闭包自动获得其所有权
        });
    }
}
```

上面能不能编译？能：`handle_connection(stream)` 里用到了 `stream`，Rust 2021 起闭包按字段推断捕获方式，这里 `stream` 被按值使用，所以闭包自动 move 它。但习惯上写成 `thread::spawn(move || ...)` 更明确。

缺点：**不限数量**。有人故意一次发上万个请求（DoS 攻击），你就开上万个线程，内存和调度开销把机器拖垮。所以要**限制线程数量**。

> 🧠 对比：Go 的 goroutine 很轻（几 KB），"每个连接一个 goroutine"是惯用法；Rust 的 `std::thread` 是**真 OS 线程**（每个默认 2MB 栈空间的虚拟地址，主要看操作系统），所以要用池；想要轻量并发请看 [ch17-async.md](ch17-async.md) 的 `async` / `tokio`。

#### 创建有限数量的线程（Creating a Finite Number of Threads）

我们想要的 API（先写调用方，再让编译器教我们）：

```text
let pool = ThreadPool::new(4);
for stream in listener.incoming() {
    let stream = stream.unwrap();
    pool.execute(|| {
        handle_connection(stream);
    });
}
```

`execute` 的形状模仿 `thread::spawn`：接收一个闭包。

#### 用编译器驱动开发来构建 ThreadPool（Building ThreadPool Using Compiler Driven Development）

做法：**先写调用代码，编译，读错误，补最小实现，再编译……**。这是 Rust 的"编译器驱动开发"（compiler-driven development）：编译器的错误消息就是你的待办清单。

第一步：什么都没有，编译：

```rust,compile_fail,E0599
use std::net::TcpListener;
struct ThreadPool;
fn main() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let pool = ThreadPool::new(4);
    for stream in listener.incoming() {
        let _s = stream.unwrap();
        pool.execute(|| {});
    }
}
```

```text
error[E0599]: no associated function or constant named `new` found for struct `ThreadPool` in the current scope
 --> p1.rs:5:28
  |
2 | struct ThreadPool;
  | ----------------- associated function or constant `new` not found for this struct
...
5 |     let pool = ThreadPool::new(4);
  |                            ^^^ associated function or constant not found in `ThreadPool`
```

→ 补 `new`。再编译，下一个错误是没有 `execute`。如此往复。

#### 验证 `new` 中的线程数量（Validating the Number of Threads in `new`）

线程数为 0 没意义。可以：

- `assert!(size > 0)`：panic（官方书的选择，因为"传 0"是调用者的编程错误）。
- 返回 `Result<ThreadPool, PoolCreationError>`：更像库的做法。

```rust
pub struct ThreadPool {
    threads: Vec<std::thread::JoinHandle<()>>,
}

impl ThreadPool {
    /// 创建线程池。
    ///
    /// `size` 是池中线程的数量。
    ///
    /// # Panics
    ///
    /// 当 `size` 为零时，`new` 会 panic。
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);
        ThreadPool { threads: Vec::with_capacity(size) }
    }
}

fn main() {
    let pool = ThreadPool::new(4);
    println!("{}", pool.threads.capacity());
    // 输出: 4
}
```

这里用的是文档注释 `# Panics` 小节——Rust 的惯例，函数可能 panic 时写明（Clippy 的 `missing_panics_doc` 会检查）。

> 💡 小知识：`Vec::with_capacity(size)` 只预分配空间，**不是**创建 size 个元素，`len()` 仍为 0。

#### 创建空间来存储线程（Creating Space to Store the Threads）

`thread::spawn` 返回 `JoinHandle<T>`。我们要等它们"领任务"，所以：线程池里存 `Vec<JoinHandle<()>>`。可是 `thread::spawn` 一创建就**立刻执行**一个闭包——我们此时还没有任务，只想"创建一个等待任务的线程"。解决：每个线程循环等待任务，由 `Worker` 结构体封装。

#### 把代码从 ThreadPool 发送到线程（Sending Code from the ThreadPool to a Thread）

引入 `Worker`（工人）：

```rust
use std::thread;

struct Worker {
    id: usize,
    thread: thread::JoinHandle<()>,
}

impl Worker {
    fn new(id: usize) -> Worker {
        let thread = thread::spawn(|| {
            // 稍后：循环等任务
        });
        Worker { id, thread }
    }
}

fn main() {
    let w = Worker::new(0);
    w.thread.join().unwrap();
    println!("worker {} 退出", w.id);
    // 输出: worker 0 退出
}
```

为什么不直接存 `JoinHandle`，而要包一层 `Worker { id, thread }`？—— 它是一个概念上的"池中工人"，以后要加 id（打印调试）、`Option` 化（优雅关闭时 `take`）等。**用类型表达概念**是 Rust 的惯用思路。

#### 通过 channel 向线程发送请求（Sending Requests to Threads via Channels）

任务从哪来？—— **channel**（通道）：

- `ThreadPool` 持有 `Sender`；`execute` 把任务 `send` 进去。
- 每个 `Worker` 从 `Receiver` 里 `recv` 任务。

问题：`mpsc` 是 **m**ultiple **p**roducer, **s**ingle **c**onsumer（多生产者单消费者），`Receiver` **不能 clone**，也不能给多个线程各拿一份。官方书的解决：`Arc<Mutex<Receiver<Job>>>`：

- `Arc`（原子引用计数）：多个 worker **共享所有权**。
- `Mutex`：同一时刻只有一个 worker 在 `recv`，其它排队。

**先看一个会失败的写法**：

```rust,compile_fail,E0382
use std::sync::mpsc;
use std::thread;
fn main() {
    let (_tx, rx) = mpsc::channel::<u32>();
    let mut v = Vec::new();
    for _ in 0..2 {
        v.push(thread::spawn(move || { let _ = rx.recv(); }));
    }
}
```

```text
error[E0382]: use of moved value: `rx`
 --> p2.rs:7:30
  |
4 |     let (_tx, rx) = mpsc::channel::<u32>();
  |               -- move occurs because `rx` has type `std::sync::mpsc::Receiver<u32>`, which does not implement the `Copy` trait
5 |     let mut v = Vec::new();
6 |     for _ in 0..2 {
  |     ------------- inside of this loop
7 |         v.push(thread::spawn(move || { let _ = rx.recv(); }));
  |                              ^^^^^^^           -- use occurs due to use in closure
  |                              |
  |                              value moved into closure here, in previous iteration of loop
```

→ 用 `Arc<Mutex<_>>` 共享。

`Job` 是什么类型？—— 任务是不同的闭包，类型各不相同，但 channel 里元素类型必须一致，所以用 **trait 对象** + `Box`：

```rust
type Job = Box<dyn FnOnce() + Send + 'static>;

fn main() {
    let jobs: Vec<Job> = vec![
        Box::new(|| println!("任务 A")),
        Box::new(|| println!("任务 B")),
    ];
    for j in jobs {
        j(); // FnOnce：调用时消耗自己
    }
    // 输出: 任务 A  任务 B
}
```

逐个解释这三个约束（官方书同样推导）：

| 约束 | 为什么 |
|---|---|
| `FnOnce()` | 每个任务只执行一次（`thread::spawn` 也要 `FnOnce`），且任务内部可能 move 走捕获的变量 |
| `Send` | 任务要从"提交的线程"送到"worker 线程"，必须跨线程安全 |
| `'static` | 不知道线程何时运行完，所以不能借用任何局部变量 |

去掉 `Send` 的真实错误（`c21_job_boxing` 的实验 1）：

```rust,compile_fail,E0277
use std::thread;
type Job = Box<dyn FnOnce() + 'static>;
fn main() {
    let j: Job = Box::new(|| println!("hi"));
    thread::spawn(move || j());
}
```

```text
error[E0277]: `dyn FnOnce()` cannot be sent between threads safely
   --> p3.rs:5:19
    |
  5 |     thread::spawn(move || j());
    |     ------------- ^^^^^^^^^^^ `dyn FnOnce()` cannot be sent between threads safely
    |
    = help: the trait `Send` is not implemented for `dyn FnOnce()`
    = note: required for `std::ptr::Unique<dyn FnOnce()>` to implement `Send`
note: required by a bound in `spawn`
    |
128 |     F: Send + 'static,
    |        ^^^^ required by this bound in `spawn`
```

> 🧠 对比：这相当于 GCD 的 `dispatch_block_t`（`void(^)(void)`），或 C++ 的 `std::function<void()>` 外加线程安全约束。Rust 把"能不能跨线程"写在类型里，由编译器检查。

#### 实现 `execute` 方法（Implementing the `execute` Method）

```rust
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: mpsc::Sender<Job>,
}

struct Worker {
    id: usize,
    thread: thread::JoinHandle<()>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || {
            loop {
                // lock() 拿锁 → recv() 阻塞等任务 → 语句结束 guard 立刻释放
                let job = receiver.lock().unwrap().recv().unwrap();
                println!("Worker {id} 拿到任务，开始执行");
                job();
            }
        });
        Worker { id, thread }
    }
}

impl ThreadPool {
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);
        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));
        let mut workers = Vec::with_capacity(size);
        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }
        ThreadPool { workers, sender }
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        self.sender.send(job).unwrap();
    }
}

fn main() {
    let pool = ThreadPool::new(2);
    pool.execute(|| println!("hello from job"));
    std::thread::sleep(std::time::Duration::from_millis(50));
    println!("worker 数量 = {}", pool.workers.len());
    let _ = pool.workers[0].id;
    let _ = &pool.workers[0].thread;
    // 输出: Worker 0 拿到任务，开始执行（也可能是 Worker 1）  hello from job  worker 数量 = 2
}
```

`execute` 的签名 `where F: FnOnce() + Send + 'static` 与 `Job` 的约束完全一致——因为我们要把 `Box::new(f)` 塞进 `Box<dyn FnOnce() + Send + 'static>`。

> ⚠️ 坑（**面试级**）：**不要写成 `while let Ok(job) = receiver.lock().unwrap().recv() { job(); }`**。`while let` 的 scrutinee 里的临时值（MutexGuard）要活到整个循环体结束，意味着你**执行任务期间一直持锁**，其它 worker 拿不到锁，所有任务实际上串行执行！`let job = receiver.lock().unwrap().recv().unwrap();` 是一条独立语句，分号处 guard 就释放了。`c21_job_boxing` 的"试着改改 3"让你亲手验证：任务耗时 30ms 的 8 个任务，正确写法约 60ms 完成（4 个 worker × 2 轮），错误写法约 240ms。[未验证：错误写法的具体耗时，建议你亲自改一下数一数]
>
> 在 2024 edition 里 `if let` 的临时值作用域改了（见 [x07](x07-editions-and-new-features.md)），但 `while let` 的规则没有变，这个坑依然存在。

> 🛠️ 社区实践：真实项目里用 `crossbeam-channel`（mpmc，Receiver 可 clone，无需 `Arc<Mutex<_>>`）或 `rayon`（工作窃取线程池）或 `tokio`。本章的价值是理解原理。

运行 `cargo run -p lab --bin p05_web_server`，阶段 2 实测：

```text
=== 阶段 2：线程池 v1（官方 21-02）===
    [v1] worker 0 拿到任务
    [v1] worker 1 拿到任务
    [v1] worker 2 拿到任务
    [v1] worker 3 拿到任务
4 个并发 /sleep 总耗时 206.05725ms（≈ 200ms：4 个 worker 同时睡）
```

阶段 1 是 812ms，阶段 2 是 206ms：线程池让 4 个慢请求并行。

## 21.3 优雅关闭与清理（Graceful Shutdown and Cleanup）

现在的线程池：`ThreadPool` 被丢弃时（比如 `main` 结束或 Ctrl-C），worker 线程是"野"的——没有人等它们。正在处理的请求会被突然中断。

我们想做到：**收到停止信号 → 不再接新请求 → 让正在处理的请求跑完 → 所有线程 `join` → 退出**。

### 在 `ThreadPool` 上实现 `Drop` trait（Implementing the Drop Trait on ThreadPool）

第一个想法：在 `Drop` 里遍历 workers 调 `join`。但：

```rust,compile_fail,E0507
use std::thread;
struct W { thread: thread::JoinHandle<()> }
fn main() {
    let mut ws = vec![W { thread: thread::spawn(|| {}) }];
    for w in &mut ws { w.thread.join().unwrap(); }
}
```

```text
error[E0507]: cannot move out of `w.thread` which is behind a mutable reference
   --> p4.rs:5:24
    |
  5 |     for w in &mut ws { w.thread.join().unwrap(); }
    |                        ^^^^^^^^ ------ `w.thread` moved due to this method call
    |                        |
    |                        move occurs because `w.thread` has type `JoinHandle<()>`, which does not implement the `Copy` trait
    |
note: `JoinHandle::<T>::join` takes ownership of the receiver `self`, which moves `w.thread`
    |
149 |     pub fn join(self) -> Result<T> {
    |                 ^^^^
```

`join(self)` 要拿走所有权，但 `drop(&mut self)` 只有借用。**解决：把 `thread` 字段改成 `Option<JoinHandle<()>>`，用 `Option::take()` 取出所有权**（留下 `None`）。

### 向线程发出停止监听任务的信号（Signaling to the Threads to Stop Listening for Jobs）

只 `join` 还不够：worker 正阻塞在 `recv()` 等新任务，永远不会自己停 → `join` 死锁。我们要**让 `recv()` 返回 `Err`**，这发生在**所有 `Sender` 都被 drop 时**（通道关闭）。所以把 `sender` 也包成 `Option<Sender<Job>>`，`Drop` 里先 `take()` 并 drop 掉，worker 的 `recv()` 返回 `Err` → `break` 退出循环 → 然后才能 `join`。

完整的 `Drop` 实现（取自 `lab/src/bin/p05_web_server/pool.rs`）：

```rust
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || {
            loop {
                let message = receiver.lock().unwrap().recv();
                match message {
                    Ok(job) => {
                        println!("    worker {id} 拿到任务");
                        job();
                    }
                    Err(_) => {
                        println!("    worker {id} 发现通道已关闭，退出");
                        break;
                    }
                }
            }
        });
        Worker { id, thread: Some(thread) }
    }
}

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

impl ThreadPool {
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);
        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));
        let workers = (0..size).map(|id| Worker::new(id, Arc::clone(&receiver))).collect();
        ThreadPool { workers, sender: Some(sender) }
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.sender.as_ref().unwrap().send(Box::new(f)).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        // 顺序很重要：先关通道，再 join。反过来会死锁。
        drop(self.sender.take());
        for worker in &mut self.workers {
            println!("    等待 worker {} 收工…", worker.id);
            if let Some(thread) = worker.thread.take() {
                thread.join().unwrap();
            }
        }
    }
}

fn main() {
    let pool = ThreadPool::new(2);
    pool.execute(|| println!("    一个任务"));
    // pool 在 main 结束时 drop：关通道 → worker 退出 → join
}
```

### 让服务器自己退出

官方书的做法是：`for stream in listener.incoming().take(2)`，只处理 2 个请求就跳出循环，`pool` 离开作用域触发 `Drop`。这在示例里很方便但"不真实"。真实服务器的停止信号通常来自：

- `Ctrl-C`（SIGINT）→ 用 `ctrlc` crate 或 `tokio::signal` 触发一个全局的原子布尔停止标志（`std::sync::atomic` 模块里的布尔类型）。
- 管理接口 `/shutdown`。
- 超时或 supervisor 信号。

`listener.incoming()` 会**阻塞**在 `accept` 上，所以标志位本身唤不醒它——常见做法是：设标志后**自己再连一次自己**（"自唤醒"），或把 listener 设为非阻塞轮询，或者直接用 `tokio::select!`。

`p05_web_server` 的阶段 3 用 `take(5)` 让服务器处理 5 个连接后收工，实测输出：

```text
=== 阶段 3：优雅关闭（官方 21-03）===
    [v2] worker 0 拿到任务
    [v2] worker 1 拿到任务
    [v2] worker 2 拿到任务
3 个 /sleep 完成，耗时 204.67125ms
    [v2] worker 0 拿到任务
GET / -> ("HTTP/1.1 200 OK", "<h1>你好，Rust 服务器</h1>")
服务器：不再接受新连接，开始 drop 线程池
    [v2] 等待 worker 0 收工…
    [v2] worker 2 拿到任务
    [v2] worker 2 发现通道已关闭，退出
    [v2] worker 1 发现通道已关闭，退出
    [v2] worker 0 发现通道已关闭，退出
GET /x -> ("HTTP/1.1 404 NOT FOUND", "<h1>404：没这个页面</h1>")
    [v2] 等待 worker 1 收工…
    [v2] 等待 worker 2 收工…
服务器已完全关闭。
```

> 💡 小知识：输出是**交错**的——客户端线程和服务器线程同时在 `println!`，每次运行顺序会不同。这不是 bug，而是并发的本来面目。所以官方书的示例也叫你"每次运行可能顺序不同"。要稳定输出，需要同步或把日志收集到一个通道里再打印。

> ⚠️ 坑：不要在 `Drop` 里 `unwrap()` 一个可能 panic 的 `join()` 而不考虑后果：如果 worker 线程 panic 了，`join()` 返回 `Err`，`unwrap` 会在 `drop` 里再 panic——如果此时本来就在 panic 展开，会触发 **double panic → 进程 abort**。生产代码里应该记录日志而不是 `unwrap`。

> ⚠️ 坑：一个 worker 在执行任务时 panic，它所在的线程就挂了，**线程池会悄悄少一个 worker**（而且持有 `Mutex` 时 panic 还会让锁中毒 `PoisonError`，之后所有 `lock().unwrap()` 都 panic）。生产级线程池会 `catch_unwind` 保护任务，或把 worker 重新拉起。`rayon` / `tokio` 都做了这类处理。

> 🛠️ 社区实践：看真实项目怎么做：`tokio` 的 `JoinSet` / `CancellationToken`（`tokio-util`）、`axum::serve(...).with_graceful_shutdown(signal)`。

### 项目总结

回顾你用到的语言特性，几乎覆盖了整本书：

| 概念 | 在项目里出现在 |
|---|---|
| 所有权/借用 | `handle_connection(stream)` 获得 stream 的所有权；`&stream` 给 `BufReader` |
| `Result` / `?`/ `unwrap` | `bind`、`incoming`、`read_to_string` |
| 闭包与 `move` | `pool.execute(move || ...)` |
| 泛型 + trait 约束 | `execute<F: FnOnce() + Send + 'static>` |
| trait 对象 | `Box<dyn FnOnce() + Send>` |
| 智能指针 | `Arc`、`Mutex`、`Box` |
| 并发 | `thread::spawn`、`mpsc::channel`、`join` |
| `Drop` / RAII | `ThreadPool` 的优雅关闭 |
| `Option::take` | 把所有权从 `&mut self` 里"拿出来" |

> 🔍 想不起名字时：这个模式叫 **Thread Pool / Worker Pool / Executor**；队列叫 **work queue / task queue / job queue**；"丢进池子等人取走"叫 **submit / dispatch / execute**；"先停止接收，再等干完"叫 **graceful shutdown / drain**。

---

# 第二部分：官方书附录

## 附录 A：关键字（Keywords）

**关键字不能当标识符**（变量名、函数名、字段名、模块名、crate 名、宏名……），除非用原始标识符 `r#`。

### 目前在用的关键字

| 关键字 | 作用 |
|---|---|
| `as` | 基本类型转换；消除 trait 歧义（`<T as Trait>::f`）；`use` 重命名 |
| `async` | 返回 `Future` 而不是阻塞线程 |
| `await` | 挂起执行直到 `Future` 就绪 |
| `break` | 立即退出循环（可带标签、带值） |
| `const` | 常量项、`const fn`、裸指针 `*const T`、`const {}` 块、const 泛型参数 |
| `continue` | 进入下一次循环 |
| `crate` | 路径中指向当前 crate 根 |
| `dyn` | trait 对象的动态分发 |
| `else` | `if` / `if let` / `let else` 的备选 |
| `enum` | 定义枚举 |
| `extern` | 链接外部函数/变量；`extern "C"` ABI；`extern crate` |
| `false` / `true` | 布尔字面量 |
| `fn` | 定义函数 / 函数指针类型 |
| `for` | 迭代；`impl Trait for Type`；高阶生命周期 `for<'a>` |
| `if` | 条件分支 |
| `impl` | 实现固有方法或 trait；`impl Trait` 类型 |
| `in` | `for x in iter` 的一部分 |
| `let` | 绑定变量 |
| `loop` | 无条件循环 |
| `match` | 模式匹配 |
| `mod` | 定义模块 |
| `move` | 让闭包获得捕获值的所有权 |
| `mut` | 可变性（引用、裸指针、绑定） |
| `pub` | 可见性 |
| `ref` | 按引用绑定（模式里） |
| `return` | 从函数返回 |
| `Self` | 当前类型别名 |
| `self` | 方法主体 / 当前模块 |
| `static` | 全局变量 / `'static` 生命周期 |
| `struct` | 定义结构体 |
| `super` | 父模块 |
| `trait` | 定义 trait |
| `type` | 类型别名 / 关联类型 |
| `union` | 定义联合体（**只在 `union` 声明处是关键字**，叫"弱/上下文关键字"） |
| `unsafe` | unsafe 代码、函数、trait、实现 |
| `use` | 引入符号到作用域 |
| `where` | 约束子句 |
| `while` | 条件循环 |

> 💡 小知识：官方书的这张表不含 `safe`（`unsafe extern` 块里的 `safe fn`，同样是上下文关键字）、`macro_rules`（宏声明用）、`'static`（生命周期）、`raw`（`&raw const`）、`auto`（trait 的 `auto` 仍是内部语法）。它们在特定位置才有特殊含义，其它地方可以当标识符用。

### 保留给将来的关键字

目前没有功能，但**已被保留**，不能当标识符用：

```text
abstract  become  box  do  final  gen  macro
override  priv  try  typeof  unsized  virtual  yield
```

> ⚠️ 坑：`gen` 在 **2024 edition** 才保留（为 generator）；`try` 从 2018 起保留；`async`/`await`/`dyn` 从 2018 起是关键字。这就是"同一个名字在旧 crate 里合法"的来源。

### 原始标识符（Raw Identifiers）

用 `r#` 前缀让关键字当标识符：

```rust
fn r#match(needle: &str, haystack: &str) -> bool {
    haystack.contains(needle)
}

fn main() {
    assert!(r#match("foo", "foobar"));
    println!("找到了");
    // 输出: 找到了
}
```

没有 `r#` 时的错误（官方书里给出的 2018+ 版本）：

```text
error: expected identifier, found keyword `match`
 --> src/main.rs:4:4
  |
4 | fn match(needle: &str, haystack: &str) -> bool {
  |    ^^^^^ expected identifier, found keyword
```

用途：

1. **调用旧 edition 或其它语言写的库**里恰好叫 `try`、`async`、`gen`、`match` 等的函数/字段。例如依赖一个 2015 edition 的库里有 `try()` 函数，你在 2018+ 调用就得写 `r#try()`。
2. **FFI / 序列化字段名**：`serde` 里字段叫 `type` 很常见，Rust 里写 `r#type`，序列化出来是 `"type"`。（`serde` 会自动去掉 `r#`。）

```rust
#[derive(Debug)]
struct Event {
    r#type: String, // JSON 里常见的 "type" 字段
    r#async: bool,
}

fn main() {
    let e = Event { r#type: "click".into(), r#async: false };
    println!("{e:?}");
    // 输出: Event { type: "click", async: false }
}
```

## 附录 B：运算符与符号（Operators and Symbols）

### 运算符（Table B-1）

最后一列是可重载该运算符的 trait（空表示不可重载）。

| 运算符 | 示例 | 说明 | 重载 trait |
|---|---|---|---|
| `!` | `ident!(...)`、`ident!{...}`、`ident![...]` | 宏调用 | |
| `!` | `!expr` | 按位/逻辑取反 | `Not` |
| `!=` | `expr != expr` | 不等 | `PartialEq` |
| `%` | `expr % expr` | 取余 | `Rem` |
| `%=` | `var %= expr` | 取余并赋值 | `RemAssign` |
| `&` | `&expr`、`&mut expr` | 借用 | |
| `&` | `&type`、`&mut type`、`&'a type` | 引用类型 | |
| `&` | `expr & expr` | 按位与 | `BitAnd` |
| `&=` | `var &= expr` | 按位与并赋值 | `BitAndAssign` |
| `&&` | `expr && expr` | 短路逻辑与 | |
| `*` | `expr * expr` | 乘 | `Mul` |
| `*=` | `var *= expr` | 乘并赋值 | `MulAssign` |
| `*` | `*expr` | 解引用 | `Deref` |
| `*` | `*const type`、`*mut type` | 裸指针 | |
| `+` | `trait + trait`、`'a + trait` | 复合类型约束 | |
| `+` | `expr + expr` | 加 | `Add` |
| `+=` | `var += expr` | 加并赋值 | `AddAssign` |
| `,` | `expr, expr` | 参数/元素分隔符 | |
| `-` | `-expr` | 取负 | `Neg` |
| `-` | `expr - expr` | 减 | `Sub` |
| `-=` | `var -= expr` | 减并赋值 | `SubAssign` |
| `->` | `fn(...) -> type`、`\|…\| -> type` | 函数/闭包返回类型 | |
| `.` | `expr.ident` | 字段访问 | |
| `.` | `expr.ident(expr, ...)` | 方法调用 | |
| `.` | `expr.0`、`expr.1` | 元组下标 | |
| `..` | `..`、`expr..`、`..expr`、`expr..expr` | 右开范围字面量 | `PartialOrd` |
| `..=` | `..=expr`、`expr..=expr` | 右闭范围字面量 | `PartialOrd` |
| `..` | `..expr` | 结构体更新语法 | |
| `..` | `variant(x, ..)`、`struct_type { x, .. }` | "其余部分"模式 | |
| `...` | `expr...expr` | （已废弃，用 `..=`）模式里的闭区间 | |
| `/` | `expr / expr` | 除 | `Div` |
| `/=` | `var /= expr` | 除并赋值 | `DivAssign` |
| `:` | `pat: type`、`ident: type` | 类型约束 | |
| `:` | `ident: expr` | 结构体字段初始化 | |
| `:` | `'a: loop {...}` | 循环标签 | |
| `;` | `expr;` | 语句/项终止符 | |
| `;` | `[...; len]` | 定长数组语法的一部分 | |
| `<<` | `expr << expr` | 左移 | `Shl` |
| `<<=` | `var <<= expr` | 左移并赋值 | `ShlAssign` |
| `<` | `expr < expr` | 小于 | `PartialOrd` |
| `<=` | `expr <= expr` | 小于等于 | `PartialOrd` |
| `=` | `var = expr`、`ident = type` | 赋值/等价 | |
| `==` | `expr == expr` | 相等 | `PartialEq` |
| `=>` | `pat => expr` | match 分支 | |
| `>` | `expr > expr` | 大于 | `PartialOrd` |
| `>=` | `expr >= expr` | 大于等于 | `PartialOrd` |
| `>>` | `expr >> expr` | 右移 | `Shr` |
| `>>=` | `var >>= expr` | 右移并赋值 | `ShrAssign` |
| `@` | `ident @ pat` | 模式绑定 | |
| `^` | `expr ^ expr` | 按位异或 | `BitXor` |
| `^=` | `var ^= expr` | 按位异或并赋值 | `BitXorAssign` |
| `\|` | `pat \| pat` | 模式备选 | |
| `\|` | `expr \| expr` | 按位或 | `BitOr` |
| `\|=` | `var \|= expr` | 按位或并赋值 | `BitOrAssign` |
| `\|\|` | `expr \|\| expr` | 短路逻辑或 | |
| `?` | `expr?` | 错误传播 | （`Try` trait，不稳定，只能用于内置类型） |

> 🧠 对比：Rust **没有** `++` / `--`、没有三元 `?:`（用 `if` 表达式）、没有逗号运算符。`?` 不是三元运算，是错误传播。

> 🔍 想不起名字时：`::<>` 叫 **turbofish**（涡轮鱼）；`..=` 是 inclusive range；`@` 是 binding pattern（`n @ 1..=5`）；`'a: loop` 是 loop label；`|x| x + 1` 是 closure 语法（和位或 `|` 同符号，位置不同含义不同）。

### 非运算符符号（Tables B-2 ~ B-10）

**B-2 独立语法**

| 符号 | 说明 |
|---|---|
| `'ident` | 具名生命周期或循环标签 |
| `42u8`、`1i32`、`3.0f64`、`1usize` | 指定类型的数字字面量 |
| `"..."` | 字符串字面量 |
| `r"..."`、`r#"..."#`、`r##"..."##` | 原始字符串（不处理转义） |
| `b"..."` | 字节串（`&[u8; N]`） |
| `br"..."`、`br#"..."#` | 原始字节串 |
| `'...'` | 字符字面量 |
| `b'...'` | ASCII 字节字面量 |
| `\|…\| expr` | 闭包 |
| `!` | 永不返回的底类型（never type） |
| `_` | 忽略的模式绑定；也用于整数字面量分隔（`1_000_000`） |

> 💡 小知识：除了官方书这张表，现代 Rust 还有 `c"..."`（C 字符串字面量，`&CStr`，1.77 起）：`c"hello"`，在 `x07` 的 `unsafe extern` 示例里用到。

**B-3 路径相关**

| 符号 | 说明 |
|---|---|
| `ident::ident` | 命名空间路径 |
| `::path` | 相对于 crate 根的绝对路径 |
| `self::path` | 相对于当前模块 |
| `super::path` | 相对于父模块 |
| `type::ident`、`<type as trait>::ident` | 关联常量、函数、类型 |
| `<type>::...` | 无法直接命名的类型的关联项（如 `<&T>::...`、`<[T]>::...`） |
| `trait::method(...)` | 用 trait 名消除方法歧义 |
| `type::method(...)` | 用类型名消除歧义 |
| `<type as trait>::method(...)` | 同时指定 trait 和类型 |

**B-4 泛型**

| 符号 | 说明 |
|---|---|
| `path<...>` | 类型里的泛型参数（`Vec<u8>`） |
| `path::<...>`、`method::<...>` | 表达式里的泛型参数（**turbofish**，`"42".parse::<i32>()`） |
| `fn ident<...>`、`struct ident<...>`、`enum ident<...>`、`impl<...>` | 定义泛型 |
| `for<...> type` | 高阶 trait bound（HRTB） |
| `type<ident=type>` | 指定关联类型（`Iterator<Item = T>`） |

**B-5 trait 约束**

| 符号 | 说明 |
|---|---|
| `T: U` | `T` 必须实现 `U` |
| `T: 'a` | `T` 的生存期不短于 `'a` |
| `T: 'static` | `T` 不含非 `'static` 的借用 |
| `'b: 'a` | 生命周期 `'b` 至少和 `'a` 一样长 |
| `T: ?Sized` | 允许动态大小类型 |
| `'a + trait`、`trait + trait` | 复合约束 |

**B-6 宏与属性**

| 符号 | 说明 |
|---|---|
| `#[meta]` | 外部属性（修饰紧随其后的项） |
| `#![meta]` | 内部属性（修饰所在的 crate/模块） |
| `$ident` | 宏替换 |
| `$ident:kind` | 宏元变量 |
| `$(...)...` | 宏重复 |
| `ident!(...)` | 宏调用 |

**B-7 注释**

| 符号 | 说明 |
|---|---|
| `//` | 行注释 |
| `//!` | 内部行文档注释 |
| `///` | 外部行文档注释 |
| `/*...*/` | 块注释 |
| `/*!...*/` | 内部块文档注释 |
| `/**...*/` | 外部块文档注释 |

**B-8 圆括号**

| 符号 | 说明 |
|---|---|
| `()` | 空元组（unit），字面量和类型 |
| `(expr)` | 括号表达式 |
| `(expr,)` | 单元素元组表达式（**逗号不能省**） |
| `(type,)` | 单元素元组类型 |
| `(expr, ...)`、`(type, ...)` | 元组表达式/类型 |
| `expr(expr, ...)` | 函数调用；也用于初始化元组结构体和元组枚举变体 |

**B-9 花括号**

| 上下文 | 说明 |
|---|---|
| `{...}` | 块表达式 |
| `Type {...}` | 结构体字面量 |

**B-10 方括号**

| 上下文 | 说明 |
|---|---|
| `[...]` | 数组字面量 |
| `[expr; len]` | `len` 个 `expr` 的数组字面量 |
| `[type; len]` | 数组类型 |
| `expr[expr]` | 索引；可重载（`Index`、`IndexMut`） |
| `expr[..]`、`expr[a..]`、`expr[..b]`、`expr[a..b]` | 用 `RangeFull`/`RangeFrom`/`RangeTo`/`Range` 做"切片式索引" |

用代码快速验证几个容易忘的：

```rust
fn main() {
    // turbofish
    let n = "42".parse::<i32>().unwrap();
    // 单元素元组：逗号不能省
    let t = (5,);
    // 范围、绑定模式、标签
    let mut hit = 0;
    'outer: for i in 0..=3 {
        for j in 0..=3 {
            if i * j == 4 {
                hit = i * 10 + j;
                break 'outer;
            }
        }
    }
    let msg = match n {
        x @ 1..=9 => format!("个位数 {x}"),
        x @ 10..=99 => format!("两位数 {x}"),
        _ => "其它".to_string(),
    };
    println!("{n} {t:?} {hit} {msg}");
    // 输出: 42 (5,) 22 两位数 42
}
```

## 附录 C：可派生的 trait（Derivable Traits）

`#[derive(...)]` 让编译器自动生成 trait 的"默认实现"。标准库提供的可派生 trait：

| trait | 用途 | 派生要求 |
|---|---|---|
| `Debug` | `{:?}` 程序员输出 | 所有字段都实现 `Debug` |
| `PartialEq` / `Eq` | 相等比较（`==`、`!=`） | 所有字段 `PartialEq` / `Eq` |
| `PartialOrd` / `Ord` | 排序比较（`<` `>`、`sort`、`max`） | 所有字段；`Ord` 还要先有 `Eq` + `PartialOrd` |
| `Clone` / `Copy` | 复制 | 所有字段 `Clone` / `Copy`；`Copy` 要先有 `Clone`；不能有 `Drop` |
| `Hash` | 计算哈希值，作 `HashMap` 的键 | 所有字段 `Hash` |
| `Default` | 默认值 | 所有字段 `Default`；枚举需 `#[default]` 标记变体 |

### `Debug`：程序员输出

```rust
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{:?}", p);
    println!("{:#?}", p);
    // 输出: Point { x: 1, y: 2 }
    //       Point {
    //           x: 1,
    //           y: 2,
    //       }
}
```

`assert_eq!` 失败时要打印两边的值，所以参与比较的类型必须是 `Debug`。

### `PartialEq` / `Eq`：相等比较

- `PartialEq`：部分等价关系——允许有"不等于自己"的值（`f64::NAN != f64::NAN`）。
- `Eq`：完全等价关系（自反性 `a == a` 永远成立）。没有额外方法，只是个**标记**。`HashMap` 的键必须是 `Eq + Hash`。

```rust
#[derive(PartialEq, Eq, Debug)]
struct Id(u32);

fn main() {
    println!("{}", Id(1) == Id(1));
    println!("{}", f64::NAN == f64::NAN);
    // 输出: true  false
}
```

> ⚠️ 坑：含 `f32` / `f64` 字段的类型只能派生 `PartialEq`，不能 `Eq`、`Hash`、`Ord`。需要给浮点排序：`f64::total_cmp`，或 `ordered-float` crate。

### `PartialOrd` / `Ord`：排序

- 派生的比较规则：**结构体按字段声明顺序做字典序比较；枚举按变体声明顺序**（先声明的更小）。
- `PartialOrd` 返回 `Option<Ordering>`（`f64::NAN` 比不出来返回 `None`）；`Ord` 返回 `Ordering`，才能 `sort()`、放进 `BTreeMap`。

```rust
#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Level {
    Low,
    Mid,
    High,
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Version(u32, u32, u32);

fn main() {
    println!("{}", Level::Low < Level::High);
    println!("{}", Version(1, 2, 3) < Version(1, 10, 0));
    let mut v = vec![Level::High, Level::Low, Level::Mid];
    v.sort();
    println!("{v:?}");
    // 输出: true  true  [Low, Mid, High]
}
```

### `Clone` / `Copy`：复制值

- `Clone`：显式深拷贝（`.clone()`），可能很贵（`Vec`、`String` 会分配堆内存）。
- `Copy`：隐式按位复制（赋值/传参时），不需要 `.clone()`，要求类型**简单**（整数、`bool`、`char`、全是 `Copy` 的结构体）。**`Copy` 类型不能有 `Drop`**（E0184），也不能含 `String`、`Vec`。

```rust
#[derive(Clone, Copy, Debug)]
struct P(i32, i32);

#[derive(Clone, Debug)]
struct Named(String);

fn main() {
    let a = P(1, 2);
    let b = a; // Copy：a 仍然可用
    println!("{a:?} {b:?}");

    let n = Named("x".into());
    let m = n.clone(); // 必须显式 clone
    println!("{n:?} {m:?}");
    // 输出: P(1, 2) P(1, 2)  Named("x") Named("x")
}
```

### `Hash`：映射成固定大小的哈希值

```rust
use std::collections::HashSet;

#[derive(Hash, PartialEq, Eq, Debug)]
struct Key {
    a: u32,
    b: String,
}

fn main() {
    let mut set = HashSet::new();
    set.insert(Key { a: 1, b: "x".into() });
    println!("{}", set.contains(&Key { a: 1, b: "x".into() }));
    // 输出: true
}
```

约定：**`a == b` 必须推出 `hash(a) == hash(b)`**。手写 `PartialEq` 时若改了相等语义，`Hash` 也要同步改，否则 `HashMap` 行为错乱。

### `Default`：默认值

```rust
#[derive(Default, Debug)]
struct Config {
    name: String,
    retries: u32,
    verbose: bool,
    mode: Mode,
}

#[derive(Default, Debug)]
enum Mode {
    #[default]
    Fast,
    Safe,
}

fn main() {
    let c = Config { retries: 3, ..Default::default() }; // 结构体更新语法 + Default
    println!("{c:?}");
    let _ = Mode::Safe;
    // 输出: Config { name: "", retries: 3, verbose: false, mode: Fast }
}
```

`..Default::default()`（struct update syntax + `Default`）是构造"大多数字段取默认"的结构体的惯用法。

> 💡 小知识：标准库没提到但常用的还有 `serde` 的 `Serialize` / `Deserialize`、`thiserror` 的 `Error`、`clap` 的 `Parser`……都是**第三方 derive 宏**；怎么写自己的 derive 见 [ch20-macros.md](ch20-macros.md)。

> 🛠️ 社区实践：几乎所有公开类型都应该至少派生 `Debug`（clippy 的 `missing_debug_implementations` 是常见 lint）；能 `Clone` 就 `Clone`；纯数据且小的类型派生 `Copy`；能当 map 键的派生 `Hash, Eq`。顺序常写成 `#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]`。

## 附录 D：有用的开发工具（Useful Development Tools）

详细用法在 [x05-debugging-and-performance.md](x05-debugging-and-performance.md) 与 [x04-toolchain-and-workflow.md](x04-toolchain-and-workflow.md)，这里给摘要。

### 用 `rustfmt` 自动格式化

```text
cargo fmt              # 格式化整个 crate / 工作区
cargo fmt -- --check   # 只检查不改（CI 用），不通过时退出码非 0
rustfmt --edition 2024 src/main.rs   # 直接格式化单个文件
```

配置放 `rustfmt.toml`（或 `.rustfmt.toml`）。

### 用 `rustfix` 修复代码

编译器的 warning 里很多带有"可机器应用的修复建议"；`cargo fix` 就是调用 **rustfix** 自动应用：

```text
cargo fix                  # 应用 rustc 警告里的修复
cargo fix --edition        # 迁移到下一个 edition（见 x07）
cargo fix --allow-dirty    # 工作区有未提交改动时也允许
```

### 用 Clippy 获得更多 lint

```text
cargo clippy               # 运行 clippy
cargo clippy --fix         # 自动应用可修复项
cargo clippy -- -D warnings   # 把警告当错误（CI）
```

本机版本：`clippy 0.1.97`（与 rustc 1.97 配套）。

### 用 rust-analyzer 做 IDE 集成

官方推荐的语言服务器（LSP）：补全、跳转、重构、内联类型提示、运行/调试测试按钮。VS Code 装 "rust-analyzer" 扩展；Xcode 不支持。

> ⚠️ 坑：本机（Homebrew 版 Rust）**没有预装 `rust-analyzer` 二进制**（`which rust-analyzer` 无输出）。VS Code 的 rust-analyzer 扩展自带一份，不用单独装；其他编辑器用 `brew install rust-analyzer`。

## 附录 E：Edition

简版：**Edition 每三年一版（2015 / 2018 / 2021 / 2024），每个 crate 自选，互相兼容；用 `cargo fix --edition` 迁移**。完整的逐版变化、示例与迁移流程见 [x07-editions-and-new-features.md](x07-editions-and-new-features.md)。

## 附录 F：本书的翻译

官方书有社区翻译。简体中文：[kaisery.github.io/trpl-zh-cn](https://kaisery.github.io/trpl-zh-cn/)。注意翻译版的更新可能滞后。详见 [x07 第七节](x07-editions-and-new-features.md)。

## 附录 G：Rust 是怎么构建的，以及 "Nightly Rust"

简版：

- **稳定而不停滞**：稳定特性永不删除，升级编译器不破坏你的代码。
- **发布列车**：nightly → beta → stable，每 6 周一班；至少 12 周从合入到稳定。
- **维护时间**：每 6 周一个小版本，稳定通道的 bug 修复以 `1.xx.y` 补丁发布（比如本机 `1.97.1`）。
- **不稳定特性**：只在 nightly、`#![feature(...)]` 之后，stable 上会报 E0554。
- **rustup**：管理多个工具链的官方工具（Homebrew 版没有）。
- **RFC 流程与各团队**：想法 → RFC → 实现（tracking issue）→ 稳定化 FCP → 发布。

完整内容与 RFC 阅读方法见 [x07 第六节](x07-editions-and-new-features.md)。

---

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 只在本机监听 | `TcpListener::bind("127.0.0.1:7878")` | 21.1 |
| 让系统挑空闲端口 | `bind(("127.0.0.1", 0))` + `local_addr()` | 21.1 |
| 一行一行读请求 | `BufReader::new(&stream).lines()` | 21.1 |
| 引入 `write_all` / `lines` | `use std::io::prelude::*` | 21.1 |
| 写响应 | `stream.write_all(response.as_bytes())` | 21.1 |
| Content-Length | `body.len()`（字节数） | 21.1 |
| 按请求行分发 | `match &request_line[..] { ... }` | 21.2 |
| 限制并发线程数 | 线程池：channel + N 个 worker | 21.2 |
| 任务类型 | `Box<dyn FnOnce() + Send + 'static>` | 21.2 |
| 多 worker 共享接收端 | `Arc<Mutex<Receiver<Job>>>` | 21.2 |
| 避免 worker 持锁执行任务 | 先 `let job = rx.lock().unwrap().recv()`，再 `job()` | 21.2 |
| 在 `drop` 里取走 JoinHandle | `Option<JoinHandle>` + `.take()` | 21.3 |
| 优雅停止 | 先 drop `Sender`，再 `join` 所有 worker | 21.3 |
| 把关键字当标识符 | `r#match` | 附录 A |
| 查某个符号的意思 | 附录 B 表 | 附录 B |
| 给类型自动加能力 | `#[derive(Debug, Clone, PartialEq, ...)]` | 附录 C |
| 结构体大部分取默认 | `..Default::default()` | 附录 C |
| 自动应用编译器建议 | `cargo fix` | 附录 D |
| 升级 edition | `cargo fix --edition` | 附录 E |

## 常见编译错误

| 错误码 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| E0599 | 方法/函数不存在（含"trait 没引入"） | 没有 `use std::io::Write;` 就调 `stream.write_all(...)` | `use std::io::prelude::*;` |
| E0599 | `ThreadPool::new` 不存在 | 先写调用，没实现 | 补 `impl ThreadPool { pub fn new(..) }`（编译器驱动开发的起点） |
| E0382 | 值在上一次循环迭代里已被 move | `for _ in 0..2 { thread::spawn(move \|\| rx.recv()) }` | `Arc<Mutex<Receiver>>` + `Arc::clone` |
| E0277 | `dyn FnOnce()` 不能跨线程发送 | `type Job = Box<dyn FnOnce() + 'static>` 传给 `thread::spawn` | 加 `+ Send` |
| E0507 | 不能从 `&mut` 后面移出 | `for w in &mut ws { w.thread.join() }` | `Option<JoinHandle>` + `.take()` |
| E0373 | 闭包可能比借用的变量活得更久 | `thread::spawn(\|\| println!("{x}"))`（x 是局部借用） | `move` 闭包 |
| E0106 | 缺生命周期标注 | 返回 `&str` 的函数有多个引用参数 | 标 `<'a>` |

真实错误输出见正文对应小节。

下面是**没有 `use std::io::Write`** 时的真实报错（E0599），读它的 `help:`，编译器已经告诉你该 `use` 什么：

```text
error[E0599]: no method named `write_all` found for struct `TcpStream` in the current scope
    --> p5.rs:6:16
     |
   6 |         stream.write_all(b"x").unwrap();
     |                ^^^^^^^^^
     |
     = help: items from traits can only be used if the trait is in scope
help: trait `Write` which provides `write_all` is implemented but not in scope; perhaps you want to import it
     |
   1 + use std::io::Write;
     |
```

## 动手实验

1. `cargo run -p lab --bin c21_tcp_basics`：看服务器与客户端的 5 个步骤，然后按文件头"试着改改"做 4 个实验。
2. `cargo run -p lab --bin c21_http_parse`：把 RAW 里的某个 `\r\n` 改成 `\n`，观察解析是否失败（`split("\r\n")`）。
3. `cargo run -p lab --bin c21_job_boxing`：多次运行，看任务落在哪个线程是不固定的；然后做"试着改改 3"（把 `let job = ...recv()` 改成 `while let`），数一数总耗时。
4. `cargo run -p lab --bin p05_web_server`：对比阶段 1（≈800ms）和阶段 2（≈200ms）；把 `SLEEP_MS` 改成 500，把阶段 2 的线程池大小改成 2，预测耗时再验证。
5. `cargo run -p lab --bin p05_web_server -- serve 7878`，浏览器开 `http://127.0.0.1:7878/` 和 `/sleep`（两个标签页同时开），再用 `curl -i http://127.0.0.1:7878/` 看原始响应；Ctrl-C 结束。
6. 在 `pool.rs` 的 `Drop` 里把 `drop(self.sender.take())` 注释掉，运行阶段 3：程序卡死。理解"先关通道再 join"，Ctrl-C 结束。

## 自测题

1. `TcpListener::incoming()` 返回的每一项是什么类型？为什么是 `Result`？

   <details><summary>答案</summary>`io::Result<TcpStream>`。接受连接可能失败（比如达到系统文件描述符上限），所以每次都可能是 `Err`。</details>

2. 为什么读取请求时要在空行处停止（`take_while(|l| !l.is_empty())`）？

   <details><summary>答案</summary>HTTP 请求头以空行结束。浏览器发完头就等响应，不会再发数据也不关闭连接，继续 `lines()` 会一直阻塞。</details>

3. `Content-Length` 应该用 `chars().count()` 还是 `len()`？

   <details><summary>答案</summary>`len()`（字节数）。HTTP 按字节计长度，中文每字 3 字节。</details>

4. 为什么 `Job` 要写成 `Box<dyn FnOnce() + Send + 'static>`？三个约束各自的理由？

   <details><summary>答案</summary>`FnOnce`：任务只执行一次，且可能 move 走捕获的变量；`Send`：任务要从提交线程送到 worker 线程；`'static`：不知道线程何时执行完，不能借用局部变量。`Box<dyn ...>`：不同闭包类型不同，要抹平成同一种类型放进 channel。</details>

5. 为什么 worker 里要写 `let job = rx.lock().unwrap().recv().unwrap();` 而不是 `while let Ok(job) = rx.lock().unwrap().recv()`？

   <details><summary>答案</summary>`while let` 的 scrutinee 临时值（`MutexGuard`）活到循环体结束，执行任务期间一直持锁，其它 worker 取不到任务，等于串行。`let` 语句在分号处释放 guard。</details>

6. 为什么 `Worker.thread` 要用 `Option<JoinHandle<()>>`？

   <details><summary>答案</summary>`join(self)` 需要拿走所有权，而 `Drop::drop` 只有 `&mut self`。用 `Option::take()` 可以把 `JoinHandle` 从 `Option` 里取出（原位留下 `None`）。</details>

7. `Drop for ThreadPool` 里为什么必须先 `drop(sender)` 再 `join`？

   <details><summary>答案</summary>worker 阻塞在 `recv()`。只有所有 `Sender` 被丢弃（通道关闭）后 `recv()` 才返回 `Err`，worker 才会退出循环。若先 `join`，worker 永远等不到结束信号，死锁。</details>

8. 为什么线程池能让 4 个 200ms 的慢请求总耗时变成 ≈200ms？

   <details><summary>答案</summary>4 个 worker 线程各领一个任务并行 `sleep`；单线程则是 4×200ms 串行。</details>

9. `r#type` 是什么？什么时候用？

   <details><summary>答案</summary>原始标识符，允许把关键字当作标识符。常见于 FFI/序列化字段（JSON 里的 `type`）、调用旧 edition 库里与新关键字重名的函数（`r#try`）。</details>

10. `#[derive(PartialOrd)]` 对枚举如何比较？

    <details><summary>答案</summary>按变体声明顺序，先声明的更小；同一变体再比较其字段。</details>

## 关键词索引

- `Arc<Mutex<Receiver>>` → 21.2
- `as_bytes` / `write_all` → 21.1
- `assert!`（`new` 里校验）→ 21.2
- `BufReader` / `lines()` → 21.1
- `Box<dyn FnOnce() + Send + 'static>` → 21.2
- `Clone` / `Copy` → 附录 C
- `Content-Length` → 21.1
- `Debug` → 附录 C
- `Default` / `..Default::default()` → 附录 C
- `derive` → 附录 C
- `Drop` → 21.3
- `execute` → 21.2
- `FnOnce` / `Send` / `'static` → 21.2
- `gen`（保留字）→ 附录 A
- `Hash` → 附录 C
- `incoming()` → 21.1
- `JoinHandle::join` → 21.3
- `mpsc::channel` → 21.2
- `Option::take` → 21.3
- `PartialEq` / `Eq` / `PartialOrd` / `Ord` → 附录 C
- `r#`（原始标识符）→ 附录 A
- `rustfix` / `cargo fix` → 附录 D
- `TcpListener` / `TcpStream` → 21.1
- `thread::sleep` → 21.2
- `ThreadPool` / `Worker` → 21.2、21.3
- turbofish `::<>` → 附录 B
- `Worker` → 21.2

## 扩展阅读

- 官方：[第 21 章全文](https://doc.rust-lang.org/book/ch21-00-final-project-a-web-server.html)、[附录](https://doc.rust-lang.org/book/appendix-00.html)、[Rust Reference：Keywords](https://doc.rust-lang.org/reference/keywords.html)、[std::net](https://doc.rust-lang.org/std/net/index.html)
- HTTP 基础：[MDN：HTTP 概述](https://developer.mozilla.org/zh-CN/docs/Web/HTTP/Overview)、[RFC 9110/9112](https://www.rfc-editor.org/rfc/rfc9112)
- 同类实现：[`tiny_http`](https://crates.io/crates/tiny_http)（同步小服务器）、[`axum`](https://crates.io/crates/axum)、[`hyper`](https://crates.io/crates/hyper)、[`rayon`](https://crates.io/crates/rayon)（线程池）、[`crossbeam-channel`](https://crates.io/crates/crossbeam-channel)
- 书籍：*Rust Atomics and Locks*（Mara Bos，免费在线）——讲 `Mutex`/channel/线程池背后的原理
- 后续章节：[ch16-concurrency.md](ch16-concurrency.md)（线程、channel、`Mutex`）、[ch17-async.md](ch17-async.md)（异步版 Web 服务器是更主流的写法）、[ch18-oop.md](ch18-oop.md)（trait 对象）
