//! 错误类型都集中在这里:
//! - `ParseError`:某一行日志解析失败(带行号),可能还带着更底层的 `ParseIntError`
//! - `AppError`:整个程序层面的错误(IO / 解析 / 用法 / 没有数据),有 `From` 实现,配合 `?`

use std::error::Error;
use std::fmt;
use std::io;
use std::num::ParseIntError;
use std::path::PathBuf;

/// 一行日志里具体哪里不对
#[derive(Debug)]
pub enum ParseErrorKind {
    /// 缺少某个部分(日期 / 时间 / 级别 / 服务名 / 消息)
    MissingPart(&'static str),
    /// 日期时间不合法,保存原文
    BadTimestamp(String),
    /// 级别不是 DEBUG/INFO/WARN/ERROR
    BadLevel(String),
    /// `latency=123ms` 里的数字不合法;保存底层错误作为 source
    BadNumber {
        field: &'static str,
        source: ParseIntError,
    },
}

/// 带行号的解析错误
#[derive(Debug)]
pub struct ParseError {
    pub line: usize,
    pub kind: ParseErrorKind,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "第 {} 行: ", self.line)?;
        match &self.kind {
            ParseErrorKind::MissingPart(what) => write!(f, "缺少 {what}"),
            ParseErrorKind::BadTimestamp(text) => write!(f, "时间戳无效 {text:?}"),
            ParseErrorKind::BadLevel(text) => write!(f, "未知日志级别 {text:?}"),
            // 只描述本层;底层原因通过 source() 暴露,由打印链的人决定怎么展示
            ParseErrorKind::BadNumber { field, .. } => write!(f, "字段 {field} 不是合法整数"),
        }
    }
}

impl Error for ParseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.kind {
            ParseErrorKind::BadNumber { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// 程序级错误
#[derive(Debug)]
pub enum AppError {
    Io { path: PathBuf, source: io::Error },
    Parse(ParseError),
    Usage(String),
    NoData,
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io { path, .. } => write!(f, "无法读取日志文件 {}", path.display()),
            AppError::Parse(_) => write!(f, "日志解析失败"),
            AppError::Usage(msg) => write!(f, "参数错误: {msg}"),
            AppError::NoData => write!(f, "没有可分析的日志行"),
        }
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AppError::Io { source, .. } => Some(source),
            AppError::Parse(e) => Some(e),
            AppError::Usage(_) | AppError::NoData => None,
        }
    }
}

// 有了这个 From,任何返回 Result<_, AppError> 的函数里都可以对 Result<_, ParseError> 直接用 `?`
impl From<ParseError> for AppError {
    fn from(e: ParseError) -> Self {
        AppError::Parse(e)
    }
}
