//! # a17 · 回环 TCP 回声服务器 + 客户端（同一个进程里，自己结束）
//!
//! 运行：`cargo run -p lab-ext --bin a17_echo_tcp`
//!
//! 全程只使用 127.0.0.1（回环地址），端口填 0 让操作系统挑一个空闲端口，不碰外部网络。
//!
//! 观察什么：
//! - [1] `TcpListener::bind("127.0.0.1:0")` 之后用 `local_addr()` 拿到真正的端口；
//! - [2] 服务器的标准骨架：`loop { accept().await -> spawn(处理连接) }`，每个连接一个任务；
//! - [3] 用 `BufReader::lines()` 按行读、`write_all` 写回；读到 EOF（对端关闭）= `read_line` 返回 0 / `next_line` 返回 None；
//! - [4] 三个客户端并发连接：同一个线程上的多个任务互不阻塞；
//! - [5] 字节流版本的回声：`tokio::io::copy(&mut reader, &mut writer)`，一行代码搞定；
//! - [6] 停机：`select!` 里同时等 `accept()` 和关闭信号；关闭后用 JoinSet 等所有连接任务收尾。
//!
//! 试着改改：
//! 1. 把客户端里 `shutdown().await` 去掉，观察服务器那边迟迟看不到 EOF（要靠客户端 drop 才行）；
//! 2. 把 `bind("127.0.0.1:0")` 改成固定端口 `127.0.0.1:7878` 并同时运行两次，观察
//!    `Address already in use (os error 48)`（macOS）；
//! 3. 在服务器的行处理里加 `sleep(Duration::from_secs(1)).await`，对比“串行处理一个连接”和“并发处理”的总耗时；
//! 4. 把 `tokio::spawn(handle_conn(..))` 换成直接 `handle_conn(..).await`，观察服务器变成“一次只服务一个客户端”，
//!    三个客户端并发时第二个会等第一个结束才收到回复（客户端会因为我们设置的超时而失败）；
//! 5. 去掉 `use tokio::io::AsyncWriteExt;`，观察 E0599（`write_all` 来自扩展 trait）。

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::task::JoinSet;
use tokio::time::timeout;

/// 处理一个连接：按行读，回写 "echo: <原文>\n"。返回处理的行数。
async fn handle_conn(stream: TcpStream, peer: SocketAddr) -> usize {
    // into_split：把一个 TcpStream 拆成独立的读半边和写半边（拥有所有权，可以分给不同任务）
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();
    let mut count = 0;
    // next_line 返回 Ok(None) 表示对端关闭了写方向（EOF）
    while let Ok(Some(line)) = lines.next_line().await {
        count += 1;
        let reply = format!("echo: {line}\n");
        if writer.write_all(reply.as_bytes()).await.is_err() {
            break;
        }
    }
    let _ = peer; // 真实程序里在这里打日志：连接来自 peer，处理了 count 行
    count
}

/// 服务器主循环。`shutdown` 变成 true 时停止接收新连接，并等已有连接处理完。
async fn serve(
    listener: TcpListener,
    mut shutdown: watch::Receiver<bool>,
    total_lines: Arc<AtomicUsize>,
) {
    let mut conns = JoinSet::new();
    loop {
        tokio::select! {
            // 取消安全：accept() 被取消不会丢掉连接（连接还留在内核的队列里）
            accepted = listener.accept() => {
                let (stream, peer) = match accepted {
                    Ok(x) => x,
                    Err(e) => {
                        println!("    服务器：accept 出错 {e}");
                        continue;
                    }
                };
                let total_lines = total_lines.clone();
                conns.spawn(async move {
                    let n = handle_conn(stream, peer).await;
                    total_lines.fetch_add(n, Ordering::SeqCst);
                });
            }
            _ = shutdown.wait_for(|s| *s) => {
                println!("    服务器：收到关闭信号，不再接收新连接");
                break;
            }
        }
    }
    // 排空：等已建立的连接处理完（客户端关闭连接后它们自然结束）
    while conns.join_next().await.is_some() {}
    println!("    服务器：所有连接已处理完，退出");
}

/// 客户端：发送若干行，读回对应数量的回复，最后关闭写方向。
async fn client(id: u32, addr: SocketAddr, lines: &[&str]) -> Vec<String> {
    let stream = TcpStream::connect(addr).await.expect("连接失败");
    let (reader, mut writer) = stream.into_split();
    let mut reader = BufReader::new(reader);
    let mut replies = Vec::new();
    for l in lines {
        writer
            .write_all(format!("[客户端{id}] {l}\n").as_bytes())
            .await
            .unwrap();
        let mut buf = String::new();
        // 给读取加超时，防止程序卡死（demo 必须能自己结束）
        let n = timeout(Duration::from_secs(3), reader.read_line(&mut buf))
            .await
            .expect("等待回复超时")
            .unwrap();
        assert!(n > 0, "服务器提前关闭了连接");
        replies.push(buf.trim_end().to_string());
    }
    writer.shutdown().await.unwrap(); // 告诉服务器：我这边没有更多数据了（发 FIN）
    replies
}

#[tokio::main]
async fn main() {
    // ---------- [1] 绑定端口 ----------
    println!("[1] bind(127.0.0.1:0)：让系统分配端口");
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("绑定失败");
    let addr = listener.local_addr().unwrap();
    println!(
        "    端口已分配（具体数字每次不同）：是回环地址 = {}，端口 > 0 = {}",
        addr.ip().is_loopback(),
        addr.port() > 0
    );

    // ---------- [2] 启动服务器 ----------
    println!("[2] 启动服务器任务");
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let total_lines = Arc::new(AtomicUsize::new(0));
    let server = tokio::spawn(serve(listener, shutdown_rx, total_lines.clone()));

    // ---------- [3] 一个客户端 ----------
    println!("[3] 单个客户端：");
    let replies = client(0, addr, &["你好", "hello"]).await;
    for r in &replies {
        println!("    收到：{r}");
    }

    // ---------- [4] 并发三个客户端 ----------
    println!("[4] 三个客户端并发：");
    let (r1, r2, r3) = tokio::join!(
        client(1, addr, &["a", "b", "c"]),
        client(2, addr, &["x", "y"]),
        client(3, addr, &["only one"]),
    );
    // join! 的结果按参数顺序返回，所以输出顺序是稳定的
    for (id, r) in [(1, r1), (2, r2), (3, r3)] {
        println!("    客户端{id} 收到 {} 条：{r:?}", r.len());
    }

    // ---------- [5] 字节流版回声：tokio::io::copy ----------
    println!("[5] 字节流回声：io::copy(reader, writer)");
    let echo_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let echo_addr = echo_listener.local_addr().unwrap();
    let echo_server = tokio::spawn(async move {
        let (mut stream, _) = echo_listener.accept().await.unwrap();
        let (mut r, mut w) = stream.split(); // split：借用版拆分（不能跨任务，但零成本）
        // 读多少写多少，直到 EOF，返回搬运的字节数
        tokio::io::copy(&mut r, &mut w).await.unwrap()
    });
    let mut s = TcpStream::connect(echo_addr).await.unwrap();
    s.write_all(b"raw bytes \x00\x01\x02").await.unwrap();
    let mut buf = [0u8; 13]; // "raw bytes " 共 10 字节 + 3 个控制字节
    s.read_exact(&mut buf).await.unwrap(); // 读满 13 字节为止（read 可能只返回一部分）
    println!("    回显的文本：{:?}", String::from_utf8_lossy(&buf[..9]));
    println!("    后三个字节：{:?}", &buf[10..13]);
    s.shutdown().await.unwrap();
    println!("    服务器一共回显了 {} 字节", echo_server.await.unwrap());

    // ---------- [6] 停机 ----------
    println!("[6] 通知服务器停机");
    shutdown_tx.send(true).unwrap();
    server.await.unwrap();
    println!(
        "    服务器总共处理了 {} 行（2 + 3 + 2 + 1）",
        total_lines.load(Ordering::SeqCst)
    );
    println!("完成。");
}
