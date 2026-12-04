//! # p05_web_server：从零写一个 HTTP 服务器（官方第 21 章）
//!
//! 运行：`cargo run -p lab --bin p05_web_server`
//! 可选参数：`serve [端口]`（默认 7878，只绑定 127.0.0.1，Ctrl-C 结束，可用浏览器访问）。
//!
//! 默认是"自测模式"：服务器和客户端都在本进程里，依次演示三个阶段后自己退出：
//!   阶段 1 单线程：4 个并发请求被 /sleep 串行拖慢（总耗时 ≈ 4×200ms）
//!   阶段 2 线程池 v1：同样 4 个请求并行（总耗时 ≈ 200ms）
//!   阶段 3 优雅关闭：服务器处理完 N 个请求后 drop 线程池，worker 逐个收工
//! 观察：每个阶段打印的"耗时"，以及 worker 的收工顺序。
//!
//! 试着改改：
//! 1. 把 SLEEP_MS 改成 500，观察阶段 1 与阶段 2 的耗时比例。
//! 2. 把阶段 2 的线程池大小从 4 改成 2，耗时会变成约两倍（4 个任务 / 2 个 worker）。
//! 3. 在 pool.rs 的 Drop 里把 `drop(self.sender.take())` 注释掉，程序会卡死（死锁），
//!    亲眼看看"先关通道再 join"为什么重要。
//! 4. 把 pool_v1 的 `Job` 里的 `+ Send` 删掉，编译器报 E0277（`dyn FnOnce()` 不能跨线程发送）。
//! 5. 在 handle_connection 里把 `Content-Length` 头去掉，看客户端读取行为变化。

mod pool;
mod pool_v1;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

const SLEEP_MS: u64 = 200;

// ───────────────────────── HTTP 处理（三个阶段共用） ─────────────────────────

/// 读一个请求、按路由回一个响应。泛型 S 让它可以在测试里用内存缓冲代替真实 socket。
fn handle_connection<S: Read + Write>(mut stream: S) {
    let mut reader = BufReader::new(&mut stream);
    // 请求行形如 "GET /sleep HTTP/1.1"
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
        return;
    }
    // 吃掉剩余的请求头，直到空行 "\r\n"。
    loop {
        let mut header = String::new();
        match reader.read_line(&mut header) {
            Ok(0) | Err(_) => break,
            Ok(_) if header == "\r\n" => break,
            Ok(_) => {}
        }
    }

    let (status, body) = match request_line.trim_end() {
        "GET / HTTP/1.1" => ("200 OK", "<h1>你好，Rust 服务器</h1>".to_string()),
        "GET /sleep HTTP/1.1" => {
            thread::sleep(Duration::from_millis(SLEEP_MS)); // 模拟慢请求
            ("200 OK", "我睡醒了".to_string())
        }
        _ => ("404 NOT FOUND", "<h1>404：没这个页面</h1>".to_string()),
    };
    // HTTP 响应：状态行 \r\n 头 \r\n 空行 \r\n 正文。Content-Length 按"字节"算，不是字符数！
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    // 忽略写失败（客户端提前断开很常见）
    let _ = stream.write_all(response.as_bytes());
}

// ───────────────────────── 客户端（自测用） ─────────────────────────

fn http_get(addr: SocketAddr, path: &str) -> (String, String) {
    let mut stream = TcpStream::connect(addr).unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut raw = String::new();
    // 服务器写完就关连接，所以 read_to_string 能读到 EOF
    stream.read_to_string(&mut raw).unwrap();
    let status = raw.lines().next().unwrap_or("").to_string();
    let body = raw.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    (status, body)
}

/// 并发发 n 个请求，返回总耗时。
fn burst(addr: SocketAddr, path: &'static str, n: usize) -> Duration {
    let start = Instant::now();
    let handles: Vec<_> = (0..n)
        .map(|_| thread::spawn(move || http_get(addr, path)))
        .collect();
    for h in handles {
        let (status, _) = h.join().unwrap();
        assert!(status.contains("200"));
    }
    start.elapsed()
}

// ───────────────────────── 三个阶段 ─────────────────────────

fn bind_loopback(port: u16) -> (TcpListener, SocketAddr) {
    // 只绑定回环地址：局域网里的其他机器连不上。端口 0 = 让系统挑一个空闲端口。
    let listener = TcpListener::bind(("127.0.0.1", port)).unwrap();
    let addr = listener.local_addr().unwrap();
    (listener, addr)
}

fn stage1_single_thread() {
    println!("=== 阶段 1：单线程（官方 21-01）===");
    let (listener, addr) = bind_loopback(0);
    println!("监听 {addr}");
    // 服务器线程：接 N 个连接后退出循环（take 让循环有终点）
    let server = thread::spawn(move || {
        for stream in listener.incoming().take(1 + 1 + 4) {
            handle_connection(stream.unwrap()); // 在当前线程里直接处理 => 串行
        }
    });
    println!("GET /        -> {:?}", http_get(addr, "/"));
    println!("GET /nothing -> {:?}", http_get(addr, "/nothing"));
    let t = burst(addr, "/sleep", 4);
    println!("4 个并发 /sleep 总耗时 {t:?}（≈ 4×{SLEEP_MS}ms：一个接一个）");
    server.join().unwrap();
}

fn stage2_thread_pool() {
    println!("\n=== 阶段 2：线程池 v1（官方 21-02）===");
    let (listener, addr) = bind_loopback(0);
    let server = thread::spawn(move || {
        let pool = pool_v1::ThreadPool::new(4);
        for stream in listener.incoming().take(4) {
            let stream = stream.unwrap();
            pool.execute(move || handle_connection(stream));
        }
        // v1 的 pool 在这里被 drop，但没人等 worker —— 靠客户端等够响应来保证不丢活
    });
    let t = burst(addr, "/sleep", 4);
    println!("4 个并发 /sleep 总耗时 {t:?}（≈ {SLEEP_MS}ms：4 个 worker 同时睡）");
    server.join().unwrap();
}

fn stage3_graceful_shutdown() {
    println!("\n=== 阶段 3：优雅关闭（官方 21-03）===");
    let (listener, addr) = bind_loopback(0);
    let server = thread::spawn(move || {
        let pool = pool::ThreadPool::new(3);
        for stream in listener.incoming().take(5) {
            let stream = stream.unwrap();
            pool.execute(move || handle_connection(stream));
        }
        println!("服务器：不再接受新连接，开始 drop 线程池");
        // pool 在花括号结束时 drop => 关通道 => 逐个 join worker
    });
    let t = burst(addr, "/sleep", 3);
    println!("3 个 /sleep 完成，耗时 {t:?}");
    println!("GET / -> {:?}", http_get(addr, "/"));
    println!("GET /x -> {:?}", http_get(addr, "/x"));
    server.join().unwrap(); // 这里返回，说明所有 worker 都已干净退出
    println!("服务器已完全关闭。");
}

fn stage_serve(port: u16) {
    let (listener, addr) = bind_loopback(port);
    println!("浏览器打开 http://{addr}/ ，Ctrl-C 结束");
    let pool = pool::ThreadPool::new(4);
    for stream in listener.incoming() {
        let stream = stream.unwrap();
        pool.execute(move || handle_connection(stream));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("serve") {
        let port = args.get(2).and_then(|p| p.parse().ok()).unwrap_or(7878);
        stage_serve(port);
        return;
    }
    stage1_single_thread();
    stage2_thread_pool();
    stage3_graceful_shutdown();
}
