//! # a17 · tokio::fs：异步读写文件（全部在系统临时目录里）
//!
//! 运行：`cargo run -p lab-ext --bin a17_fs`
//!
//! 先说一个很多人不知道的事实：**操作系统对普通文件没有真正的异步接口**（至少跨平台没有）。
//! `tokio::fs` 的每个操作内部其实是 `spawn_blocking`：把同步的 `std::fs` 调用丢给阻塞线程池，
//! 再把结果送回来。所以：
//! - 它不会卡住 async 工作线程（比直接在 async 里调 `std::fs` 好）；
//! - 但每次调用都有一次线程切换的开销：读很多小文件时，往往不如“一次 `spawn_blocking` 里做完整批”更快；
//! - 真正的异步文件 IO（io_uring）是另一个生态：`tokio-uring`、`monoio`、`glommio`。
//!
//! 观察什么：
//! - [1] `fs::write` / `fs::read_to_string` / `fs::read` 一行搞定小文件；
//! - [2] `File::create` + `AsyncWriteExt::write_all`，别忘了 `flush().await`；
//! - [3] `BufReader::new(File).lines()` 逐行读大文件，内存占用恒定；
//! - [4] 目录：`create_dir_all`、`read_dir`（异步遍历，`next_entry().await`）、`metadata`、`remove_file`；
//! - [5] 并发读多个文件：`JoinSet` / `join_all`；
//! - [6] 错误：文件不存在得到 `io::ErrorKind::NotFound`；
//! - 所有文件都在 `std::env::temp_dir()/rust-learn-a17-fs-<进程号>` 下，程序结束前清理干净。
//!
//! 试着改改：
//! 1. 去掉 [2] 里的 `flush().await`，再用 `File::open` 读：有时会读到不完整的内容
//!    （tokio 的 File 内部有缓冲 + 后台写，drop 不保证写完）；
//! 2. 把 `BufReader::new(file).lines()` 换成 `fs::read_to_string(..).lines()`，思考大文件时内存的区别；
//! 3. 把 [6] 里的路径改成一个存在的目录，观察读目录时的错误类型（`IsADirectory` 等）；
//! 4. 去掉 `use tokio::io::AsyncWriteExt;`，观察 `write_all` 方法找不到（E0599）；
//! 5. 在 [5] 里把 `JoinSet` 换成串行 for 循环，对比代码形状（耗时差别在小文件上几乎看不出来）。

use std::io::ErrorKind;
use std::path::PathBuf;
use tokio::fs::{self, File};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncSeekExt, AsyncWriteExt, BufReader};
use tokio::task::JoinSet;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("rust-learn-a17-fs-{}", std::process::id()));
    fs::create_dir_all(&dir).await?; // 相当于 mkdir -p
    println!("[0] 工作目录已创建在系统临时目录下（路径含进程号，每次不同）");

    // ---------- [1] 小文件：一行搞定 ----------
    println!("[1] fs::write / read_to_string / read");
    let p = dir.join("hello.txt");
    fs::write(&p, "你好，tokio::fs\n第二行\n").await?;
    let text = fs::read_to_string(&p).await?;
    println!("    读回：{:?}", text);
    let bytes = fs::read(&p).await?;
    println!("    字节数：{}", bytes.len());

    // ---------- [2] File + write_all ----------
    println!("[2] File::create + write_all + flush");
    let p2 = dir.join("lines.txt");
    let mut f = File::create(&p2).await?;
    for i in 1..=5 {
        f.write_all(format!("第 {i} 行\n").as_bytes()).await?;
    }
    f.flush().await?; // tokio::fs::File 的写入是“交给后台线程”的，flush 保证都已写完
    drop(f);
    // 追加模式
    let mut f = fs::OpenOptions::new().append(true).open(&p2).await?;
    f.write_all("追加的一行\n".as_bytes()).await?;
    f.flush().await?;
    drop(f);

    // ---------- [3] 逐行读 ----------
    println!("[3] BufReader + lines()：一次只在内存里放一行");
    let f = File::open(&p2).await?;
    let mut lines = BufReader::new(f).lines();
    let mut n = 0;
    while let Some(line) = lines.next_line().await? {
        n += 1;
        println!("    #{n}: {line}");
    }

    // seek + read_exact：随机读
    let mut f = File::open(&p2).await?;
    f.seek(std::io::SeekFrom::Start(0)).await?;
    let mut head = [0u8; 3];
    f.read_exact(&mut head).await?; // “第”字在 UTF-8 里占 3 字节
    println!("    文件头 3 字节解码：{}", String::from_utf8_lossy(&head));

    // ---------- [4] 目录与元数据 ----------
    println!("[4] 目录遍历与元数据");
    fs::create_dir_all(dir.join("sub/deep")).await?;
    fs::write(dir.join("sub/a.log"), "A").await?;
    let mut rd = fs::read_dir(&dir).await?;
    let mut names = Vec::new();
    while let Some(entry) = rd.next_entry().await? {
        let ft = entry.file_type().await?;
        names.push(format!(
            "{}{}",
            entry.file_name().to_string_lossy(),
            if ft.is_dir() { "/" } else { "" }
        ));
    }
    names.sort(); // read_dir 的顺序由文件系统决定，排序后输出才稳定
    println!("    目录内容：{names:?}");
    let md = fs::metadata(&p).await?;
    println!(
        "    hello.txt：is_file = {}，len = {}",
        md.is_file(),
        md.len()
    );
    fs::rename(&p, dir.join("hello-renamed.txt")).await?;
    println!("    重命名后原路径存在吗？{}", fs::try_exists(&p).await?);
    fs::copy(dir.join("hello-renamed.txt"), dir.join("copy.txt")).await?;

    // ---------- [5] 并发读多个文件 ----------
    println!("[5] 并发读 5 个文件");
    for i in 0..5 {
        fs::write(dir.join(format!("f{i}.dat")), "x".repeat(i * 10)).await?;
    }
    let mut set = JoinSet::new();
    for i in 0..5 {
        let path = dir.join(format!("f{i}.dat"));
        set.spawn(async move {
            let s = fs::read_to_string(&path).await?;
            Ok::<_, std::io::Error>((i, s.len()))
        });
    }
    let mut sizes = Vec::new();
    while let Some(res) = set.join_next().await {
        sizes.push(res.expect("任务不应 panic")?); // 外层 ? 处理 IO 错误
    }
    sizes.sort();
    println!("    (序号, 长度)：{sizes:?}");

    // ---------- [6] 错误 ----------
    println!("[6] 错误：不存在的文件");
    match fs::read_to_string(dir.join("不存在.txt")).await {
        Err(e) if e.kind() == ErrorKind::NotFound => println!("    NotFound：{e}"),
        other => println!("    意外：{other:?}"),
    }

    // ---------- 清理 ----------
    fs::remove_dir_all(&dir).await?;
    println!("清理完毕，目录是否还在：{}", fs::try_exists(&dir).await?);
    Ok(())
}
