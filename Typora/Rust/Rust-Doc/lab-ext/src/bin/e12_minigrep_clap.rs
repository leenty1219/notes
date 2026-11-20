//! # e12_minigrep_clap：用 clap + anyhow 重写第 12 章的 minigrep
//!
//! 书里手写参数解析（`env::args()` + `Config::build`）是为了学语言；
//! 真实项目几乎都用 `clap` 做命令行解析。对照 `lab/src/bin/p03_minigrep`，看看省了多少代码。
//!
//! ```text
//! cargo run -p lab-ext --bin e12_minigrep_clap -- --help
//! cargo run -p lab-ext --bin e12_minigrep_clap -- to lab/src/bin/p03_minigrep/poem.txt
//! cargo run -p lab-ext --bin e12_minigrep_clap -- -i -n to lab/src/bin/p03_minigrep/poem.txt
//! cargo run -p lab-ext --bin e12_minigrep_clap -- -c -i to lab/src/bin/p03_minigrep/poem.txt
//! cargo run -p lab-ext --bin e12_minigrep_clap -- to            # 缺参数：clap 自动给出用法并以退出码 2 结束
//! cargo run -p lab-ext --bin e12_minigrep_clap -- x nofile.txt  # anyhow 的 context 链
//! cargo test -p lab-ext --bin e12_minigrep_clap
//! ```
//!
//! ## 观察什么
//! - `--help` / `--version` 是 clap 根据结构体和文档注释自动生成的（`///` 注释会变成帮助文字）。
//! - 参数错误由 clap 处理（退出码 2，信息写到 stderr）；运行期错误由 `anyhow` 汇总（退出码 1）。
//! - 解析 + 搜索的核心函数 `search` 没有变化，说明“把逻辑与 IO 分开”的重构是值得的。
//! - 环境变量 `IGNORE_CASE` 仍然有效（这里手动读取；clap 的 `env` 特性需要额外开启 feature `env`）。
//!
//! ## 试着改改
//! 1. 给 `Cli` 加一个 `#[arg(short = 'v', long)] invert: bool`，实现“只输出不匹配的行”（grep -v）。
//! 2. 把 `file` 改成 `Vec<PathBuf>`（多个文件），遍历并给每行加上文件名前缀。
//! 3. 删掉 `#[command(version)]`，再运行 `--version`，看 clap 的报错。
//! 4. 把 `count` 的 `#[arg(short, long)]` 改成 `#[arg(short = 'n', long)]`（与 `line_number` 撞车），
//!    运行 `cargo test`：多个测试 panic，信息是 `Short option names must be unique ... '-n' is in use by both`。
//!    这就是 `cli_definition_is_valid` 自检测试的价值。

use anyhow::{Context, Result};
use clap::Parser;
use std::fs;
use std::path::PathBuf;

/// 迷你 grep：在文件里查找包含某个字符串的行
#[derive(Parser, Debug)]
#[command(version)]
struct Cli {
    /// 要搜索的字符串
    query: String,

    /// 要读取的文件
    file: PathBuf,

    /// 忽略大小写（也可以设置环境变量 IGNORE_CASE）
    #[arg(short, long)]
    ignore_case: bool,

    /// 输出行号
    #[arg(short = 'n', long)]
    line_number: bool,

    /// 只输出匹配的行数
    #[arg(short, long)]
    count: bool,
}

/// 返回 (行号从 1 开始, 行内容)
fn search<'a>(query: &str, contents: &'a str, ignore_case: bool) -> Vec<(usize, &'a str)> {
    let query = if ignore_case {
        query.to_lowercase()
    } else {
        query.to_owned()
    };
    contents
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            if ignore_case {
                line.to_lowercase().contains(&query)
            } else {
                line.contains(&query)
            }
        })
        .map(|(i, line)| (i + 1, line))
        .collect()
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let ignore_case = cli.ignore_case || std::env::var_os("IGNORE_CASE").is_some();

    let contents = fs::read_to_string(&cli.file)
        .with_context(|| format!("无法读取文件 {}", cli.file.display()))?;

    let hits = search(&cli.query, &contents, ignore_case);

    if cli.count {
        println!("{}", hits.len());
    } else {
        for (no, line) in hits {
            if cli.line_number {
                println!("{no}: {line}");
            } else {
                println!("{line}");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    const TEXT: &str = "Rust:\nsafe, fast, productive.\nPick three.\nTrust me.";

    #[test]
    fn case_sensitive() {
        assert_eq!(search("rust", TEXT, false), [(4, "Trust me.")]);
    }

    #[test]
    fn case_insensitive_with_line_numbers() {
        assert_eq!(search("RUST", TEXT, true), [(1, "Rust:"), (4, "Trust me.")]);
    }

    // clap 提供的“自检”：参数定义有冲突（比如重复的短选项）时，这个测试会失败
    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn parses_flags() {
        let cli = Cli::try_parse_from(["prog", "-i", "-n", "to", "a.txt"]).unwrap();
        assert!(cli.ignore_case && cli.line_number && !cli.count);
        assert_eq!(cli.query, "to");
    }

    #[test]
    fn missing_file_is_a_parse_error() {
        assert!(Cli::try_parse_from(["prog", "to"]).is_err());
    }
}
