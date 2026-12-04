//! # e07 · anyhow 的应用层用法：Context / bail! / ensure! / downcast / 错误链
//!
//! 运行：`cargo run -p lab-ext --bin e07_anyhow_app`
//!
//! 定位：这是“应用程序（binary）里怎么用 anyhow”。库（library）里定义错误类型请看 `e08_thiserror_lib`。
//! 另有作者负责的 `e09_anyhow_thiserror`（第 9 章的主线演示），本文件不重复入门，
//! 只展示日常写应用时最常用的 6 件事。
//!
//! 观察什么：
//! - `anyhow::Result<T>` 等价于 `Result<T, anyhow::Error>`，任何 `std::error::Error` 都能用 `?` 塞进去；
//! - `.context("...")` / `.with_context(|| ...)` 每过一层就“加一句话”，错误像剥洋葱一样展开；
//! - 打印格式有 4 种：`{}`（只最外层）/ `{:#}`（一行链）/ `{:?}`（多行 Caused by 链）/ `{:#?}`（结构体调试）；
//! - `bail!` = 提前 `return Err(anyhow!(...))`；`ensure!` = 断言失败时 bail；
//! - 需要按类型分支时用 `downcast_ref::<MyError>()`；
//! - `Option` 也能 `.context()`，把 None 变成错误。
//!
//! 试着改改：
//! 1. 把 `load_config` 里的 `.with_context(...)` 去掉，对比第 1 步的错误链少了哪一层；
//! 2. 在 `main` 的 `report` 里把 `{:#}` 换成 `{}`，观察只剩最外层一句话；
//! 3. 把第 5 步的 `downcast_ref::<AppError>()` 换成 `downcast_ref::<std::io::Error>()`，
//!    观察何时能取到底层 io 错误（提示：context 包了几层？）；
//! 4. 把 `ensure!` 换成普通 `if` + `return Err(...)`，体会 ensure! 省掉的样板。

use anyhow::{Context, Result, anyhow, bail, ensure};
use std::fs;
use std::path::{Path, PathBuf};

fn step(title: &str) {
    println!("\n── {title} ──");
}

/// 一个“业务错误”：调用方需要按它分支处理（所以不是单纯的字符串）。
/// 这里为了不依赖 thiserror 的 derive，手写 Display 和 Error（e08 里用 thiserror 简化它）。
#[derive(Debug)]
enum AppError {
    NotFound(String),
    Invalid { field: &'static str, reason: String },
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::NotFound(what) => write!(f, "{what} 不存在"),
            AppError::Invalid { field, reason } => write!(f, "字段 {field} 无效: {reason}"),
        }
    }
}

impl std::error::Error for AppError {}

#[derive(Debug)]
struct Config {
    name: String,
    port: u16,
    workers: usize,
}

/// 应用层函数：返回 anyhow::Result，里面随意用 ? 混合各种错误类型。
fn load_config(path: &Path) -> Result<Config> {
    // fs::read_to_string 返回 io::Error；with_context 在“失败时才”构造信息（闭包惰性求值，更省）
    let text = fs::read_to_string(path)
        .with_context(|| format!("读取配置文件 {} 失败", path.display()))?;

    let mut name = None;
    let mut port = None;
    let mut workers = None;
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // Option → Result：None 时报错并附带行号
        let (k, v) = line
            .split_once('=')
            .with_context(|| format!("第 {} 行缺少 '=': {line:?}", i + 1))?;
        match k.trim() {
            "name" => name = Some(v.trim().to_string()),
            // str::parse 的错误是 ParseIntError，? 自动转成 anyhow::Error，再 context 补充含义
            "port" => port = Some(v.trim().parse::<u16>().context("port 不是有效的 u16")?),
            "workers" => workers = Some(v.trim().parse::<usize>().context("workers 不是有效整数")?),
            other => bail!("第 {} 行出现未知配置项 {other:?}", i + 1), // bail!：直接返回错误
        }
    }

    // ok_or_else + anyhow!：把 None 变成自带信息的错误；也可以直接用 context
    let name = name.ok_or_else(|| anyhow!(AppError::NotFound("配置项 name".into())))?;
    let port = port.context("缺少 port")?;
    let workers = workers.unwrap_or(4);

    // ensure!(条件, 格式化信息)：条件为 false 时 return Err(anyhow!(..))
    ensure!(
        port >= 1024,
        "端口 {port} 需要 root 权限，请使用 >= 1024 的端口"
    );
    ensure!(
        (1..=64).contains(&workers),
        "workers 必须在 1..=64，得到 {workers}"
    );

    if name.contains(' ') {
        // 返回自定义类型：之后可以 downcast_ref 回来
        return Err(AppError::Invalid {
            field: "name",
            reason: "不能含空格".into(),
        }
        .into());
    }
    Ok(Config {
        name,
        port,
        workers,
    })
}

/// 更上一层：再包一层 context，错误链越来越长
fn start_server(path: &Path) -> Result<()> {
    let cfg = load_config(path).context("启动服务器失败")?;
    println!(
        "  启动 {} @ :{} ，{} 个 worker",
        cfg.name, cfg.port, cfg.workers
    );
    Ok(())
}

fn temp_dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("rl-e07-{}", std::process::id()));
    fs::create_dir_all(&d).expect("创建临时目录失败");
    d
}

fn write(dir: &Path, name: &str, content: &str) -> PathBuf {
    let p = dir.join(name);
    fs::write(&p, content).expect("写入临时文件失败");
    p
}

fn main() {
    let dir = temp_dir();

    step("1. 成功路径");
    let ok = write(
        &dir,
        "ok.conf",
        "# 注释\nname = demo\nport = 8080\nworkers = 8\n",
    );
    start_server(&ok).expect("应当成功");

    step("2. 文件不存在：io::Error 被 context 层层包裹，四种打印格式对比");
    let e = start_server(&dir.join("missing.conf")).unwrap_err();
    // 文件路径里有进程号，为了输出稳定，把临时目录前缀替换成 <TMP>
    let norm = |s: String| s.replace(&dir.display().to_string(), "<TMP>");
    println!("{{}}   → {}", norm(format!("{e}")));
    println!("{{:#}}  → {}", norm(format!("{e:#}")));
    println!("{{:?}}  →\n{}", norm(format!("{e:?}")));

    step("3. 遍历错误链：chain() / root_cause()");
    for (depth, cause) in e.chain().enumerate() {
        println!("  第 {depth} 层: {}", norm(cause.to_string()));
    }
    println!("  根因: {}", norm(e.root_cause().to_string()));

    step("4. bail! / ensure! / ? 转换：几种典型坏配置");
    let cases = [
        ("bad_syntax.conf", "name = a\nport 8080\n"),
        ("bad_port.conf", "name = a\nport = 99999\n"),
        ("low_port.conf", "name = a\nport = 80\n"),
        ("unknown_key.conf", "name = a\nport = 8080\ncolor = red\n"),
        ("missing_port.conf", "name = a\n"),
        ("bad_workers.conf", "name = a\nport = 8080\nworkers = 0\n"),
    ];
    for (file, content) in cases {
        let p = write(&dir, file, content);
        match start_server(&p) {
            Ok(()) => println!("{file:<18} 居然成功"),
            // {:#} 是最常用的“日志里一行打印整条链”写法
            Err(e) => println!("{file:<18} {e:#}"),
        }
    }

    step("5. 按类型分支：downcast_ref");
    let p = write(&dir, "no_name.conf", "port = 8080\n");
    let e = start_server(&p).unwrap_err();
    // anyhow 的 context 层会让 downcast 也能“穿透”到里面的原始类型
    match e.downcast_ref::<AppError>() {
        Some(AppError::NotFound(what)) => {
            println!("  识别到业务错误 NotFound({what:?}) → 可以给用户友好提示")
        }
        Some(other) => println!("  其它业务错误: {other}"),
        None => println!("  不是业务错误，当作内部错误处理"),
    }
    let p = write(&dir, "space_name.conf", "name = a b\nport = 8080\n");
    let e = start_server(&p).unwrap_err();
    if let Some(AppError::Invalid { field, reason }) = e.downcast_ref::<AppError>() {
        println!("  识别到 Invalid: field={field} reason={reason}");
    }
    // io 错误同样能取到：判断“是不是文件不存在”
    let e = start_server(&dir.join("nope.conf")).unwrap_err();
    if let Some(io) = e.downcast_ref::<std::io::Error>() {
        println!("  io::ErrorKind = {:?}", io.kind());
    }

    step("6. anyhow! 宏：现场造错误；Error::msg；以及 Ok 的类型推导帮手");
    let e1 = anyhow!("纯字符串错误");
    let e2 = anyhow!("带参数: {}-{}", 1, 2);
    let e3 = anyhow::Error::msg("Error::msg 也行");
    println!("{e1} | {e2} | {e3}");
    // 在闭包/async 块里 `Ok(())` 常因推导不出错误类型而报错，anyhow::Ok(()) 帮你固定类型
    let closure = || {
        let _n: i32 = "12".parse()?;
        anyhow::Ok(())
    };
    println!("闭包结果: {:?}", closure());

    step("7. 与 main 配合：返回 anyhow::Result 时，错误以 {:?} 形式打印并退出码为 1");
    println!(
        "  fn main() -> anyhow::Result<()> {{ ... }} 里 Err 会被 Termination 打印成 Error: ...链...，"
    );
    println!("  本演示的 main 不这样做，是为了让整个程序以退出码 0 结束。");
    println!(
        "  常见写法：在 main 里 `if let Err(e) = run() {{ eprintln!(\"{{e:#}}\"); std::process::exit(1); }}`"
    );

    fs::remove_dir_all(&dir).ok(); // 清理临时目录
}
