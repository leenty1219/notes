//! # c21_tcp_basics：TcpListener / TcpStream 最小闭环（官方 21-01 "Listening to the TCP Connection"）
//!
//! 运行：`cargo run -p lab --bin c21_tcp_basics`
//! 观察：服务器与客户端在同一进程的两个线程里通话；端口 0 让系统分配空闲端口；
//!       服务器收到的是"原始字节"，不是字符串；`read` 一次读到多少是不保证的。
//!
//! 试着改改：
//! 1. 把 `bind(("127.0.0.1", 0))` 改成固定端口 7878，连续运行两次（第二次可能 AddrInUse，取决于系统 TIME_WAIT）。
//! 2. 把客户端的 `write_all` 删掉，看服务器的 `read` 返回 0（对端关闭 = EOF）。
//! 3. 把服务器里的 `String::from_utf8(...)` 换成 `.unwrap()` 后让客户端发 `[0xff, 0xfe]`，观察 panic。
//! 4. 把 `use std::io::Write` 删掉：编译错误 E0599（`write_all` 来自 Write trait，必须引入）。

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn main() {
    // 1. 绑定：只监听回环地址，局域网不可达。
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = listener.local_addr().unwrap();
    println!("[步骤 1] 服务器监听在 {addr}");

    let server = thread::spawn(move || {
        // incoming() 是一个"无限"迭代器：每个元素是一次连接尝试（Result<TcpStream>）。
        let (mut stream, peer) = listener.accept().unwrap();
        println!("[步骤 3] 服务器接受了来自 {peer} 的连接");
        let mut buf = [0u8; 1024];
        let n = stream.read(&mut buf).unwrap(); // 一次最多读 1024 字节
        println!(
            "[步骤 4] 服务器读到 {n} 字节: {:?}",
            String::from_utf8_lossy(&buf[..n])
        );
        stream.write_all(b"pong").unwrap();
        // stream 离开作用域 => 连接关闭
    });

    let mut client = TcpStream::connect(addr).unwrap();
    println!("[步骤 2] 客户端已连上");
    client.write_all(b"ping").unwrap();
    let mut reply = String::new();
    client.read_to_string(&mut reply).unwrap(); // 读到服务器关闭连接为止
    println!("[步骤 5] 客户端收到回复: {reply}");

    server.join().unwrap();
    println!("[完成] 两个线程都已退出，程序自然结束");
}
