//! 错误处理惯例: 每个模块一个 error enum、`Display` + `Error::source()`、`From` + `?`、
//! `Box<dyn Error + Send + Sync>`、downcast、错误链打印、`ExitCode`。
//!
//! 运行: `cargo run -p lab --bin i16_error_enums`
//!
//! 观察输出:
//! - `== 1 ==`: 读配置文件: IO 错误、解析错误、校验错误三种来源，被 `?` 自动转换成同一个 `ConfigError`。
//! - `== 2 ==`: 打印错误链 (`source()` 一路追到根因)，以及 `Display` 只写"这一层"的惯例。
//! - `== 3 ==`: `Box<dyn Error + Send + Sync>`: 应用层偷懒写法，`?` 能吞下任何错误，`"msg".into()` 造错误。
//! - `== 4 ==`: `downcast_ref` 把 trait 对象还原成具体错误，按类型分流。
//! - `== 5 ==`: 错误上下文 (`map_err` 加一层)，以及 `Result<(), String>` 为什么不好。
//! - `== 6 ==`: `main` 返回 `ExitCode`: 自己控制退出码并打印友好信息。
//!
//! 本程序会在系统临时目录建一个唯一子目录并在结束时清理。
//!
//! 试着改改:
//! 1. 删掉 `impl From<ParseIntError> for ConfigError`: `parse_port` 里的 `?` 报 E0277
//!    `?` couldn't convert the error to `ConfigError` (the trait `From<ParseIntError>` is not implemented)。
//! 2. 把 `ConfigError::source` 里 `Parse` 分支改成返回 `None`: "caused by" 链少一层，
//!    错误根因丢失，这是最常见的"吞掉 source"的 bug。
//! 3. 在 `section_dyn` 的函数签名里把 `Box<dyn Error + Send + Sync>` 换成 `Box<dyn Error>`，
//!    再把函数放到 `std::thread::spawn` 里返回: E0277 `dyn Error` cannot be sent between threads safely。
//! 4. 把 `main` 的返回类型改成 `Result<(), ConfigError>` 并 `return Err(..)`:
//!    退出码变 1，stderr 打印 `Error: Missing("port")` (用的是 **Debug** 格式，不友好)。

use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::num::ParseIntError;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

// ---------------------------------------------------------------------------
// 1. 模块级 error enum
// ---------------------------------------------------------------------------

#[derive(Debug)]
enum ConfigError {
    /// 持有底层错误 + 一点上下文 (哪个文件)
    Io {
        path: PathBuf,
        source: io::Error,
    },
    Parse {
        key: &'static str,
        source: ParseIntError,
    },
    Missing(&'static str),
    OutOfRange {
        key: &'static str,
        value: u32,
        max: u32,
    },
}

// Display 惯例: 小写开头，不加句号，**只描述本层**，不把 source 拼进来 (否则打印链时会重复)。
impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Io { path, .. } => write!(f, "cannot read config file {}", path.display()),
            ConfigError::Parse { key, .. } => write!(f, "invalid number for `{key}`"),
            ConfigError::Missing(key) => write!(f, "missing required key `{key}`"),
            ConfigError::OutOfRange { key, value, max } => {
                write!(f, "`{key}` is {value}, which exceeds the maximum {max}")
            }
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::Io { source, .. } => Some(source),
            ConfigError::Parse { source, .. } => Some(source),
            ConfigError::Missing(_) | ConfigError::OutOfRange { .. } => None,
        }
    }
}

// 没有上下文可加时，From 让 `?` 自动转换
impl From<ParseIntError> for ConfigError {
    fn from(source: ParseIntError) -> Self {
        ConfigError::Parse { key: "?", source }
    }
}

#[derive(Debug)]
struct Config {
    port: u16,
    workers: u32,
}

fn parse_port(raw: &str) -> Result<u16, ConfigError> {
    let n: u16 = raw.trim().parse()?; // ParseIntError -> ConfigError (via From)
    Ok(n)
}

fn parse_workers(raw: Option<&str>) -> Result<u32, ConfigError> {
    let raw = raw.ok_or(ConfigError::Missing("workers"))?;
    // 想带上 key 上下文就用 map_err 手动转换，而不是依赖通用 From
    let n: u32 = raw.trim().parse().map_err(|source| ConfigError::Parse {
        key: "workers",
        source,
    })?;
    if n > 64 {
        return Err(ConfigError::OutOfRange {
            key: "workers",
            value: n,
            max: 64,
        });
    }
    Ok(n)
}

fn load(path: &Path) -> Result<Config, ConfigError> {
    let text = fs::read_to_string(path).map_err(|source| ConfigError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let mut port = None;
    let mut workers = None;
    for line in text.lines() {
        if let Some((k, v)) = line.split_once('=') {
            match k.trim() {
                "port" => port = Some(v),
                "workers" => workers = Some(v),
                _ => {}
            }
        }
    }
    Ok(Config {
        port: parse_port(port.ok_or(ConfigError::Missing("port"))?)?,
        workers: parse_workers(workers)?,
    })
}

/// 打印整条错误链: 当前层 + 每一层 source。
fn report(err: &(dyn Error + 'static)) -> String {
    let mut out = err.to_string();
    let mut cur = err.source();
    while let Some(e) = cur {
        out.push_str(&format!("\n    caused by: {e}"));
        cur = e.source();
    }
    out
}

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("i16_error_enums_{}", std::process::id()));
        fs::create_dir_all(&dir).expect("create temp dir");
        TempDir(dir)
    }
    /// 写文件，返回**相对路径** (main 里已经 cd 进临时目录)，这样输出里不会出现随进程变化的临时路径。
    fn write(&self, name: &str, body: &str) -> PathBuf {
        fs::write(self.0.join(name), body).expect("write temp file");
        PathBuf::from(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn section_enum(tmp: &TempDir) {
    println!("== 1. error enum + From + ? ==");
    let ok = tmp.write("ok.conf", "port = 8080\nworkers = 4\n");
    let bad_port = tmp.write("bad_port.conf", "port = 99999\nworkers = 4\n");
    let no_workers = tmp.write("no_workers.conf", "port = 80\n");
    let too_many = tmp.write("too_many.conf", "port = 80\nworkers = 500\n");
    let bad_workers = tmp.write("bad_workers.conf", "port = 80\nworkers = lots\n");
    let missing = PathBuf::from("nope.conf");
    if let Ok(cfg) = load(&ok) {
        println!("  ok          => port={} workers={}", cfg.port, cfg.workers);
    }
    // bad_port 走通用 From (没有 key 上下文)，bad_workers 走 map_err (带 key): 对比两条消息
    for (label, p) in [
        ("bad_port", &bad_port),
        ("bad_workers", &bad_workers),
        ("no_workers", &no_workers),
        ("too_many", &too_many),
        ("nope", &missing),
    ] {
        match load(p) {
            Ok(c) => println!("  {label}: 竟然成功 {c:?}"),
            Err(e) => println!("  {label}: {e}"),
        }
    }
    println!(
        "  (bad_port 的 key 是 `?`: 通用 From 不知道键名，所以需要上下文时用 map_err，如 bad_workers)"
    );
}

fn section_chain(tmp: &TempDir) {
    println!("\n== 2. 错误链 ==");
    let bad_port = tmp.write("bad2.conf", "port = 99999\nworkers = 4\n");
    let missing = PathBuf::from("nope2.conf");
    for p in [&bad_port, &missing] {
        if let Err(e) = load(p) {
            println!("  {}", report(&e));
        }
    }
    // 对比: 如果 Display 里把 source 也拼进去，链上就会重复同一句话
}

// ---------------------------------------------------------------------------
// 3. Box<dyn Error + Send + Sync>
// ---------------------------------------------------------------------------

type BoxError = Box<dyn Error + Send + Sync>;

fn run_app(input: &str) -> Result<u32, BoxError> {
    // ParseIntError / ConfigError / &str / String 都能经 ? 或 into() 变成 BoxError
    let n: u32 = input.parse()?;
    if n == 0 {
        return Err("n must be positive".into()); // &str -> Box<dyn Error + Send + Sync>
    }
    if n > 100 {
        return Err(format!("{n} is too large").into()); // String 也行
    }
    if n == 13 {
        return Err(Box::new(ConfigError::Missing("lucky")));
    }
    Ok(n * 2)
}

fn section_dyn() {
    println!("\n== 3. Box<dyn Error + Send + Sync> ==");
    for input in ["21", "abc", "0", "500", "13"] {
        match run_app(input) {
            Ok(v) => println!("  {input:>3} => Ok({v})"),
            Err(e) => println!("  {input:>3} => Err({e})"),
        }
    }
    // Send + Sync 让错误可以跨线程传递
    let h = std::thread::spawn(|| run_app("zz"));
    println!("  跨线程返回的错误: {}", h.join().unwrap().unwrap_err());
}

// ---------------------------------------------------------------------------
// 4. downcast
// ---------------------------------------------------------------------------

fn section_downcast() {
    println!("\n== 4. downcast_ref: 从 dyn Error 找回具体类型 ==");
    for input in ["13", "xyz", "0"] {
        let e = run_app(input).unwrap_err();
        if let Some(ce) = e.downcast_ref::<ConfigError>() {
            println!("  {input}: 是 ConfigError: {ce:?}");
        } else if let Some(pe) = e.downcast_ref::<ParseIntError>() {
            println!("  {input}: 是 ParseIntError, kind = {:?}", pe.kind());
        } else {
            println!("  {input}: 其它错误: {e}");
        }
    }
    // 提醒: 需要频繁 downcast 说明调用者想要的是具体 enum，库应当返回 enum 而不是 dyn Error。
}

// ---------------------------------------------------------------------------
// 5. 上下文，与 Result<(), String>
// ---------------------------------------------------------------------------

fn bad_style(x: i32) -> Result<(), String> {
    if x < 0 {
        Err("negative".to_string())
    } else {
        Ok(())
    }
}

#[derive(Debug, PartialEq)]
enum CheckError {
    Negative(i32),
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckError::Negative(n) => write!(f, "{n} is negative"),
        }
    }
}
impl Error for CheckError {}

fn good_style(x: i32) -> Result<(), CheckError> {
    if x < 0 {
        Err(CheckError::Negative(x))
    } else {
        Ok(())
    }
}

fn section_context() {
    println!("\n== 5. Result<(), String> vs 专用错误 ==");
    println!("  String 版: {:?} (调用者只能比较字符串)", bad_style(-1));
    println!(
        "  enum 版  : {:?} (可以 match / ==，有 Display，可以实现 Error)",
        good_style(-1)
    );
    println!(
        "  能 == 比较: {}",
        good_style(-1) == Err(CheckError::Negative(-1))
    );
    // 给别人的错误加一层上下文
    let r: Result<u32, ConfigError> = "x".parse::<u32>().map_err(|source| ConfigError::Parse {
        key: "retries",
        source,
    });
    println!("  加上下文: {}", report(&r.unwrap_err()));
}

// ---------------------------------------------------------------------------
// 6. main -> ExitCode
// ---------------------------------------------------------------------------

fn real_main(tmp: &TempDir) -> Result<(), ConfigError> {
    let ok = tmp.write("final.conf", "port = 1\nworkers = 1\n");
    load(&ok)?;
    // 故意失败: 演示 main 如何把错误翻译成退出码
    load(Path::new("final-missing.conf"))?;
    Ok(())
}

fn main() -> ExitCode {
    let tmp = TempDir::new();
    // 进入临时目录，后面全部用相对路径
    std::env::set_current_dir(&tmp.0).expect("enter temp dir");
    section_enum(&tmp);
    section_chain(&tmp);
    section_dyn();
    section_downcast();
    section_context();

    println!("\n== 6. main 返回 ExitCode ==");
    match real_main(&tmp) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            // 用户可见的信息放 stderr; 为了演示输出确定，这里把链也打到 stdout
            println!("  最终错误链:\n  {}", report(&e));
            println!("  将以退出码 2 结束 (用 `echo $?` 查看)");
            ExitCode::from(2)
        }
    }
}
