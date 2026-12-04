//! # s11_fs_io_tempdir：std::fs + std::io 一次走完（在临时目录里，结束后清理）
//!
//! 运行：`cargo run -p lab --bin s11_fs_io_tempdir`
//! 观察：
//!   - `fs::write/read_to_string`（一行搞定）与 `File` + `BufWriter/BufReader`（流式）的区别。
//!   - `BufRead::lines/read_until/split`，`Read::take/chain`，`Cursor`（内存里的文件），`Seek`。
//!   - `OpenOptions` 追加写，`metadata`，`read_dir`（排序后才打印！），`io::Error` 的 `kind()`。
//!   - 程序结束时临时目录被删除；目录名带进程号，不会与别的运行冲突。
//!
//! 试着改改：
//! 1. 把 `BufWriter::new(file)` 换成直接写 `file`，行为不变但系统调用次数暴增（用 `strace`/`dtruss` 看）。
//! 2. 删掉 `w.flush()?`（BufWriter 的 Drop 会尽力 flush 但吞掉错误）；再试 `std::mem::forget(w)`：文件会是空的！
//! 3. 把 `File::create_new` 改成 `File::create`：第二次运行不再报 AlreadyExists（`create` 会截断旧文件）。
//! 4. 把 `fs::remove_dir(&dir)` 换成对非空目录调用：得到 `ErrorKind::DirectoryNotEmpty`。
//! 5. 把 `let n = file.read(&mut buf)?` 的 buf 改成 `[0u8; 0]`：永远读到 0，看起来像 EOF，实际是缓冲区为空（经典坑）。

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Cursor, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;

fn main() -> io::Result<()> {
    // 唯一目录名：进程号 + 固定前缀。不依赖时间，输出可复现。
    let dir: PathBuf = std::env::temp_dir().join(format!("rl_s11_{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    println!(
        "临时目录已创建（路径因机器而异，不打印）：存在 = {}",
        dir.is_dir()
    );

    println!("\n== 1. 一行搞定：fs::write / fs::read_to_string / fs::read ==");
    let a = dir.join("a.txt");
    fs::write(&a, "第一行\nsecond line\nthird\n")?; // &str / String / &[u8] / Vec<u8> 都行
    let s = fs::read_to_string(&a)?;
    println!("read_to_string => {:?}", s);
    let bytes = fs::read(&a)?;
    println!("read => {} 字节（中文 UTF-8 每字 3 字节）", bytes.len());

    println!("\n== 2. File + BufWriter：流式写，write! / writeln! 都能用 ==");
    let b = dir.join("b.txt");
    {
        // create_new：文件已存在则报 AlreadyExists（防覆盖，比 exists() 再 create 无竞态）
        let file = File::create_new(&b)?;
        let mut w = BufWriter::new(file);
        for i in 1..=3 {
            writeln!(w, "line {i}")?;
        }
        w.write_all(b"raw bytes\n")?;
        w.flush()?; // 显式 flush：能拿到错误；靠 Drop 的话错误会被吞掉
    }
    // 再 create_new 一次，演示错误种类
    match File::create_new(&b) {
        Ok(_) => println!("意外成功"),
        Err(e) => println!("第二次 create_new => kind = {:?}", e.kind()),
    }

    println!("\n== 3. BufReader + BufRead：lines / read_line / read_until / split ==");
    let f = File::open(&b)?;
    let mut r = BufReader::new(f);
    let mut first = String::new();
    let n = r.read_line(&mut first)?; // 返回读了多少字节；0 表示 EOF；保留末尾 '\n'
    println!("read_line => n={n}, {:?}", first);
    for (i, line) in r.lines().enumerate() {
        // lines() 去掉 \n（和 \r\n），每项是 io::Result<String>
        println!("  lines[{i}] = {:?}", line?);
    }

    println!("\n== 4. OpenOptions 追加写 + metadata ==");
    let mut f = OpenOptions::new().append(true).open(&a)?;
    f.write_all("追加一行\n".as_bytes())?;
    f.sync_all()?; // 真正落盘（fsync）；普通程序通常不需要
    let md = fs::metadata(&a)?;
    println!(
        "a.txt: len = {}, is_file = {}, is_dir = {}, readonly = {}",
        md.len(),
        md.is_file(),
        md.is_dir(),
        md.permissions().readonly()
    );

    println!("\n== 5. read_dir：顺序不保证，先收集再排序 ==");
    let mut names: Vec<String> = fs::read_dir(&dir)?
        .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect::<io::Result<_>>()?;
    names.sort();
    println!("目录项 = {:?}", names);

    println!("\n== 6. Cursor：把 Vec<u8>/&[u8] 当文件用（测试 IO 代码的利器） ==");
    let mut cur = Cursor::new(Vec::new());
    cur.write_all(b"hello, cursor!")?;
    println!("写完后 position = {}", cur.position());
    cur.seek(SeekFrom::Start(7))?;
    let mut word = String::new();
    cur.read_to_string(&mut word)?;
    println!("seek(7) 后读到 {:?}", word);
    cur.seek(SeekFrom::End(-7))?;
    let mut buf = [0u8; 3];
    cur.read_exact(&mut buf)?; // 读满 3 字节，不足则 UnexpectedEof
    println!(
        "End(-7) 读 3 字节 = {:?}",
        std::str::from_utf8(&buf).unwrap()
    );
    let err = cur.read_exact(&mut [0u8; 100]).unwrap_err();
    println!("read_exact 读不满 => kind = {:?}", err.kind());

    println!("\n== 7. Read::take / chain，BufRead::read_until / split ==");
    let mut limited = Cursor::new("abcdefghij").take(4); // 最多读 4 字节
    let mut s = String::new();
    limited.read_to_string(&mut s)?;
    println!("take(4) => {:?}", s);
    let mut chained = Cursor::new("AB").chain(Cursor::new("CD"));
    let mut s = String::new();
    chained.read_to_string(&mut s)?;
    println!("chain   => {:?}", s);
    let mut c = Cursor::new("k1=v1;k2=v2;k3");
    let mut piece = Vec::new();
    let n = c.read_until(b';', &mut piece)?; // 含分隔符
    println!(
        "read_until(';') => n={n}, {:?}",
        String::from_utf8_lossy(&piece)
    );
    let rest: Vec<String> = c
        .split(b';') // 不含分隔符，每项 io::Result<Vec<u8>>
        .map(|p| String::from_utf8(p.unwrap()).unwrap())
        .collect();
    println!("split(';') 剩余 => {:?}", rest);

    println!("\n== 8. io::copy / sink / empty / repeat ==");
    let mut src = Cursor::new("copy me");
    let mut dst = Vec::new();
    let n = io::copy(&mut src, &mut dst)?;
    println!("io::copy => {n} 字节, {:?}", String::from_utf8_lossy(&dst));
    let n = io::copy(&mut io::repeat(b'z').take(5), &mut io::sink())?; // sink 丢弃一切
    println!("repeat('z').take(5) -> sink => {n} 字节");
    let n = io::copy(&mut io::empty(), &mut io::sink())?;
    println!("empty() 读不到任何东西 => {n}");

    println!("\n== 9. 错误：NotFound / io::Error::new / other / 转换 ==");
    let e = File::open(dir.join("nope.txt")).unwrap_err();
    println!("kind = {:?}", e.kind());
    println!("raw_os_error = {:?}", e.raw_os_error()); // Some(2) = ENOENT (unix)
    let custom = io::Error::new(io::ErrorKind::InvalidData, "自定义的坏数据");
    println!("custom: kind = {:?}, 显示 = {}", custom.kind(), custom);
    let other = io::Error::other("随便什么错误"); // 1.74+ 的便捷写法
    println!("other: kind = {:?}", other.kind());

    println!("\n== 10. 清理：remove_file / remove_dir / remove_dir_all ==");
    fs::remove_file(&a)?;
    println!(
        "remove_dir（非空目录）=> {:?}",
        fs::remove_dir(&dir).unwrap_err().kind()
    );
    fs::remove_dir_all(&dir)?;
    println!("目录是否还在？{}", dir.exists());
    Ok(())
}
