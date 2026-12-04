//! # e30 · 旗舰小项目 taskbox：把 clap + serde_json + anyhow + thiserror + tracing + chrono + regex + itertools 串起来
//!
//! 运行：`cargo run -p lab-ext --bin e30_taskbox`
//! 跑内置测试：`cargo test -p lab-ext --bin e30_taskbox`
//! 玩真实命令行（数据写在系统临时目录里）：
//! `cargo run -p lab-ext --bin e30_taskbox -- add 买牛奶 '#home' due:2026-11-20`
//!
//! 一个真实命令行工具大致就是这个骨架：
//!
//! ```text
//!   argv ──clap──▶ Cli ──▶ run(cli, store, now) ──▶ 业务逻辑 (Store / Task，用 thiserror 定义领域错误)
//!                                │                        │
//!                                └─ tracing 打日志         └─ serde_json 读写 JSON 文件
//!   main：anyhow 汇总错误 → 打印 {:#} → 非零退出码
//! ```
//!
//! 各个 crate 在这里各司其职：
//! - **clap**：解析参数，`try_parse_from` 让“命令行”变成可测试的函数调用；
//! - **serde / serde_json**：Task 与磁盘文件互转，`default` 让旧文件缺字段时也能读；
//! - **thiserror**：库式的领域错误 `StoreError`（调用方可以 match）；
//! - **anyhow**：应用层汇总，`context` 加上“正在做什么”；
//! - **chrono**：截止日期、创建时间；时间由参数注入（`now`），所以输出可复现，测试也容易；
//! - **regex + LazyLock**：从标题里提取 `#标签` 和 `due:YYYY-MM-DD`；
//! - **itertools**：按标签分组、拼接输出；
//! - **tracing**：关键步骤打结构化日志（不带时间戳，输出稳定）。
//!
//! 试着改改：
//! 1. 给 `Task` 加一个 `notes: String` 字段但**不**加 `#[serde(default)]`，再让 `run_script` 读取一个旧格式文件，
//!    观察 `missing field` 的错误如何通过 anyhow 的 context 一路冒出来；
//! 2. 在 `Cmd::Add` 里新增 `--priority`，用 `ValueEnum`（参考 e06_clap_derive）；
//! 3. 把 `Store::save` 改成先写临时文件再 `rename`（原子写入），这是写配置文件的标准做法；
//! 4. 在测试模块里补一个 “`done 99` 应当报 NotFound 且 downcast 为 StoreError::NotFound” 的用例（已有一个类似的，可对照）。

use anyhow::{Context, Result, bail};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use clap::{Parser, Subcommand};
use itertools::Itertools;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use tracing::{debug, info, warn};

// ───────────────────────── 领域模型 ─────────────────────────

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Task {
    id: u32,
    title: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    due: Option<NaiveDate>,
    #[serde(default)]
    done: bool,
    created: DateTime<Utc>,
}

/// 库风格的领域错误（thiserror）：调用方能 match，而不是解析字符串。
#[derive(Debug, thiserror::Error)]
enum StoreError {
    #[error("任务 #{0} 不存在")]
    NotFound(u32),
    #[error("任务 #{0} 已经完成过了")]
    AlreadyDone(u32),
    #[error("标题不能为空")]
    EmptyTitle,
    #[error("无法读写存储文件 {path}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("存储文件 {path} 的内容损坏")]
    Corrupt {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
}

struct Store {
    path: PathBuf,
    tasks: Vec<Task>,
}

impl Store {
    /// 文件不存在 = 空仓库；其它错误照实上报。
    fn open(path: &Path) -> Result<Self, StoreError> {
        let tasks = match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).map_err(|source| StoreError::Corrupt {
                path: path.into(),
                source,
            })?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(source) => {
                return Err(StoreError::Io {
                    path: path.into(),
                    source,
                });
            }
        };
        Ok(Self {
            path: path.into(),
            tasks,
        })
    }

    fn save(&self) -> Result<(), StoreError> {
        let text = serde_json::to_string_pretty(&self.tasks).expect("Task 总能序列化");
        std::fs::write(&self.path, text).map_err(|source| StoreError::Io {
            path: self.path.clone(),
            source,
        })
    }

    fn next_id(&self) -> u32 {
        self.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1
    }

    fn find_mut(&mut self, id: u32) -> Result<&mut Task, StoreError> {
        self.tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(StoreError::NotFound(id))
    }
}

// ───────────────────────── 标题解析（regex + LazyLock） ─────────────────────────

/// 匹配 `#标签`：字母、数字、下划线、汉字
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"#([\w\p{Han}]+)").unwrap());
/// 匹配 `due:2026-12-01`
static DUE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bdue:(\d{4}-\d{2}-\d{2})\b").unwrap());

/// 把 "买牛奶 #home #urgent due:2026-11-20" 拆成 (干净标题, 标签, 截止日期)
fn parse_title(raw: &str) -> Result<(String, Vec<String>, Option<NaiveDate>)> {
    let tags: Vec<String> = TAG_RE
        .captures_iter(raw)
        .map(|c| c[1].to_string())
        .unique()
        .collect();
    let due = match DUE_RE.captures(raw) {
        Some(c) => Some(
            NaiveDate::parse_from_str(&c[1], "%Y-%m-%d")
                .with_context(|| format!("截止日期 {:?} 不是合法日期", &c[1]))?,
        ),
        None => None,
    };
    // 去掉标签和 due 标记，剩下的并成干净标题
    let without_tags = TAG_RE.replace_all(raw, ""); // 中间结果必须有名字，否则临时值在本行结束就被释放（E0716）
    let cleaned = DUE_RE.replace_all(&without_tags, "");
    let title = cleaned.split_whitespace().join(" ");
    Ok((title, tags, due))
}

// ───────────────────────── CLI 定义 ─────────────────────────

#[derive(Parser, Debug)]
#[command(name = "taskbox", version, about = "迷你任务管理器")]
struct Cli {
    /// 存储文件（默认放系统临时目录）
    #[arg(long, env = "TASKBOX_FILE", global = true)]
    file: Option<PathBuf>,

    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// 新增任务；标题里可以写 #标签 和 due:YYYY-MM-DD
    Add {
        #[arg(required = true, num_args = 1..)]
        words: Vec<String>,
    },
    /// 列表；默认只显示未完成
    #[command(visible_alias = "ls")]
    List {
        #[arg(short, long)]
        all: bool,
        /// 只看带某标签的任务
        #[arg(short, long)]
        tag: Option<String>,
    },
    /// 标记完成
    Done { id: u32 },
    /// 删除
    #[command(name = "rm")]
    Remove { id: u32 },
    /// 统计：完成率、按标签分组、逾期
    Stats,
}

// ───────────────────────── 命令执行 ─────────────────────────

/// 业务入口：`now` 由外部传入，而不是在函数里调用 Utc::now()（这样输出可复现，也方便测试）。
fn run(cli: Cli, store: &mut Store, now: DateTime<Utc>) -> Result<()> {
    match cli.cmd {
        Cmd::Add { words } => {
            let (title, tags, due) = parse_title(&words.join(" "))?;
            if title.is_empty() {
                // 领域错误直接转成 anyhow::Error，调用方仍可 downcast 回来
                return Err(StoreError::EmptyTitle.into());
            }
            let id = store.next_id();
            info!(id, %title, ?tags, ?due, "新增任务");
            store.tasks.push(Task {
                id,
                title,
                tags,
                due,
                done: false,
                created: now,
            });
            store.save().context("保存任务失败")?;
            println!("已添加 #{id}");
        }
        Cmd::List { all, tag } => {
            let rows: Vec<&Task> = store
                .tasks
                .iter()
                .filter(|t| all || !t.done)
                .filter(|t| tag.as_ref().is_none_or(|g| t.tags.contains(g)))
                .collect();
            debug!(count = rows.len(), "过滤完成");
            if rows.is_empty() {
                println!("(没有任务)");
            }
            for t in rows {
                let mark = if t.done { "✔" } else { " " };
                let tags = t.tags.iter().map(|g| format!("#{g}")).join(" ");
                let due = t.due.map(|d| format!(" 截止{d}")).unwrap_or_default();
                let late = if !t.done && t.due.is_some_and(|d| d < now.date_naive()) {
                    " ⚠逾期"
                } else {
                    ""
                };
                println!("[{mark}] #{:<2} {}{} {tags}{late}", t.id, t.title, due);
            }
        }
        Cmd::Done { id } => {
            let task = store.find_mut(id)?;
            if task.done {
                return Err(StoreError::AlreadyDone(id).into());
            }
            task.done = true;
            info!(id, "完成任务");
            store.save().context("保存任务失败")?;
            println!("#{id} 已完成");
        }
        Cmd::Remove { id } => {
            let before = store.tasks.len();
            store.tasks.retain(|t| t.id != id);
            if store.tasks.len() == before {
                return Err(StoreError::NotFound(id).into());
            }
            warn!(id, "任务已删除（不可恢复）");
            store.save().context("保存任务失败")?;
            println!("#{id} 已删除");
        }
        Cmd::Stats => {
            let total = store.tasks.len();
            if total == 0 {
                bail!("还没有任何任务");
            }
            let done = store.tasks.iter().filter(|t| t.done).count();
            println!(
                "完成率: {done}/{total} = {:.0}%",
                done as f64 * 100.0 / total as f64
            );
            // 按标签聚合：一个任务多个标签就计入多次
            let by_tag = store
                .tasks
                .iter()
                .flat_map(|t| t.tags.iter().map(move |g| (g.as_str(), t)))
                .into_group_map();
            for (tag, ts) in by_tag.iter().sorted_by_key(|(tag, _)| **tag) {
                println!(
                    "  #{tag}: {} 个，其中 {} 个已完成",
                    ts.len(),
                    ts.iter().filter(|t| t.done).count()
                );
            }
            let overdue = store
                .tasks
                .iter()
                .filter(|t| !t.done && t.due.is_some_and(|d| d < now.date_naive()))
                .count();
            println!("逾期未完成: {overdue}");
        }
    }
    Ok(())
}

/// 执行一条“命令行”：解析 → 打开存储 → 运行。解析和运行的错误都变成 anyhow::Error。
fn run_line(args: &[&str], default_file: &Path, now: DateTime<Utc>) -> Result<()> {
    let cli = Cli::try_parse_from(std::iter::once("taskbox").chain(args.iter().copied()))?; // clap::Error 实现了 Error
    let path = cli
        .file
        .clone()
        .unwrap_or_else(|| default_file.to_path_buf());
    let mut store = Store::open(&path).with_context(|| format!("打开存储 {}", path.display()))?;
    run(cli, &mut store, now)
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .without_time()
        .with_target(false)
        .with_ansi(false)
        .with_writer(std::io::stdout)
        .init();

    // 固定“现在”，输出可复现；真实程序里这里是 Utc::now()
    let now = Utc.with_ymd_and_hms(2026, 11, 17, 8, 0, 0).unwrap();

    // 带真实参数：当真正的命令行工具用，存到临时目录
    if std::env::args().len() > 1 {
        let file = std::env::temp_dir().join("taskbox-demo.json");
        let args: Vec<String> = std::env::args().skip(1).collect();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        return run_line(&args, &file, Utc::now());
    }

    // 内置脚本：在一个私有临时目录里演示完整流程
    let dir = std::env::temp_dir().join(format!("rl-e30-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let file = dir.join("tasks.json");

    let script: &[&[&str]] = &[
        &["list"],
        &["add", "买牛奶", "#home", "#shopping", "due:2026-11-20"],
        &["add", "写周报", "#work", "due:2026-11-10"], // 已经逾期
        &["add", "给妈妈打电话", "#home"],
        &["add", "#onlytag"],                 // 标题为空 → 领域错误
        &["add", "坏日期", "due:2026-13-45"], // 日期非法 → context 错误
        &["ls"],
        &["done", "1"],
        &["done", "1"],  // 重复完成
        &["done", "99"], // 不存在
        &["ls", "--all", "--tag", "home"],
        &["stats"],
        &["rm", "2"],
        &["rm", "2"],
        &["frobnicate"], // 未知子命令 → clap 错误
    ];

    for args in script {
        println!("\n$ taskbox {}", args.join(" "));
        if let Err(e) = run_line(args, &file, now) {
            // 在应用的最外层：给人看的一行（{:#} 带完整因果链）
            let first = format!("{e:#}");
            let first = first.lines().next().unwrap_or("");
            // 也可以按领域错误分支：这里演示 downcast_ref
            let kind = match e.downcast_ref::<StoreError>() {
                Some(StoreError::NotFound(_)) => "[业务: 未找到]",
                Some(StoreError::AlreadyDone(_)) => "[业务: 重复操作]",
                Some(StoreError::EmptyTitle) => "[业务: 输入无效]",
                Some(_) => "[存储错误]",
                None => "[其它]",
            };
            println!("错误 {kind} {first}");
        }
    }

    println!("\n── 磁盘上的 JSON（serde_json 美化输出，节选前 18 行）──");
    println!(
        "{}",
        std::fs::read_to_string(&file)?.lines().take(18).join("\n")
    );

    println!("\n── 损坏的文件会得到什么错误链 ──");
    std::fs::write(&file, "{ not json")?;
    if let Err(e) = run_line(&["ls"], &file, now) {
        let shown = format!("{e:#}").replace(&dir.display().to_string(), "<TMP>");
        println!("{shown}");
    }

    std::fs::remove_dir_all(&dir).ok();
    Ok(())
}

// ───────────────────────── 测试：把命令行当函数测 ─────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed_now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 17, 8, 0, 0).unwrap()
    }

    fn temp_file(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rl-e30-test-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("t.json")
    }

    #[test]
    fn parse_title_extracts_tags_and_due() {
        let (title, tags, due) = parse_title("买牛奶 #home #home #紧急 due:2026-11-20").unwrap();
        assert_eq!(title, "买牛奶");
        assert_eq!(tags, vec!["home", "紧急"]); // unique 去重
        assert_eq!(due, NaiveDate::from_ymd_opt(2026, 11, 20));
    }

    #[test]
    fn parse_title_rejects_bad_date() {
        assert!(parse_title("x due:2026-02-30").is_err());
    }

    #[test]
    fn add_then_done_flow_and_error_downcast() {
        let f = temp_file("flow");
        run_line(&["add", "任务", "#a"], &f, fixed_now()).unwrap();
        run_line(&["done", "1"], &f, fixed_now()).unwrap();
        let err = run_line(&["done", "1"], &f, fixed_now()).unwrap_err();
        assert!(matches!(
            err.downcast_ref::<StoreError>(),
            Some(StoreError::AlreadyDone(1))
        ));
        let err = run_line(&["done", "42"], &f, fixed_now()).unwrap_err();
        assert!(matches!(
            err.downcast_ref::<StoreError>(),
            Some(StoreError::NotFound(42))
        ));
        std::fs::remove_dir_all(f.parent().unwrap()).ok();
    }

    #[test]
    fn clap_rejects_unknown_subcommand() {
        let e = Cli::try_parse_from(["taskbox", "nope"]).unwrap_err();
        assert_eq!(e.kind(), clap::error::ErrorKind::InvalidSubcommand);
    }
}
