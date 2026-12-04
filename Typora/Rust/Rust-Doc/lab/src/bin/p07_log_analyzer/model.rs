//! 数据模型 + 单行解析。

use crate::error::{ParseError, ParseErrorKind};
use std::fmt;
use std::str::FromStr;

/// 日志级别。派生 `Ord`:按声明顺序 Debug < Info < Warn < Error,
/// 既能当 BTreeMap 的键(输出有序),也能直接用 `>=` 做过滤。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

impl FromStr for Level {
    type Err = String; // 这里的错误只携带原文;带行号的包装在 parse_line 里做

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_uppercase().as_str() {
            "DEBUG" => Ok(Level::Debug),
            "INFO" => Ok(Level::Info),
            "WARN" | "WARNING" => Ok(Level::Warn),
            "ERROR" => Ok(Level::Error),
            _ => Err(s.to_string()),
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // 用 pad 才能让 `{:<5}` 这样的宽度格式对自定义类型生效
        f.pad(match self {
            Level::Debug => "DEBUG",
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        })
    }
}

/// 时间戳:字段顺序 = 比较顺序(derive Ord 按字段字典序)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Timestamp {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl Timestamp {
    /// 解析 `2026-11-17` 与 `09:15:02`。内部全部用 Option + `?`,最后由调用者决定错误怎么报。
    fn parse(date: &str, time: &str) -> Option<Timestamp> {
        let mut d = date.split('-');
        let year: u16 = d.next()?.parse().ok()?;
        let month: u8 = d.next()?.parse().ok()?;
        let day: u8 = d.next()?.parse().ok()?;
        let mut t = time.split(':');
        let hour: u8 = t.next()?.parse().ok()?;
        let minute: u8 = t.next()?.parse().ok()?;
        let second: u8 = t.next()?.parse().ok()?;
        // 多余的段(如 2026-11-17-01)视为非法
        if d.next().is_some() || t.next().is_some() {
            return None;
        }
        let valid = (1..=12).contains(&month)
            && (1..=31).contains(&day)
            && hour < 24
            && minute < 60
            && second < 60;
        valid.then_some(Timestamp {
            year,
            month,
            day,
            hour,
            minute,
            second,
        })
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

/// 一条解析好的日志
#[derive(Debug, Clone)]
pub struct LogEntry {
    pub ts: Timestamp,
    pub level: Level,
    pub service: String,
    pub message: String,
    /// 消息里形如 `latency=35ms` 的耗时(可选)
    pub latency_ms: Option<u32>,
}

impl LogEntry {
    /// 把消息中第一个 `key=value` 之前的部分当作"模板",用来给同类错误分组:
    /// "login failed user=bob ip=1.2.3.4" → "login failed"
    pub fn template(&self) -> String {
        self.message
            .split_whitespace()
            .take_while(|w| !w.contains('='))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// 解析一行。格式:`日期 时间 级别 服务名 消息...`(单个空格分隔;消息里可以有空格)
///
/// `line_no` 从 1 开始,用来给错误加上下文。
pub fn parse_line(line_no: usize, line: &str) -> Result<LogEntry, ParseError> {
    // 小闭包:把 ParseErrorKind 包上行号。每个失败点只需要写 kind。
    let err = |kind: ParseErrorKind| ParseError {
        line: line_no,
        kind,
    };

    let mut parts = line.trim().splitn(5, ' ');
    let date = parts
        .next()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| err(ParseErrorKind::MissingPart("日期")))?;
    let time = parts
        .next()
        .ok_or_else(|| err(ParseErrorKind::MissingPart("时间")))?;
    let level_text = parts
        .next()
        .ok_or_else(|| err(ParseErrorKind::MissingPart("级别")))?;
    let service = parts
        .next()
        .ok_or_else(|| err(ParseErrorKind::MissingPart("服务名")))?;
    let message = parts
        .next()
        .ok_or_else(|| err(ParseErrorKind::MissingPart("消息")))?;

    let ts = Timestamp::parse(date, time)
        .ok_or_else(|| err(ParseErrorKind::BadTimestamp(format!("{date} {time}"))))?;
    let level: Level = level_text
        .parse()
        .map_err(|text| err(ParseErrorKind::BadLevel(text)))?;

    // latency=35ms:有则解析,没有就是 None;解析失败才是错误 —— 经典的 Option<Result> → Result<Option> 翻转
    let latency_ms = message
        .split_whitespace()
        .find_map(|w| w.strip_prefix("latency="))
        .map(|v| v.strip_suffix("ms").unwrap_or(v).parse::<u32>())
        .transpose()
        .map_err(|source| {
            err(ParseErrorKind::BadNumber {
                field: "latency",
                source,
            })
        })?;

    Ok(LogEntry {
        ts,
        level,
        service: service.to_string(),
        message: message.trim().to_string(),
        latency_ms,
    })
}

/// 宽松模式:每行都尝试解析,成功的收集起来,失败的也收集起来(不中断)
pub fn parse_lenient(text: &str) -> (Vec<LogEntry>, Vec<ParseError>) {
    let mut entries = Vec::new();
    let mut errors = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue; // 空行与注释行直接跳过
        }
        match parse_line(i + 1, line) {
            Ok(e) => entries.push(e),
            Err(e) => errors.push(e),
        }
    }
    (entries, errors)
}

/// 严格模式:遇到第一个错误就整体失败。`collect::<Result<Vec<_>, _>>()` 会短路。
pub fn parse_strict(text: &str) -> Result<Vec<LogEntry>, ParseError> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .map(|(i, l)| parse_line(i + 1, l))
        .collect()
}
