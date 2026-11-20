//! # p07_log_analyzer —— 旗舰小程序:日志分析器(集合 + 错误处理 综合练习)
//!
//! 运行(分析内置的示例日志):
//!   `cargo run -p lab --bin p07_log_analyzer`
//!
//! 可选参数(放在 `--` 之后):
//!   `--strict`        严格模式:遇到第一行坏数据就失败(演示 `collect::<Result<Vec<_>,_>>()` 与错误链)
//!   `--file <路径>`   分析真实文件;文件不存在时演示 IO 错误链
//!   `--level <级别>`  只统计不低于该级别的日志(debug/info/warn/error)
//!   `--top <N>`       "最常见错误"与"最慢请求"各展示几条,默认 3
//!
//! 例:`cargo run -p lab --bin p07_log_analyzer -- --level warn --top 2`
//!
//! ## 文件结构
//! - `error.rs`  错误类型:`ParseError`(带行号 + source 链)、`AppError`(From + `?`)
//! - `model.rs`  `Level`/`Timestamp`/`LogEntry`、`FromStr`、单行解析、宽松/严格两种批量解析
//! - `stats.rs`  `analyze`:`BTreeMap`(有序)/ `HashMap`(entry API)/ `Vec` + `sort_by` 做汇总
//! - `sample.rs` 内置日志文本
//!
//! ## 这个程序练到了什么
//! | 知识点 | 位置 |
//! |---|---|
//! | 自定义错误枚举 + `Display` + `Error::source` | error.rs |
//! | `impl From<ParseError> for AppError` + `?` 自动转换 | main.rs 的 `load` |
//! | `Option<Result>` → `Result<Option>`(`transpose`) | model.rs 的 `parse_line` |
//! | `collect::<Result<Vec<_>,_>>()` 短路 vs 宽松收集 | model.rs |
//! | `entry().or_insert()` / `or_default()` 计数与分组 | stats.rs |
//! | `BTreeMap` 保证输出有序,`HashMap` 后排序 | stats.rs |
//! | `sort_by` / `sort_by_key(Reverse)` / `then_with` | stats.rs |
//! | `Box<dyn Error>` 作为 `run()` 的返回类型 + 链式打印 | main.rs |
//! | `main` 返回 `ExitCode` | main.rs |
//!
//! ## 试着改改
//! 1. 运行 `-- --strict`,看到 4 个坏行里**只报告第一个**;不加 `--strict` 则 4 个都列出来。
//! 2. 运行 `-- --file /no/such.log`,观察错误链多出一层 `No such file or directory`。
//! 3. 在 `sample.rs` 里再加一种新的级别 `TRACE`,先看它如何被报成坏行,
//!    再到 `model.rs` 的 `Level` 里加变体 —— 编译器会在 `Display` 和 `stats.rs` 的 `match` 处报 **E0004**,
//!    告诉你所有需要同步修改的地方(这就是枚举 + 穷尽匹配的好处)。
//! 4. 把 `stats.rs` 里 `by_level` 的 `BTreeMap` 换成 `HashMap`,多运行几次看输出顺序是否抖动。

mod error;
mod model;
mod sample;
mod stats;

use error::{AppError, ParseError};
use model::{Level, LogEntry};
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

enum Source {
    Embedded,
    File(PathBuf),
}

struct Options {
    source: Source,
    strict: bool,
    min_level: Level,
    top: usize,
}

/// 手写的参数解析(不引入 clap):错误统一变成 `AppError::Usage`
fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Options, AppError> {
    let mut opts = Options {
        source: Source::Embedded,
        strict: false,
        min_level: Level::Debug,
        top: 3,
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--strict" => opts.strict = true,
            "--file" => {
                let p = args
                    .next()
                    .ok_or_else(|| AppError::Usage("--file 后面需要路径".into()))?;
                opts.source = Source::File(PathBuf::from(p));
            }
            "--level" => {
                let v = args
                    .next()
                    .ok_or_else(|| AppError::Usage("--level 后面需要级别".into()))?;
                opts.min_level = v
                    .parse()
                    .map_err(|bad| AppError::Usage(format!("未知级别 {bad:?}")))?;
            }
            "--top" => {
                let v = args
                    .next()
                    .ok_or_else(|| AppError::Usage("--top 后面需要数字".into()))?;
                opts.top = v
                    .parse()
                    .map_err(|e| AppError::Usage(format!("--top 需要整数,收到 {v:?}({e})")))?;
            }
            other => return Err(AppError::Usage(format!("不认识的参数 {other:?}"))),
        }
    }
    Ok(opts)
}

/// 读入并解析日志。返回:成功解析的条目 + 被跳过的坏行
fn load(opts: &Options) -> Result<(Vec<LogEntry>, Vec<ParseError>), AppError> {
    let text: String = match &opts.source {
        Source::Embedded => sample::SAMPLE_LOG.to_string(),
        // map_err 加上"哪个文件"的上下文,变成 AppError::Io
        Source::File(path) => fs::read_to_string(path).map_err(|source| AppError::Io {
            path: path.clone(),
            source,
        })?,
    };

    if opts.strict {
        // 严格:第一个 ParseError 通过 `?` 自动 From 成 AppError::Parse
        let entries = model::parse_strict(&text)?;
        Ok((entries, Vec::new()))
    } else {
        Ok(model::parse_lenient(&text))
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let opts = parse_args(std::env::args().skip(1))?; // AppError -> Box<dyn Error>
    let (entries, bad_lines) = load(&opts)?;
    println!("═══ 日志分析 ═══");
    println!("成功解析 {} 行,坏行 {} 行", entries.len(), bad_lines.len());
    for e in &bad_lines {
        println!("  ⚠ {e}");
        if let Some(src) = e.source() {
            println!("      └─ 原因: {src}");
        }
    }

    // 按级别过滤:Level 实现了 Ord,直接比较
    let filtered: Vec<LogEntry> = entries
        .into_iter()
        .filter(|e| e.level >= opts.min_level)
        .collect();
    if filtered.is_empty() {
        return Err(AppError::NoData.into());
    }
    let report = stats::analyze(&filtered, opts.top);
    print_report(&report, opts.min_level);
    Ok(())
}

fn print_report(r: &stats::Report<'_>, min_level: Level) {
    println!("\n── 概览(级别 >= {min_level})──");
    if let Some((first, last)) = r.range {
        println!("共 {} 条,时间范围 {first} ~ {last}", r.total);
    }

    println!("\n── 各级别数量(BTreeMap,天然有序)──");
    for (level, n) in &r.by_level {
        println!("  {level:<5} {n:>3} {}", "█".repeat(*n));
    }

    println!("\n── 各服务汇总(HashMap → 先收集再排序)──");
    let mut services: Vec<_> = r.by_service.iter().collect();
    // 先按错误数降序,再按总数降序,最后按名字 —— 一连串 then_with 让排序完全确定
    services.sort_by(|(na, a), (nb, b)| {
        b.errors
            .cmp(&a.errors)
            .then_with(|| b.total.cmp(&a.total))
            .then_with(|| na.cmp(nb))
    });
    println!(
        "  {:<8} {:>5} {:>4} {:>4} {:>8} {:>8} {:>8}",
        "service", "total", "warn", "err", "err%", "avg_ms", "p95_ms"
    );
    for (name, s) in services {
        let avg = s
            .avg_latency()
            .map_or("-".to_string(), |v| format!("{v:.0}"));
        let p95 = s
            .percentile(0.95)
            .map_or("-".to_string(), |v| v.to_string());
        println!(
            "  {name:<8} {:>5} {:>4} {:>4} {:>7.0}% {avg:>8} {p95:>8}",
            s.total,
            s.warns,
            s.errors,
            s.error_rate() * 100.0
        );
    }

    println!("\n── 每小时 ERROR 数 ──");
    if r.errors_by_hour.is_empty() {
        println!("  (无)");
    }
    for (hour, n) in &r.errors_by_hour {
        println!("  {hour:02}:00 {n} {}", "■".repeat(*n));
    }

    println!("\n── 最常见的错误 ──");
    if r.top_errors.is_empty() {
        println!("  (无)");
    }
    for (template, n) in &r.top_errors {
        println!("  {n} × {template}");
    }

    println!("\n── 最慢的请求 ──");
    for e in &r.slowest {
        println!(
            "  {:>5}ms  {} [{}] {}",
            e.latency_ms.unwrap_or(0),
            e.ts,
            e.service,
            e.message
        );
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            // 打印整条错误链:顶层消息 + 逐层 source
            eprintln!("错误: {e}");
            let mut cur = e.source();
            while let Some(inner) = cur {
                eprintln!("  原因: {inner}");
                cur = inner.source();
            }
            ExitCode::FAILURE
        }
    }
}
