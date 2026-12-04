//! # s21_stdin_nonblocking：读 stdin 的几种方式，且默认绝不阻塞
//!
//! 运行（默认，不读真实 stdin）：`cargo run -p lab --bin s21_stdin_nonblocking`
//! 读真实 stdin：
//!   - 管道：`printf 'a b\n1 2\n\nlast' | cargo run -p lab --bin s21_stdin_nonblocking -- --stdin`
//!   - 重定向：`cargo run -p lab --bin s21_stdin_nonblocking -- --stdin < some_file.txt`
//!   - 终端交互（手敲，Ctrl-D 结束）：`cargo run -p lab --bin s21_stdin_nonblocking -- --stdin`
//!
//! 观察：
//!   - 默认模式用 `Cursor`（实现了 `Read`/`BufRead`）代替 stdin，业务函数写成泛型 `impl BufRead` → 测试/演示都不阻塞。
//!   - `IsTerminal`：判断 stdin 是终端（会等人手输入）还是管道/文件。
//!   - EOF 的表现：`read_line` 返回 `Ok(0)`；`lines()` 迭代器结束；`read_to_string` 返回已读到的全部。
//!   - `lines()` 去掉 `\n`/`\r\n`；最后一行没有换行符也会被读到。
//!
//! 试着改改：
//! 1. 把 `fn summarize(input: impl BufRead)` 的参数换成 `&mut Stdin` 具体类型，再尝试传 `Cursor`：E0308。
//!    这就是「面向 trait 编程」让代码可测的原因。
//! 2. 去掉 `--stdin` 判断，直接 `io::stdin().lock()`：不带管道直接运行会卡在终端等输入（Ctrl-D 才结束）。
//! 3. 给输入里加 `\r\n`（`b"a\r\nb\r\n"`）：`lines()` 会去掉 `\r`；`read_line` 则会保留，需要自己 `trim_end()`。
//! 4. 输入一个非 UTF-8 字节（`printf '\xff\n' | ... --stdin`）：`lines()` 返回 `Err(InvalidData)`，不会 panic。
//! 5. 去掉 `if n == 0 { break }`：`read_line` 在 EOF 后永远返回 Ok(0)，循环变成死循环。

use std::io::{self, BufRead, Cursor, IsTerminal, Read};

/// 业务逻辑：统计行数/词数/空行。接受任何 BufRead，所以可以喂 stdin、文件、Cursor。
fn summarize(input: impl BufRead) -> io::Result<(usize, usize, usize)> {
    let (mut lines, mut words, mut blank) = (0, 0, 0);
    for line in input.lines() {
        let line = line?; // 每行都可能因读错/非 UTF-8 失败
        lines += 1;
        if line.trim().is_empty() {
            blank += 1;
        }
        words += line.split_whitespace().count();
    }
    Ok((lines, words, blank))
}

/// 用 read_line 手动循环：展示 EOF = Ok(0)
fn manual_loop(mut input: impl BufRead) -> io::Result<Vec<String>> {
    let mut out = Vec::new();
    let mut buf = String::new();
    loop {
        buf.clear(); // read_line 是追加，不是覆盖！
        let n = input.read_line(&mut buf)?;
        if n == 0 {
            break; // EOF
        }
        out.push(buf.trim_end_matches(['\n', '\r']).to_string());
    }
    Ok(out)
}

fn main() -> io::Result<()> {
    let use_real_stdin = std::env::args().any(|a| a == "--stdin");

    println!("== 0. 环境 ==");
    println!(
        "stdin 是终端？{}（false 表示被管道/重定向了）",
        io::stdin().is_terminal()
    );
    println!(
        "stdout 是终端？{}；stderr 是终端？{}",
        io::stdout().is_terminal(),
        io::stderr().is_terminal()
    );
    println!("是否读真实 stdin：{use_real_stdin}（默认 false，传 --stdin 才读）");

    if use_real_stdin {
        println!("\n== 真实 stdin ==");
        if io::stdin().is_terminal() {
            eprintln!("（stdin 是终端：请输入内容，Ctrl-D 结束）");
        }
        // lock() 一次拿到锁，避免每行重复加锁；StdinLock 实现了 BufRead
        let (l, w, b) = summarize(io::stdin().lock())?;
        println!("行数 = {l}，词数 = {w}，空行 = {b}");
        // 注意：stdin 已被读到 EOF，再读得到空
        let mut rest = String::new();
        let n = io::stdin().read_to_string(&mut rest)?;
        println!("再读一次 read_to_string => {n} 字节");
        return Ok(());
    }

    println!("\n== 1. 用 Cursor 代替 stdin：确定性、不阻塞 ==");
    let fake = "hello world\n\nrust is fun\nlast line without newline";
    let (l, w, b) = summarize(Cursor::new(fake))?;
    println!("行数 = {l}，词数 = {w}，空行 = {b}");

    println!("\n== 2. &[u8] 也实现了 BufRead（比 Cursor 更轻） ==");
    let (l, w, b) = summarize(b"a b c\nd\n".as_slice())?;
    println!("行数 = {l}，词数 = {w}，空行 = {b}");

    println!("\n== 3. read_line 手动循环 + 去掉 \\r\\n ==");
    let got = manual_loop(Cursor::new("one\r\ntwo\nthree"))?;
    println!("{:?}", got);

    println!("\n== 4. EOF 的各种表现 ==");
    let mut empty = Cursor::new("");
    let mut s = String::new();
    println!(
        "空输入 read_line => {:?}, 内容 = {:?}",
        empty.read_line(&mut s)?,
        s
    );
    println!(
        "空输入 lines().count() => {}",
        Cursor::new("").lines().count()
    );
    println!(
        "\"\\n\" 的 lines() => {:?}",
        Cursor::new("\n")
            .lines()
            .map(|l| l.unwrap())
            .collect::<Vec<_>>()
    );
    println!(
        "\"a\\n\" 的 lines() 只有 1 行（末尾换行不产生空行）=> {:?}",
        Cursor::new("a\n")
            .lines()
            .map(|l| l.unwrap())
            .collect::<Vec<_>>()
    );

    println!("\n== 5. 非 UTF-8 输入：lines 返回 Err 而不是 panic ==");
    let bad = Cursor::new(b"ok\n\xff\xfe\nafter\n".to_vec());
    for (i, l) in bad.lines().enumerate() {
        match l {
            Ok(s) => println!("  行 {i}: {s:?}"),
            Err(e) => println!("  行 {i}: 错误 kind = {:?}", e.kind()),
        }
    }
    // 想容错：读成字节再 from_utf8_lossy
    let mut raw = Vec::new();
    Cursor::new(b"ok\n\xff\xfe\nafter\n".to_vec()).read_to_end(&mut raw)?;
    println!("  lossy 一次性读：{:?}", String::from_utf8_lossy(&raw));

    println!("\n== 6. 解析输入里的数字：常见套路 ==");
    let numbers = Cursor::new("3\n10 20 30\nx\n");
    let mut it = numbers.lines();
    let n: usize = it
        .next()
        .unwrap()?
        .trim()
        .parse()
        .map_err(io::Error::other)?;
    let nums: Vec<i64> = it
        .next()
        .unwrap()?
        .split_whitespace()
        .map(|t| t.parse().unwrap())
        .collect();
    println!(
        "n = {n}, nums = {:?}, sum = {}",
        nums,
        nums.iter().sum::<i64>()
    );
    let bad: Result<i64, _> = it.next().unwrap()?.trim().parse::<i64>();
    println!("解析 \"x\" => {:?}", bad.map_err(|e| e.to_string()));

    println!("\n（想读真实 stdin 请加 --stdin，见文件头部说明）");
    Ok(())
}
