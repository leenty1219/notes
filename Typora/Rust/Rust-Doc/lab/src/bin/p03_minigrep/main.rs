//! # p03_minigrep：第 12 章的旗舰程序（一个迷你 grep）
//!
//! ```text
//! cargo run -p lab --bin p03_minigrep -- <query> <file> [-i]
//! cargo run -p lab --bin p03_minigrep -- to lab/src/bin/p03_minigrep/poem.txt
//! cargo run -p lab --bin p03_minigrep -- -i to lab/src/bin/p03_minigrep/poem.txt         # 忽略大小写：多出 "To tell..." 和 "To an..." 两行
//! IGNORE_CASE=1 cargo run -p lab --bin p03_minigrep -- to lab/src/bin/p03_minigrep/poem.txt
//! cargo test -p lab --bin p03_minigrep
//! ```
//!
//! ## 目录结构（对应书里 “拆成 main.rs + lib.rs” 的思路）
//! 书里把逻辑放进 `src/lib.rs`，`main.rs` 只做参数解析和错误处理。
//! 这里为了不动 `lab` 这个 package 的结构，用 “bin 目录 + 子模块” 复刻同样的分层：
//!
//! ```text
//! p03_minigrep/
//! ├── main.rs     入口：解析参数 -> 调用 run -> 错误打印到 stderr 并以非 0 退出
//! ├── config.rs   Config 与 Config::build（返回 Result，不 panic）
//! ├── search.rs   纯函数 search / search_case_insensitive（带单元测试，TDD 的产物）
//! └── poem.txt    示例文本
//! ```
//!
//! ## 观察什么
//! - 命中的行打印到 **stdout**，错误信息打印到 **stderr**（`eprintln!`）：
//!   `cargo run ... > out.txt` 时错误仍会显示在屏幕上，而匹配结果进文件。
//! - 退出码：成功 0，参数错误/读文件失败 1（`echo $?` 查看）。
//! - `Config::build` 接收 `impl Iterator<Item = String>`，这是第 13 章用迭代器去掉 `clone` 之后的版本；
//!   第 12 章的 “切片 + clone” 版本在 docs/ch12-io-project.md 里一步步演化。
//!
//! ## 试着改改
//! 1. 不带参数运行，观察 `Problem parsing arguments: ...` 出现在 stderr，退出码是 1。
//! 2. 给一个不存在的文件，观察 `Application error: ...`（`?` 把 io::Error 装进 `Box<dyn Error>`）。
//! 3. 把 `search.rs` 里 `search` 的 `contains` 改成 `starts_with`，跑 `cargo test`，看哪个测试失败。
//! 4. 在 `Config` 里加一个 `line_numbers: bool` 字段并支持 `-n`，让输出带行号；先写测试再写实现（TDD）。
//! 5. 故意把 `run` 的返回类型改成 `Result<(), String>`，观察 `?` 处的 E0277（String 无法从 io::Error 转换）。

mod config;
mod search;

use config::Config;
use std::error::Error;
use std::{env, fs, process};

fn main() {
    // env::args() 本身就是迭代器，直接交给 build，所有权也一并转移，无需 clone
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        // 错误走 stderr，让管道/重定向不会把它混进正常输出
        eprintln!("Problem parsing arguments: {err}");
        eprintln!("用法: p03_minigrep [-i] <query> <file>");
        process::exit(1);
    });

    if let Err(e) = run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}

/// 业务入口：读文件、搜索、打印。出错时把错误用 `?` 往上抛给 main。
fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(&config.file_path)?;

    let results = if config.ignore_case {
        search::search_case_insensitive(&config.query, &contents)
    } else {
        search::search(&config.query, &contents)
    };

    for line in results {
        println!("{line}");
    }
    Ok(())
}
