//! # e06 · clap derive：子命令、参数、环境变量、枚举值，全部用“脚本化命令行”演示
//!
//! 运行：`cargo run -p lab-ext --bin e06_clap_derive`
//! 想用真实命令行玩：`cargo run -p lab-ext --bin e06_clap_derive -- add 买牛奶 --tag home -p high`
//! （带参数时程序直接解析真实的 `std::env::args()`；不带参数则跑内置脚本）
//!
//! 观察什么：
//! - `#[derive(Parser)]` 把 struct 变成命令行解析器；`#[derive(Subcommand)]` 把 enum 变成子命令；
//!   `#[derive(ValueEnum)]` 让参数只接受若干固定取值（并自动出现在 --help 和补全里）；
//! - `Cli::try_parse_from([...])` 不退出进程、不读真实参数，非常适合写测试；
//!   对比 `Cli::parse()`：出错时直接打印并 `exit(2)`，`--help` 则 `exit(0)`；
//! - `--help` / `--version` 在 try_parse_from 里表现为一个 `Err`，其 `kind()` 是 `DisplayHelp` / `DisplayVersion`；
//! - `env = "..."` 让参数可以从环境变量取值（需要 clap 的 `env` 特性，本仓库已开启）；
//!   优先级：命令行 > 环境变量 > default_value；
//! - 校验错误（缺参数、冲突、取值非法）都有明确的 `ErrorKind`，错误信息还会给出 “did you mean” 建议。
//!
//! 试着改改：
//! 1. 把 `Priority::Critical` 上的 `#[value(name = "urgent", ...)]` 删掉，再运行，
//!    观察 `--priority urgent` 变成 `invalid value`，要写 `critical` 才行；
//! 2. 把 `AddArgs::title` 从 `String` 改成 `Option<String>`，观察 `add` 不带标题时不再报错；
//! 3. 删掉 `verbose` 上的 `global = true` 再试 `list -v`，观察 `unexpected argument '-v' found`；
//! 4. 在 `Cli` 里再加一个 `#[arg(short = 'v')] extra: bool`，运行时 `debug_assert()` 会 panic：
//!    `Short option names must be unique for each argument, but '-v' is in use by both ...`。

use clap::{ArgAction, Args, CommandFactory, Parser, Subcommand, ValueEnum, error::ErrorKind};
use std::path::PathBuf;

/// 一个迷你任务管理器：taskbox
///
/// 这里的文档注释（三斜线）会成为 --help 的“about”文字。
#[derive(Parser, Debug)]
#[command(name = "taskbox", version = "1.2.3", propagate_version = true)]
#[command(arg_required_else_help = true)] // 什么参数都没给时，打印 help 而不是报错
struct Cli {
    /// 可重复：-v / -vv / -vvv，用于日志详细程度
    #[arg(short, long, action = ArgAction::Count, global = true)]
    verbose: u8,

    /// 数据目录；可被环境变量 TASKBOX_DIR 设置
    #[arg(long, env = "TASKBOX_DIR", default_value = "./tasks", global = true)]
    dir: PathBuf,

    /// 输出格式
    #[arg(long, value_enum, default_value_t = Format::Text, global = true)]
    format: Format,

    #[command(subcommand)]
    command: Cmd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Format {
    Text,
    Json,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Priority {
    Low,
    Normal,
    High,
    /// 单个取值可以改名、加别名
    #[value(name = "urgent", alias = "!!")]
    Critical,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// 新增任务
    Add(AddArgs),

    /// 列出任务
    #[command(visible_alias = "ls")] // `taskbox ls` 等价于 `taskbox list`
    List {
        /// 包含已完成的
        #[arg(short, long)]
        all: bool,
        /// 只看某标签；可重复：--tag a --tag b
        #[arg(long)]
        tag: Vec<String>,
    },

    /// 标记完成（可传多个编号）
    Done {
        /// 任务编号；至少一个，用空格分隔
        #[arg(required = true, num_args = 1..)]
        ids: Vec<u32>,
    },

    /// 导出：展示 conflicts_with / requires / 参数组
    Export(ExportArgs),

    /// 配置（嵌套子命令）
    #[command(subcommand)]
    Config(ConfigCmd),

    /// 运行外部命令，`--` 之后的内容原样透传
    Run {
        /// 要执行的命令及其参数
        #[arg(last = true)]
        cmd: Vec<String>,
    },
}

#[derive(Args, Debug)]
struct AddArgs {
    /// 任务标题（位置参数，必填）
    title: String,

    /// 优先级
    #[arg(short, long, value_enum, default_value_t = Priority::Normal)]
    priority: Priority,

    /// 标签，逗号分隔：--tags a,b,c
    #[arg(long, value_delimiter = ',')]
    tags: Vec<String>,

    /// 预计耗时（分钟），1..=480，用 value_parser 校验范围
    #[arg(long, value_parser = clap::value_parser!(u16).range(1..=480))]
    minutes: Option<u16>,

    /// 键值对：--meta owner=sui；自定义解析函数
    #[arg(long, value_parser = parse_kv, value_name = "KEY=VALUE")]
    meta: Vec<(String, String)>,
}

/// 自定义 value_parser：返回 Result<T, 能转成 Box<dyn Error> 的东西>
fn parse_kv(s: &str) -> Result<(String, String), String> {
    s.split_once('=')
        .filter(|(k, _)| !k.is_empty())
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .ok_or_else(|| format!("`{s}` 不是 KEY=VALUE 形式"))
}

#[derive(Args, Debug)]
#[command(group(clap::ArgGroup::new("dest").required(true).args(["stdout", "file"])))]
struct ExportArgs {
    /// 输出到标准输出
    #[arg(long)]
    stdout: bool,
    /// 输出到文件
    #[arg(long, value_name = "PATH")]
    file: Option<PathBuf>,
    /// 压缩（只有写文件时才有意义，所以 requires）
    #[arg(long, requires = "file")]
    gzip: bool,
    /// 与 --gzip 互斥
    #[arg(long, conflicts_with = "gzip")]
    plain: bool,
    /// 压缩级别，只有 --gzip 存在才允许（requires 指向一个普通参数）
    #[arg(long, requires = "gzip")]
    level: Option<u8>,
}

#[derive(Subcommand, Debug)]
enum ConfigCmd {
    /// 读取
    Get { key: String },
    /// 设置
    Set { key: String, value: String },
}

fn step(title: &str) {
    println!("\n── {title} ──");
}

/// 脚本化地解析一条命令行并报告：成功打印 Debug，失败打印 ErrorKind 和信息的第一行。
fn try_it(args: &[&str]) {
    println!("$ taskbox {}", args.join(" "));
    // try_parse_from 的第一个元素是程序名（argv[0]），所以前面补一个 "taskbox"
    match Cli::try_parse_from(std::iter::once("taskbox").chain(args.iter().copied())) {
        Ok(cli) => println!("  OK: {:?}", cli),
        Err(e) => {
            let first_line = e.to_string();
            let first_line = first_line.lines().next().unwrap_or("");
            // kind() 可以用来分流：帮助/版本是“正常退出”，其余是真错误
            let tag = match e.kind() {
                ErrorKind::DisplayHelp => "帮助(正常)",
                ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => "无参数时显示帮助",
                ErrorKind::DisplayVersion => "版本(正常)",
                _ => "错误",
            };
            println!("  {tag} kind={:?}\n  首行: {first_line}", e.kind());
        }
    }
}

fn main() {
    // 带真实参数时：当普通 CLI 用（parse 出错会直接 exit(2)）
    if std::env::args().len() > 1 {
        let cli = Cli::parse();
        println!("{cli:#?}");
        return;
    }

    // 开发期自检：检查属性是否冲突（短名重复、requires 指向不存在的参数等）。
    // 仅 debug 构建里 clap 才会自动检查，主动调用一次是良好的测试习惯。
    Cli::command().debug_assert();

    step("1. 基本：子命令 + 位置参数 + 默认值");
    // 这一步先清掉环境变量，保证演示可复现（edition 2024 起 remove_var / set_var 是 unsafe）
    // SAFETY: 此时程序只有一个线程，没有别的线程在读写环境变量。
    unsafe { std::env::remove_var("TASKBOX_DIR") };
    try_it(&["add", "买牛奶"]);

    step("2. 短/长选项、枚举值、别名");
    try_it(&[
        "add",
        "写报告",
        "-p",
        "high",
        "--tags",
        "work,urgent",
        "--minutes",
        "90",
    ]);
    try_it(&["add", "x", "--priority", "urgent"]);
    try_it(&["add", "x", "--priority", "!!"]); // alias
    try_it(&["add", "x", "-p=low"]);

    step("3. 校验失败：枚举取值 / 范围 / 自定义解析器");
    try_it(&["add", "x", "--priority", "urgnt"]); // 拼错：会给 did you mean 提示
    try_it(&["add", "x", "--minutes", "0"]);
    try_it(&["add", "x", "--minutes", "abc"]);
    try_it(&["add", "x", "--meta", "owner=sui", "--meta", "env=prod"]);
    try_it(&["add", "x", "--meta", "oops"]);

    step("4. 缺参数 / 未知参数 / 未知子命令");
    try_it(&["add"]);
    try_it(&["add", "x", "--wat"]);
    try_it(&["ad", "x"]); // 拼错子命令：会建议 add
    try_it(&["done"]);
    try_it(&["done", "1", "2", "x"]);

    step("5. 全局参数 global + 计数 + 可重复");
    try_it(&["list", "-vv", "--tag", "a", "--tag", "b"]);
    try_it(&["-v", "ls", "-a", "--format", "json"]); // 全局参数放在子命令前后都行
    try_it(&["done", "3", "5", "8"]);

    step("6. 环境变量：命令行 > 环境变量 > 默认值");
    // SAFETY: 同上，单线程。
    unsafe { std::env::set_var("TASKBOX_DIR", "/tmp/from-env") };
    try_it(&["list"]); // 取环境变量
    try_it(&["list", "--dir", "/tmp/from-cli"]); // 命令行覆盖环境变量
    unsafe { std::env::remove_var("TASKBOX_DIR") };
    try_it(&["list"]); // 回到默认值

    step("7. ArgGroup / requires / conflicts_with");
    try_it(&["export"]); // 组要求至少给一个目的地
    try_it(&["export", "--stdout"]);
    try_it(&["export", "--stdout", "--file", "a.json"]); // 同组默认互斥
    try_it(&["export", "--file", "a.json", "--gzip"]);
    // 注意：这一条居然通过了！gzip 的 requires = "file"，但 file 属于参数组 dest，
    // 而 --stdout 已经让整个组 dest 处于“满足”状态，clap 就把 requires 也放过了（本仓库 clap 4.6 实测）。
    // 想要严格的依赖，请让 requires 指向不在任何组里的参数，如下一条的 --level → --gzip。
    try_it(&["export", "--stdout", "--gzip"]);
    try_it(&["export", "--stdout", "--level", "3"]); // level requires gzip → 报错
    try_it(&["export", "--file", "a", "--gzip", "--level", "3"]);
    try_it(&["export", "--file", "a", "--gzip", "--plain"]); // 冲突

    step("8. 嵌套子命令 / 透传 `--`");
    try_it(&["config", "set", "editor", "vim"]);
    try_it(&["config", "get"]);
    try_it(&["run", "--", "ls", "-la", "--color=auto"]);

    step("9. --help / --version 在 try_parse_from 里是 Err(DisplayHelp/Version)");
    try_it(&["--version"]);
    try_it(&["add", "--version"]); // propagate_version = true：子命令也有
    try_it(&[]); // arg_required_else_help
    // 真实 --help 的完整文本（节选）：
    let err = Cli::try_parse_from(["taskbox", "add", "--help"]).unwrap_err();
    println!("\n--- add --help 全文 ---\n{err}");

    step("10. 从 Cli::command() 拿到底层 Command（做补全、手册、测试时用）");
    let cmd = Cli::command();
    let subs: Vec<&str> = cmd.get_subcommands().map(|s| s.get_name()).collect();
    println!("子命令: {subs:?}");
    println!("程序名: {}  版本: {:?}", cmd.get_name(), cmd.get_version());
}
