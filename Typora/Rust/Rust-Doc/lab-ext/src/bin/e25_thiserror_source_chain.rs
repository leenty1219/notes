//! # e25 · thiserror 2：#[from]、#[source]、#[error(transparent)] 与 source() 链
//!
//! 运行：`cargo run -p lab-ext --bin e25_thiserror_source_chain`
//!
//! 观察什么：
//! - `#[from]` 生成 `From` 实现，所以 `?` 能把 `io::Error`、`ParseIntError` 自动转成 `ConfigError`；
//! - `#[from]` 字段同时也是 `source()`，不需要再写 `#[source]`；
//! - `#[source]` 标在具名字段上，`source()` 返回这个字段，Display 文本里不会自动显示它；
//! - `#[error(transparent)]` 让外层 Display 和 `source()` 直接转发给内层，外层不增加一层；
//! - 手动沿着 `source()` 遍历，就能看到整条错误链。
//!
//! 试着改改：
//! 1. 把 `AppError::Load` 上的 `#[source]` 去掉，观察 `print_chain` 只剩第一行（链断开）；
//! 2. 把 `Config(#[from] ConfigError)` 的 `#[error(transparent)]` 换成 `#[error("配置错误")]`，
//!    观察 `start_transparent` 的输出多出一层，并且第一行文字变成固定的“配置错误”；
//! 3. 把 `ConfigError::BadPort` 的 `#[from]` 去掉，观察 `load_config` 里的 `?` 报 E0277（类型不匹配）；
//! 4. 给 `MissingKey` 加上 `#[source] io::Error` 字段，观察 `empty.txt` 的链是否多出一层。

use std::error::Error as StdError;
use std::io;
use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error)]
enum ConfigError {
    #[error("缺少键 {0}")]
    MissingKey(String),
    #[error("读取配置文件失败")]
    Io(#[from] io::Error),
    #[error("端口格式错误")]
    BadPort(#[from] ParseIntError),
}

#[derive(Debug, Error)]
enum AppError {
    // 具名字段加 #[source]：source() 返回内部的 ConfigError
    #[error("加载 {name} 失败")]
    Load {
        name: String,
        #[source]
        source: ConfigError,
    },
    // transparent：Display 与 source() 都转发给内部错误，自己不增加一层
    #[error(transparent)]
    Config(#[from] ConfigError),
}

fn step(title: &str) {
    println!("\n── {title} ──");
}

/// 模拟读取文件：返回内容，或 io::Error。
fn read_source(name: &str) -> Result<String, io::Error> {
    match name {
        "port.txt" => Ok("8080x".to_string()),
        "empty.txt" => Ok(String::new()),
        _ => Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("{name} 不存在"),
        )),
    }
}

fn load_config(name: &str) -> Result<u16, ConfigError> {
    // io::Error -> ConfigError 由 #[from] 生成的 From 完成
    let text = read_source(name)?;
    if text.is_empty() {
        return Err(ConfigError::MissingKey("port".to_string()));
    }
    // ParseIntError -> ConfigError::BadPort
    let port = text.parse::<u16>()?;
    Ok(port)
}

/// 显式用 map_err 包一层：外层是 AppError::Load，内层是 ConfigError。
fn start_with_context(name: &str) -> Result<u16, AppError> {
    load_config(name).map_err(|source| AppError::Load {
        name: name.to_string(),
        source,
    })
}

/// 直接用 ?：ConfigError 经 transparent 变成 AppError::Config，不增加层。
fn start_transparent(name: &str) -> Result<u16, AppError> {
    let port = load_config(name)?;
    Ok(port)
}

/// 手动沿 source() 逐层打印。
fn print_chain(err: &dyn StdError) {
    println!("  {err}");
    let mut current = err.source();
    let mut depth = 1;
    while let Some(cause) = current {
        println!("  {}↳ {cause}", "  ".repeat(depth));
        current = cause.source();
        depth += 1;
    }
}

fn main() {
    step("1. #[source] 包装：Load -> ConfigError -> 底层错误");
    for name in ["port.txt", "empty.txt", "missing.txt"] {
        println!("  文件 {name}：");
        match start_with_context(name) {
            Ok(port) => println!("    端口 = {port}"),
            Err(e) => print_chain(&e),
        }
    }

    step("2. #[error(transparent)]：? 直接转换，不多一层");
    match start_transparent("missing.txt") {
        Ok(port) => println!("  端口 = {port}"),
        Err(e) => print_chain(&e),
    }
}
