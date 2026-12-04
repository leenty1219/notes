//! # c09_custom_error —— 自定义错误类型:Display + Error + source() 错误链 + From
//!
//! 运行:`cargo run -p lab --bin c09_custom_error`
//!
//! 对应文档:docs/ch09-error-handling.md 的「自定义错误类型」「错误设计:库 vs 应用」两节。
//!
//! ## 观察什么
//! - 一个合格的错误类型要实现 `Debug`(派生即可)、`Display`(给人看)、`std::error::Error`(给程序用)。
//! - `source()` 把"低层原因"串成链;`report` 函数沿链走到底,逐层打印。
//! - 在错误里**加上下文**(哪个文件 / 哪一行 / 哪个字段),比单纯往上抛原始错误有用得多。
//! - `Box<dyn Error>` 擦掉了具体类型,`downcast_ref` 可以找回来。
//!
//! ## 试着改改
//! 1. 删掉 `impl Error for ConfigError`,看 **E0277**(`ConfigError` doesn't implement `std::error::Error`):
//!    `Box<dyn Error>` 与 `?` 都要求它。
//! 2. 把 `source()` 里返回的 `Some(e)` 改成 `None`,看 `report` 打印的链被截断成一层。
//! 3. 把 `#[derive(Debug)]` 去掉,看 **E0277**(`Error` 的 supertrait 要求 `Debug + Display`)。
//! 4. 新增一个错误变体 `Missing(String)`,忘了在 `Display` 里处理,看 **E0004**(match 非穷尽)。

use std::error::Error;
use std::fmt;
use std::io;
use std::num::{ParseFloatError, ParseIntError};

// ---------- 低层:解析一行 "key = value" ----------

#[derive(Debug)]
enum FieldError {
    Int(ParseIntError),
    Float(ParseFloatError),
    OutOfRange { value: i64, min: i64, max: i64 },
}

impl fmt::Display for FieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // 约定:Display 只描述"这一层"发生了什么;不要把 source 的消息再拼进来,否则打印链时会重复
        match self {
            FieldError::Int(_) => write!(f, "不是合法整数"),
            FieldError::Float(_) => write!(f, "不是合法小数"),
            FieldError::OutOfRange { value, min, max } => {
                write!(f, "值 {value} 超出范围 [{min}, {max}]")
            }
        }
    }
}

impl Error for FieldError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            FieldError::Int(e) => Some(e),
            FieldError::Float(e) => Some(e),
            FieldError::OutOfRange { .. } => None, // 根因,没有更底层的错误
        }
    }
}

impl From<ParseIntError> for FieldError {
    fn from(e: ParseIntError) -> Self {
        FieldError::Int(e)
    }
}
impl From<ParseFloatError> for FieldError {
    fn from(e: ParseFloatError) -> Self {
        FieldError::Float(e)
    }
}

// ---------- 高层:配置文件错误,带上下文 ----------

#[derive(Debug)]
enum ConfigError {
    Io {
        path: String,
        source: io::Error,
    },
    Syntax {
        line: usize,
        text: String,
    },
    Field {
        line: usize,
        key: String,
        source: FieldError,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Io { path, .. } => write!(f, "读取配置 {path} 失败"),
            ConfigError::Syntax { line, text } => write!(f, "第 {line} 行语法错误: {text:?}"),
            ConfigError::Field { line, key, .. } => write!(f, "第 {line} 行字段 `{key}` 无效"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::Io { source, .. } => Some(source),
            ConfigError::Syntax { .. } => None,
            ConfigError::Field { source, .. } => Some(source),
        }
    }
}

#[derive(Debug, Default)]
struct Config {
    port: u16,
    timeout: f64,
}

fn parse_port(v: &str) -> Result<u16, FieldError> {
    let n: i64 = v.trim().parse()?; // ParseIntError -> FieldError::Int
    if !(1..=65535).contains(&n) {
        return Err(FieldError::OutOfRange {
            value: n,
            min: 1,
            max: 65535,
        });
    }
    Ok(n as u16)
}

fn parse_config(text: &str) -> Result<Config, ConfigError> {
    let mut cfg = Config::default();
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let raw = raw.trim();
        if raw.is_empty() || raw.starts_with('#') {
            continue;
        }
        let Some((key, value)) = raw.split_once('=') else {
            return Err(ConfigError::Syntax {
                line,
                text: raw.to_string(),
            });
        };
        let key = key.trim();
        // map_err 把低层错误"包一层",加上行号和键名这些上下文
        match key {
            "port" => {
                cfg.port = parse_port(value).map_err(|source| ConfigError::Field {
                    line,
                    key: key.to_string(),
                    source,
                })?;
            }
            "timeout" => {
                cfg.timeout = value
                    .trim()
                    .parse::<f64>()
                    .map_err(FieldError::from)
                    .map_err(|source| ConfigError::Field {
                        line,
                        key: key.to_string(),
                        source,
                    })?;
            }
            _ => {} // 未知键忽略
        }
    }
    Ok(cfg)
}

fn load(path: &str) -> Result<Config, ConfigError> {
    let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Io {
        path: path.to_string(),
        source,
    })?;
    parse_config(&text)
}

/// 沿 source() 链打印:这是 anyhow 的 `{:#}` / `{:?}` 输出的原理
fn report(e: &dyn Error) -> String {
    let mut out = format!("错误: {e}");
    let mut cur = e.source();
    let mut depth = 1;
    while let Some(inner) = cur {
        out.push_str(&format!("\n  {}└─ 原因: {inner}", "  ".repeat(depth - 1)));
        cur = inner.source();
        depth += 1;
    }
    out
}

fn main() {
    step_ok();
    step_chain();
    step_downcast();
    step_trait_bounds();
}

fn step_ok() {
    println!("【步骤 1】正常解析");
    let cfg = parse_config("# 注释\nport = 8080\ntimeout = 2.5\nunknown = 1\n");
    println!("  {cfg:?}");
}

fn step_chain() {
    println!("【步骤 2】出错时沿 source() 打印整条链");
    let cases = [
        ("端口不是数字", "port = eighty"),
        ("端口越界", "port = 70000"),
        ("超时不是小数", "timeout = fast"),
        ("缺少等号", "just text"),
    ];
    for (title, text) in cases {
        let err = parse_config(text).unwrap_err();
        println!("  ◆ {title}\n  {}", report(&err));
        println!("    Debug 形式: {err:?}");
    }
    let err = load("/definitely/not/here.conf").unwrap_err();
    println!("  ◆ 文件不存在\n  {}", report(&err));
}

fn step_downcast() {
    println!("【步骤 3】Box<dyn Error> 与 downcast_ref");
    let boxed: Box<dyn Error> = Box::new(parse_config("port = 0").unwrap_err());
    println!("  boxed.to_string() = {boxed}");
    // 擦除了类型之后,想按具体错误分流:downcast_ref
    if let Some(ConfigError::Field { key, source, .. }) = boxed.downcast_ref::<ConfigError>() {
        println!("  是 ConfigError::Field,key={key}");
        if let FieldError::OutOfRange { value, .. } = source {
            println!("  根因是越界,value={value}");
        }
    }
    // 沿链往下找某个具体类型(比如判断根因是不是 io::Error)
    let io_err = load("/definitely/not/here.conf").unwrap_err();
    let mut cur: Option<&dyn Error> = Some(&io_err);
    while let Some(e) = cur {
        if let Some(ioe) = e.downcast_ref::<io::Error>() {
            println!("  链中找到 io::Error,kind={:?}", ioe.kind());
        }
        cur = e.source();
    }
}

fn step_trait_bounds() {
    println!("【步骤 4】Error trait 的要求 & Send + Sync");
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    // 自定义错误如果只含 String/整数/io::Error 等,自动是 Send + Sync,可放进 Box<dyn Error + Send + Sync>
    assert_send_sync::<ConfigError>();
    assert_send_sync::<FieldError>();
    println!("  ConfigError / FieldError: Send + Sync ✓(编译通过即证明)");
    // 如果错误里放了 Rc<..> 或 *mut T,就不是 Send;跨线程传递(thread::spawn、tokio::spawn)会编译失败
    // Error trait 本体:
    //   trait Error: Debug + Display {
    //       fn source(&self) -> Option<&(dyn Error + 'static)> { None }
    //       fn description(&self) -> &str  // 已弃用,别用
    //       fn cause(&self) -> Option<&dyn Error>  // 已弃用,用 source
    //   }
    println!("  (Error 只有 source 值得实现;description / cause 已弃用)");
}
