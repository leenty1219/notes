//! # e19 · bytes：零拷贝的字节缓冲（网络编程的基础砖）
//!
//! 运行：`cargo run -p lab-ext --bin e19_bytes`
//!
//! 观察什么：
//! - `Bytes` 是“不可变、引用计数、可廉价切片”的字节块：`clone()` 和 `slice()` 都**不拷贝数据**，
//!   只是增减引用计数、调整起止位置（类似 Swift 的 `Data` 切片，但保证零拷贝）；
//! - `BytesMut` 是可写缓冲，写完 `freeze()` 变成 `Bytes`；`split_to` / `split_off` 切分时同样不拷贝；
//! - `Buf` / `BufMut` 两个 trait 提供“游标式”读写：`get_u32()` / `put_u16()` 读写后自动前进，
//!   并且有大端（默认，网络字节序）/ 小端（`_le`）两套；
//! - 典型用法：协议解析（长度前缀帧）、tokio 的 `AsyncRead` 缓冲；
//!   hyper / tonic / axum 内部都以 `Bytes` 作为请求体的基本类型。
//!
//! 试着改改：
//! 1. 把 `put_u32(len)` 改成 `put_u32_le(len)`，对应的读也要改成 `get_u32_le()`，不改则解析出巨大长度或失败；
//! 2. 在第 3 步第一个 `get_u16()` 之前先 `r.advance(1)`，观察读出的数完全错位；
//! 3. 把 `Bytes::copy_from_slice` 换成 `Bytes::from_static(b"...")`，对比它不分配堆内存（`as_ptr` 指向只读段）；
//! 4. 在 `try_decode` 里去掉 `src.len() < 4 + len` 的检查，喂入半个包，观察 panic：
//!    `buffer underflow`（`Buf::get_*` 在数据不足时会 panic，不是返回 Result）。

use bytes::{Buf, BufMut, Bytes, BytesMut};

fn step(title: &str) {
    println!("\n── {title} ──");
}

/// 一个最简单的“长度前缀帧”协议：
///   [u32 大端: 正文长度][正文 UTF-8 字节]
/// 解码函数设计成“数据不够就返回 None，不消耗任何字节”，这是流式协议解码的标准形态：
/// TCP 会把一个包拆成几段、也会把几个包粘在一起，所以必须能处理半包和粘包。
fn try_decode(src: &mut BytesMut) -> Option<String> {
    if src.len() < 4 {
        return None; // 连长度都没读全
    }
    // 先“偷看”长度而不推进游标：用索引，不要用 get_u32（它会消耗）
    let len = u32::from_be_bytes([src[0], src[1], src[2], src[3]]) as usize;
    if src.len() < 4 + len {
        return None; // 正文还没到齐
    }
    src.advance(4); // 丢掉长度头
    let body = src.split_to(len); // 切出正文：零拷贝，src 里剩下的是后续数据
    Some(String::from_utf8_lossy(&body).into_owned())
}

fn encode(msg: &str, dst: &mut BytesMut) {
    dst.reserve(4 + msg.len()); // 一次性预留，避免多次扩容
    dst.put_u32(msg.len() as u32); // put_u32 = 大端
    dst.put_slice(msg.as_bytes());
}

fn main() {
    step("1. Bytes：clone / slice 都是零拷贝");
    let a = Bytes::from(vec![1u8, 2, 3, 4, 5, 6, 7, 8]);
    let b = a.clone(); // 只增加引用计数
    let mid = a.slice(2..6); // 只是起止位置不同，指向同一块内存
    println!("a   = {a:?}");
    println!("mid = {mid:?}");
    println!("a 与 b 指向同一块内存? {}", a.as_ptr() == b.as_ptr());
    println!(
        "mid 的地址 = a 的地址 + 2? {}",
        mid.as_ptr() == unsafe { a.as_ptr().add(2) }
    );
    drop(a); // a 释放了，但 b/mid 仍然有效：引用计数还没归零
    println!("a 释放后 mid 仍可用: {:?}", &mid[..]);

    step("2. 静态字节：from_static 没有堆分配");
    let s = Bytes::from_static(b"hello");
    println!("{s:?}，长度 {}，是否空 {}", s.len(), s.is_empty());
    let copied = Bytes::copy_from_slice(&s); // 想拥有数据副本时才用
    println!(
        "copy_from_slice 得到独立副本，地址不同? {}",
        copied.as_ptr() != s.as_ptr()
    );

    step("3. BufMut 写 / Buf 读：带游标的大端读写");
    let mut w = BytesMut::new();
    w.put_u8(0xAB);
    w.put_u16(0x1234); // 大端：12 34
    w.put_u32_le(0x1234_5678); // 小端：78 56 34 12
    w.put_slice(b"ok");
    w.put_i16(-2);
    w.put_f32(1.5);
    println!("写入后的字节: {:02x?}", &w[..]);
    let mut r = w.freeze(); // 冻结为 Bytes（不拷贝）
    println!("u8   = 0x{:02x}", r.get_u8());
    println!("u16  = 0x{:04x}", r.get_u16());
    println!("u32le= 0x{:08x}", r.get_u32_le());
    let mut two = [0u8; 2];
    r.copy_to_slice(&mut two);
    println!("字节 = {:?}", std::str::from_utf8(&two).unwrap());
    println!("i16  = {}", r.get_i16());
    println!("f32  = {}", r.get_f32());
    println!(
        "剩余 {} 字节，has_remaining = {}",
        r.remaining(),
        r.has_remaining()
    );

    step("4. BytesMut：split_to / split_off / advance 都不拷贝");
    let mut m = BytesMut::from(&b"HEADER:payload-data"[..]);
    let header = m.split_to(7).freeze(); // m 里剩下 payload-data
    println!(
        "header = {:?}  剩余 = {:?}",
        std::str::from_utf8(&header).unwrap(),
        std::str::from_utf8(&m).unwrap()
    );
    let tail = m.split_off(7); // m = payload，tail = -data
    println!(
        "m = {:?}  tail = {:?}",
        std::str::from_utf8(&m).unwrap(),
        std::str::from_utf8(&tail).unwrap()
    );
    m.extend_from_slice(b"!!");
    println!("追加后 m = {:?}", std::str::from_utf8(&m).unwrap());
    println!(
        "len = {}  capacity ≥ len? {}",
        m.len(),
        m.capacity() >= m.len()
    );

    step("5. 实战：长度前缀帧 编码 → 粘包/半包 → 解码");
    let mut wire = BytesMut::new();
    for msg in ["你好", "world", "第三条消息"] {
        encode(msg, &mut wire);
    }
    println!("编码后总字节数: {}", wire.len());
    // 模拟网络：数据分三段到达，边界落在帧的中间
    let all = wire.freeze();
    let chunks = [all.slice(0..5), all.slice(5..17), all.slice(17..)];
    let mut buf = BytesMut::new();
    for (i, chunk) in chunks.iter().enumerate() {
        buf.extend_from_slice(chunk); // 新到达的数据追加到缓冲末尾
        println!(
            "第 {} 段到达（{} 字节），缓冲现有 {} 字节",
            i + 1,
            chunk.len(),
            buf.len()
        );
        // 一段数据里可能解出 0 个、1 个、多个帧，循环到解不出为止
        while let Some(msg) = try_decode(&mut buf) {
            println!("   → 解出一帧: {msg:?}");
        }
    }
    println!("全部处理完，缓冲剩余 {} 字节（应为 0）", buf.len());

    step("6. 引用计数的好处：把同一块数据发给多个“消费者”不用复制");
    let payload = Bytes::from(vec![0u8; 1024 * 1024]); // 1 MiB
    let handles: Vec<_> = (0..4)
        .map(|i| {
            let p = payload.clone(); // O(1)
            std::thread::spawn(move || p.len() + i) // Bytes 是 Send + Sync
        })
        .collect();
    let total: usize = handles.into_iter().map(|h| h.join().unwrap()).sum();
    println!("4 个线程共享 1 MiB 数据，没有复制: 总和 {total}");

    step("7. 与标准库互转");
    let v: Vec<u8> = Bytes::from_static(b"abc").to_vec(); // 拷贝成 Vec
    let b2: Bytes = Bytes::from(v); // Vec 转 Bytes：接管所有权，不拷贝
    let s2: Bytes = Bytes::from("字符串也行"); // &'static str / String 都能 From
    println!(
        "{b2:?} | {s2:?}（字符串转 Bytes 共 {} 字节：中文每字 3 字节）",
        s2.len()
    );
    println!(
        "Bytes 实现了 Deref<Target=[u8]>，所有切片方法直接可用: starts_with(b\"ab\") = {}",
        b2.starts_with(b"ab")
    );
}
