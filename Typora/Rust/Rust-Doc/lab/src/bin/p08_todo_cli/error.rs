//! 错误类型：一个 enum 装下所有失败原因。
//!
//! 这是 x01 里"每个模块/crate 一个错误枚举"的标准写法：
//! - `Display` 给人看（小写开头、不带句号的传统在中文里不适用，但保持"一句话说清"）；
//! - `Error::source()` 把底层错误挂出来，调用方可以顺着链条往下查；
//! - `From<..>` 让 `?` 自动转换；需要附加上下文（比如文件路径）的地方用 `map_err`。

use std::error::Error;
use std::fmt;
use std::io;
use std::num::ParseIntError;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum TodoError {
    /// 读写存储文件失败；把路径一起带上，否则 "No such file" 根本不知道是哪个文件
    Io { path: PathBuf, source: io::Error },
    /// 存储文件内容损坏（行号从 1 开始）
    Corrupt { line: usize, reason: String },
    /// 找不到这个 id 的任务
    NotFound(u32),
    /// id 不是合法数字
    BadId { text: String, source: ParseIntError },
    /// 命令行用法不对
    Usage(String),
}

pub type Result<T, E = TodoError> = std::result::Result<T, E>;

impl TodoError {
    /// 返回一个"闭包"，把 `io::Error` 包装成带路径的 `TodoError::Io`。
    ///
    /// 用法：`fs::read_to_string(&p).map_err(TodoError::io(&p))?`
    /// 闭包捕获了 `path`，所以返回类型是 `impl FnOnce(io::Error) -> TodoError + '_`。
    pub fn io(path: &Path) -> impl FnOnce(io::Error) -> TodoError + '_ {
        move |source| TodoError::Io {
            path: path.to_path_buf(),
            source,
        }
    }

    pub fn usage(msg: impl Into<String>) -> Self {
        TodoError::Usage(msg.into())
    }
}

impl fmt::Display for TodoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TodoError::Io { path, source } => {
                write!(f, "读写 {} 失败：{source}", path.display())
            }
            TodoError::Corrupt { line, reason } => {
                write!(f, "存储文件第 {line} 行损坏：{reason}")
            }
            TodoError::NotFound(id) => write!(f, "没有 id 为 {id} 的任务"),
            TodoError::BadId { text, .. } => write!(f, "`{text}` 不是合法的任务 id"),
            TodoError::Usage(msg) => write!(f, "用法错误：{msg}"),
        }
    }
}

impl Error for TodoError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            TodoError::Io { source, .. } => Some(source),
            TodoError::BadId { source, .. } => Some(source),
            _ => None,
        }
    }
}
