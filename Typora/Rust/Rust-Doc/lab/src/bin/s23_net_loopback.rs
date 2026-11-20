//! # s23_net_loopback：std::net 回环演示（只连 127.0.0.1，自动结束）
//!
//! 运行：`cargo run -p lab --bin s23_net_loopback`
//! 观察：
//!   - `IpAddr/Ipv4Addr/SocketAddr` 的解析与属性（纯计算，不联网）。
//!   - `TcpListener::bind("127.0.0.1:0")`：端口 0 = 让系统挑空闲端口，再用 `local_addr()` 问出来。
//!   - 服务线程做「按行回显（转大写）」，客户端发三行后 `shutdown(Write)` 表示发完；服务器读到 EOF 退出。
//!   - `UdpSocket`：无连接，`send_to/recv_from`。
//!   - 超时：`set_read_timeout`，超时返回 `WouldBlock`/`TimedOut`（平台不同，两个都要认）。
//!   - 端口号每次不同，所以不打印具体端口。
//!
//! 试着改改：
//! 1. 把 `bind("127.0.0.1:0")` 改成固定端口 `:7878` 并同时开两份程序：第二份得到 `AddrInUse`。
//! 2. 注释掉客户端的 `shutdown(Shutdown::Write)`：服务线程的 `lines()` 等不到 EOF，程序卡住（用 Ctrl-C 结束）——
//!    TCP 是字节流，没有「消息边界」，必须自己约定结束方式（换行、长度前缀、关闭写端…）。
//! 3. 把客户端连接的地址改成一个没人监听的端口（如先 bind 再 drop 取得端口）：`connect` 返回 `ConnectionRefused`。
//! 4. 把 `set_read_timeout(Some(50ms))` 改成 `None`，并且不发数据：`recv_from` 永远阻塞。

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{
    IpAddr, Ipv4Addr, Ipv6Addr, Shutdown, SocketAddr, SocketAddrV4, TcpListener, TcpStream,
    ToSocketAddrs, UdpSocket,
};
use std::thread;
use std::time::Duration;

fn main() -> io::Result<()> {
    println!("== 1. 地址类型：纯数据，不联网 ==");
    let ip: Ipv4Addr = "192.168.1.10".parse().unwrap();
    println!(
        "{ip}: octets = {:?}，is_private = {}，is_loopback = {}",
        ip.octets(),
        ip.is_private(),
        ip.is_loopback()
    );
    println!(
        "Ipv4Addr::LOCALHOST = {}；UNSPECIFIED = {}；BROADCAST = {}",
        Ipv4Addr::LOCALHOST,
        Ipv4Addr::UNSPECIFIED,
        Ipv4Addr::BROADCAST
    );
    println!(
        "Ipv4Addr::new(10,0,0,1).is_private() = {}；224.0.0.1 is_multicast = {}",
        Ipv4Addr::new(10, 0, 0, 1).is_private(),
        Ipv4Addr::new(224, 0, 0, 1).is_multicast()
    );
    println!(
        "u32::from(ip) = {}；Ipv4Addr::from(0x7f000001) = {}",
        u32::from(ip),
        Ipv4Addr::from(0x7f00_0001u32)
    );
    let v6: Ipv6Addr = "::1".parse().unwrap();
    println!(
        "{v6} is_loopback = {}；IpAddr 枚举：{:?}",
        v6.is_loopback(),
        IpAddr::from(ip)
    );
    let sa: SocketAddr = "127.0.0.1:8080".parse().unwrap();
    println!(
        "{sa}: ip = {}, port = {}, is_ipv4 = {}",
        sa.ip(),
        sa.port(),
        sa.is_ipv4()
    );
    println!(
        "SocketAddrV4::new(..) = {}；带 IPv6 的写法 [::1]:80 = {:?}",
        SocketAddrV4::new(Ipv4Addr::LOCALHOST, 9),
        "[::1]:80".parse::<SocketAddr>()
    );
    println!(
        "解析失败：{:?}",
        "999.1.1.1".parse::<Ipv4Addr>().map_err(|e| e.to_string())
    );
    println!(
        "缺端口：{:?}",
        "127.0.0.1".parse::<SocketAddr>().map_err(|e| e.to_string())
    );
    // ToSocketAddrs：bind/connect 接受的「地址」trait：(&str, u16)、&str "host:port"、SocketAddr、Vec 等
    let resolved: Vec<SocketAddr> = ("127.0.0.1", 80).to_socket_addrs()?.collect(); // 字面 IP 不触发 DNS
    println!("(\"127.0.0.1\", 80).to_socket_addrs() = {:?}", resolved);

    println!("\n== 2. TCP：回显服务器（大写） ==");
    let listener = TcpListener::bind("127.0.0.1:0")?; // 端口 0 → 系统分配
    let addr = listener.local_addr()?;
    println!(
        "监听成功；是回环地址？{}；端口 != 0 ? {}",
        addr.ip().is_loopback(),
        addr.port() != 0
    );
    let server = thread::spawn(move || -> io::Result<usize> {
        let (stream, peer) = listener.accept()?; // 阻塞到客户端连上
        println!("[服务端] 有人连上，对端是回环？{}", peer.ip().is_loopback());
        let mut writer = stream.try_clone()?; // 同一个 socket 的第二个句柄：一个读一个写
        let reader = BufReader::new(stream);
        let mut n = 0;
        for line in reader.lines() {
            // 对端 shutdown(Write) 后读到 EOF，lines 结束
            let line = line?;
            writeln!(writer, "{}", line.to_uppercase())?;
            n += 1;
        }
        println!("[服务端] 读到 EOF，共处理 {n} 行");
        Ok(n)
    });

    let mut client = TcpStream::connect(addr)?;
    client.set_nodelay(true)?; // 关 Nagle：小包立刻发
    client.write_all(b"hello\nrust\nloopback\n")?;
    client.shutdown(Shutdown::Write)?; // 半关闭：告诉对端「我发完了」，但我还能读
    let mut reply = String::new();
    client.read_to_string(&mut reply)?; // 一直读到服务端关闭
    println!("[客户端] 收到：{:?}", reply);
    let handled = server.join().unwrap()?;
    println!("服务线程处理了 {handled} 行");

    println!("\n== 3. 连接被拒 ==");
    let dead_port = {
        let l = TcpListener::bind("127.0.0.1:0")?;
        l.local_addr()?.port()
    }; // l 在这里 drop，端口随即无人监听
    match TcpStream::connect(("127.0.0.1", dead_port)) {
        Ok(_) => println!("居然连上了（端口被别的进程复用？）"),
        Err(e) => println!("connect 失败：kind = {:?}", e.kind()),
    }
    let t = TcpStream::connect_timeout(
        &SocketAddr::from((Ipv4Addr::LOCALHOST, dead_port)),
        Duration::from_millis(200),
    );
    println!("connect_timeout 同样失败：{}", t.is_err());

    println!("\n== 4. 非阻塞 accept 与读超时 ==");
    let l = TcpListener::bind("127.0.0.1:0")?;
    l.set_nonblocking(true)?;
    match l.accept() {
        Ok(_) => println!("意外有连接"),
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
            println!("accept 立即返回 WouldBlock：现在没有等待中的连接")
        }
        Err(e) => return Err(e),
    }
    let l2 = TcpListener::bind("127.0.0.1:0")?;
    let a2 = l2.local_addr()?;
    let _quiet = TcpStream::connect(a2)?; // 连上但不发数据
    let (mut s, _) = l2.accept()?;
    s.set_read_timeout(Some(Duration::from_millis(50)))?;
    let mut b = [0u8; 8];
    match s.read(&mut b) {
        Ok(n) => println!("读到 {n}"),
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
            ) =>
        {
            println!("读超时：kind 是 WouldBlock 或 TimedOut（unix 上是 WouldBlock）")
        }
        Err(e) => return Err(e),
    }

    println!("\n== 5. UDP：无连接 ==");
    let a = UdpSocket::bind("127.0.0.1:0")?;
    let b = UdpSocket::bind("127.0.0.1:0")?;
    b.set_read_timeout(Some(Duration::from_millis(500)))?; // 兜底：保证不会永远卡住
    a.send_to(b"ping", b.local_addr()?)?;
    let mut buf = [0u8; 16];
    let (n, from) = b.recv_from(&mut buf)?;
    println!(
        "b 收到 {:?}，来自 a？{}",
        std::str::from_utf8(&buf[..n]).unwrap(),
        from == a.local_addr()?
    );
    b.send_to(b"pong", from)?;
    a.set_read_timeout(Some(Duration::from_millis(500)))?;
    let (n, _) = a.recv_from(&mut buf)?;
    println!("a 收到 {:?}", std::str::from_utf8(&buf[..n]).unwrap());
    // connect 后可用 send/recv，且内核会过滤别的来源
    a.connect(b.local_addr()?)?;
    a.send(b"connected")?;
    let (n, _) = b.recv_from(&mut buf)?;
    println!(
        "connect 之后 send：{:?}",
        std::str::from_utf8(&buf[..n]).unwrap()
    );
    Ok(())
}
