//! p08：命令行待办管理器（纯标准库，旗舰小项目）
//!
//! 运行（在仓库根目录）：
//!   cargo run -p lab --bin p08_todo_cli                       # 默认：脚本化演示，不读 stdin
//!   cargo run -p lab --bin p08_todo_cli -- --demo             # 同上
//!   cargo run -p lab --bin p08_todo_cli -- add 买牛奶 -p high -t life
//!   cargo run -p lab --bin p08_todo_cli -- list --all
//!   cargo run -p lab --bin p08_todo_cli -- --file /tmp/my.todo add "写周报"
//!   cargo run -p lab --bin p08_todo_cli -- --repl             # 交互：一行一条命令，空行/EOF 退出
//!   cargo test -p lab --bin p08_todo_cli                      # 里面有几个单元测试
//!
//! 直接带命令运行时，数据存在 `<系统临时目录>/rust-lab-todo/todos.txt`
//! （或 `--file` 指定的路径），多次运行之间会保留。演示模式用独立临时目录，结束后清理。
//!
//! 这个程序把前面章节的东西串了起来：
//! - 模块拆分：`error` / `model` / `store` / `command`，各管一件事（ch07）
//! - struct + enum + `match` + 枚举上的方法（ch05/ch06）
//! - 错误枚举 + `Display` + `Error::source` + `From`/`?` + `map_err` 闭包（ch09，x01 §12）
//! - trait `Store` + 泛型 `App<S: Store>` + 内存实现做测试缝（ch10，x01 §11）
//! - 闭包做筛选条件，`impl Iterator` 返回值，`fold` / `filter` / `position`（ch13）
//! - `std::fs` 原子写入（临时文件 + rename）、`std::fmt::Write`（x02）
//!
//! 观察要点：
//! - 演示输出里 `==` 开头的是步骤标题，`>` 开头的是"用户敲的命令"，其余是程序的回应；
//! - 第 7 步故意触发几种错误，看 `Display` 的措辞与 `source()` 链；
//! - 第 8 步重新打开文件，数据还在；第 9 步把文件弄坏，看带行号的错误。
//!
//! 试着改改：
//! 1. 在 `model.rs` 的 `Priority` 里调换 `Low` 和 `High` 的声明顺序，再运行：
//!    `--min` 筛选和统计的行为会变（派生的 Ord 跟声明顺序走）。
//! 2. 在 `command.rs` 的 `Command::parse` 里，删掉某个 `match` 分支（例如 `"stats"`）：
//!    `parse` 本身仍能编译（有 `other` 兜底）；但如果你在 `App::execute` 里删掉对应分支，
//!    会得到 E0004（non-exhaustive patterns）——编译器逼你处理每个命令。
//! 3. 把 `App::execute` 里 `self.store.save(&self.list)?` 那行注释掉：
//!    演示第 8 步重新打开后数据就丢了，说明"落盘"是显式的一步。
//! 4. 把 `FileStore` 换成 `MemStore`（见 `demo` 末尾的第 10 步写法），业务代码一行不用改——这就是 trait 的价值。
//! 5. 在 `error.rs` 的 `TodoError` 里加一个变体但不处理 `Display`：E0004。

mod command;
mod error;
mod model;
mod store;

use std::fmt::Write as _;
use std::io::{self, BufRead, IsTerminal, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use command::{Command, Filter, HELP, split_line};
use error::{Result, TodoError};
use model::{Priority, TodoList};
use store::{FileStore, MemStore, Store};

/// 应用状态：存储 + 内存里的列表。泛型 `S` 让它既能配文件也能配内存。
struct App<S: Store> {
    store: S,
    list: TodoList,
}

impl<S: Store> App<S> {
    fn open(store: S) -> Result<Self> {
        let list = store.load()?;
        Ok(App { store, list })
    }

    /// 执行一条命令，返回要显示给用户的文本（不直接 println，方便测试）
    fn execute(&mut self, cmd: Command) -> Result<String> {
        let mutating = cmd.is_mutating();
        let out = match cmd {
            Command::Add {
                title,
                priority,
                tags,
            } => {
                let id = self.list.add(title, priority, tags);
                format!("已添加 #{id}")
            }
            Command::List(filter) => self.render_list(&filter),
            Command::Done(id) => {
                let t = self.list.set_done(id, true)?;
                format!("完成 #{}：{}", t.id, t.title)
            }
            Command::Undo(id) => {
                let t = self.list.set_done(id, false)?;
                format!("重新打开 #{}：{}", t.id, t.title)
            }
            Command::Remove(id) => {
                let t = self.list.remove(id)?;
                format!("已删除 #{}：{}", t.id, t.title)
            }
            Command::Edit { id, title } => {
                let t = self.list.rename(id, title)?;
                format!("已改名 #{}：{}", t.id, t.title)
            }
            Command::Stats => self.render_stats(),
            Command::ClearDone => {
                let n = self.list.clear_done();
                format!("清理了 {n} 个已完成任务")
            }
            Command::Help => HELP.to_string(),
        };
        if mutating {
            self.store.save(&self.list)?;
        }
        Ok(out)
    }

    fn render_list(&self, filter: &Filter) -> String {
        // 先收集成 Vec 再排序：高优先级在前，同优先级按 id
        let mut rows: Vec<_> = self.list.select(filter.predicate()).collect();
        if rows.is_empty() {
            return "（没有符合条件的任务）".to_string();
        }
        rows.sort_by_key(|t| (std::cmp::Reverse(t.priority), t.id));

        // 表头用 ASCII；标题放最后一列：Rust 的 `{:<8}` 按"字符数"补空格，而中文字符在终端里占 2 格，
        // 放在中间会让后面的列对不齐。
        let mut out = String::new();
        let _ = writeln!(
            out,
            "{:>4}  {:<4} {:<7} {:<12} TITLE",
            "ID", "DONE", "PRIO", "TAGS"
        );
        for t in rows {
            let mark = if t.done { "[x]" } else { "[ ]" };
            let tags = t.tags.join(",");
            let _ = writeln!(
                out,
                "{:>4}  {:<4} {:<7} {:<12} {}",
                format!("#{}", t.id),
                mark,
                t.priority,
                tags,
                t.title
            );
        }
        out.trim_end().to_string()
    }

    fn render_stats(&self) -> String {
        let s = self.list.stats();
        let mut out = format!(
            "共 {} 个，已完成 {}，未完成 {}",
            s.total,
            s.done,
            s.total - s.done
        );
        for (p, n) in Priority::ALL.iter().zip(s.open_by_priority) {
            let _ = write!(out, "\n  未完成 {p:<6}: {n}");
        }
        out
    }
}

/// 解析并执行一行（演示脚本 / REPL 用）
fn run_line<S: Store>(app: &mut App<S>, line: &str) -> Result<String> {
    let args = split_line(line)?;
    app.execute(Command::parse(&args)?)
}

/// 打印一条错误及其 `source()` 链
fn print_error(e: &TodoError) {
    use std::error::Error;
    println!("错误：{e}");
    let mut cur = e.source();
    while let Some(inner) = cur {
        println!("  ↳ 原因：{inner}");
        cur = inner.source();
    }
}

// ───────────────────────── 演示 ─────────────────────────

fn step(title: &str) {
    println!("\n== {title} ==");
}

fn say<S: Store>(app: &mut App<S>, line: &str) {
    println!("> {line}");
    match run_line(app, line) {
        Ok(out) => println!("{out}"),
        Err(e) => print_error(&e),
    }
}

fn demo() -> Result<()> {
    // 独立临时目录：含进程 id，避免和别的运行冲突；结束后整个删掉
    let dir = std::env::temp_dir().join(format!("rust-lab-todo-demo-{}", std::process::id()));
    let file = dir.join("todos.txt");

    step("1. 新增任务（存储文件：<临时目录>/todos.txt）");
    let mut app = App::open(FileStore::new(&file))?;
    for line in [
        "add 写完 Rust 手册 -p high -t rust -t docs",
        "add 买牛奶 -t life",
        "add '整理 Xcode 项目' -p low",
        "add 给 p08 加测试 -p h -t rust",
    ] {
        say(&mut app, line);
    }

    step("2. 列表（默认只显示未完成，高优先级在前）");
    say(&mut app, "list");

    step("3. 完成 / 改名");
    say(&mut app, "done 1");
    say(&mut app, "edit 2 买燕麦奶");

    step("4. 筛选：--all / --tag / --min");
    say(&mut app, "list --all");
    say(&mut app, "list --tag rust");
    say(&mut app, "list --min normal");
    say(&mut app, "list --done");

    step("5. 统计");
    say(&mut app, "stats");

    step("6. 删除 + 清理已完成；id 不会被复用");
    say(&mut app, "rm 3");
    say(&mut app, "clear-done");
    say(&mut app, "add 新任务");
    say(&mut app, "list --all");

    step("7. 故意触发错误");
    say(&mut app, "done 99");
    say(&mut app, "done abc");
    say(&mut app, "add");
    say(&mut app, "add 标题 -p urgent");
    say(&mut app, "frobnicate");
    say(&mut app, "add 'oops");

    step("8. 重新打开存储文件：数据还在");
    drop(app); // 丢掉旧状态，证明下面的数据确实来自磁盘
    let mut app = App::open(FileStore::new(&file))?;
    say(&mut app, "list --all");
    println!("--- 存储文件内容（TAB 显示为 →）---");
    let text = std::fs::read_to_string(&file).map_err(TodoError::io(&file))?;
    println!("{}", text.trim_end().replace('\t', "→"));

    step("9. 文件被改坏：带行号的错误");
    std::fs::write(
        &file,
        "#todo v1 next=3\n1\t0\thigh\t\t正常行\n2\tX\tlow\t\t坏行\n",
    )
    .map_err(TodoError::io(&file))?;
    if let Err(e) = App::open(FileStore::new(&file)) {
        print_error(&e);
    }

    step("10. 换成内存存储：业务代码一行不改");
    let mut mem_app = App::open(MemStore::new())?;
    say(&mut mem_app, "add 只存在于内存里 -t test");
    say(&mut mem_app, "list");

    cleanup(&dir);
    println!(
        "\n演示结束，临时目录已清理。想要持久使用：cargo run -p lab --bin p08_todo_cli -- add 买牛奶"
    );
    Ok(())
}

fn cleanup(dir: &Path) {
    // 清理失败不影响演示结果，但要说出来，不要悄悄吞掉
    if let Err(e) = std::fs::remove_dir_all(dir) {
        eprintln!("警告：清理 {} 失败：{e}", dir.display());
    }
}

// ───────────────────────── 入口 ─────────────────────────

fn default_store_path() -> PathBuf {
    std::env::temp_dir().join("rust-lab-todo").join("todos.txt")
}

/// 取出 `--file <path>`（连同它的值）。返回 `Ok(None)` 表示没给。
fn take_file_option(args: &mut Vec<String>) -> Result<Option<PathBuf>> {
    let Some(pos) = args.iter().position(|a| a == "--file") else {
        return Ok(None);
    };
    if pos + 1 >= args.len() {
        return Err(TodoError::usage("--file 后面需要路径"));
    }
    let path = args.remove(pos + 1); // 先删后面的，再删前面的，下标才不会错位
    args.remove(pos);
    Ok(Some(PathBuf::from(path)))
}

fn repl(path: PathBuf) -> Result<()> {
    let mut app = App::open(FileStore::new(&path))?;
    let stdin = io::stdin();
    // 只有真人在终端里才打提示符；管道输入（`echo list | ...`）保持安静
    let interactive = stdin.is_terminal();
    println!("存储文件：{}（空行或 Ctrl-D 退出）", path.display());
    loop {
        if interactive {
            print!("todo> ");
            let _ = io::stdout().flush();
        }
        let mut line = String::new();
        let n = stdin
            .lock()
            .read_line(&mut line)
            .map_err(TodoError::io(Path::new("<stdin>")))?;
        if n == 0 || line.trim().is_empty() {
            break;
        }
        match run_line(&mut app, line.trim()) {
            Ok(out) => println!("{out}"),
            Err(e) => print_error(&e),
        }
    }
    Ok(())
}

fn real_main() -> Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let file = take_file_option(&mut args)?;
    let path = file.clone().unwrap_or_else(default_store_path);

    match args.first().map(String::as_str) {
        None | Some("--demo") => demo(),
        Some("--repl") => repl(path),
        Some(_) => {
            let cmd = Command::parse(&args)?;
            let mut app = App::open(FileStore::new(&path))?;
            println!("{}", app.execute(cmd)?);
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    match real_main() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            // 面向用户的程序：不要 `main() -> Result`（那样输出的是 Debug 格式，很难看）
            print_error(&e);
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App<MemStore> {
        App::open(MemStore::new()).unwrap()
    }

    #[test]
    fn add_and_list() {
        let mut app = app();
        run_line(&mut app, "add 写代码 -p high -t rust").unwrap();
        let out = run_line(&mut app, "list").unwrap();
        assert!(out.contains("写代码"));
        assert!(out.contains("high"));
    }

    #[test]
    fn ids_are_not_reused() {
        let mut app = app();
        run_line(&mut app, "add a").unwrap();
        run_line(&mut app, "rm 1").unwrap();
        assert_eq!(run_line(&mut app, "add b").unwrap(), "已添加 #2");
    }

    #[test]
    fn unknown_id_is_an_error() {
        let mut app = app();
        assert!(matches!(
            run_line(&mut app, "done 7"),
            Err(TodoError::NotFound(7))
        ));
    }

    #[test]
    fn mem_store_round_trip() {
        let mut app = app();
        run_line(&mut app, "add '带 空格\\的标题' -t x").unwrap();
        let again = App::open(MemStore::new()).unwrap();
        assert!(again.list.tasks().is_empty());
        // 同一个 store 重新 load：编码/解码是对称的
        let text = store::encode(&app.list);
        assert_eq!(store::decode(&text).unwrap(), app.list);
    }

    #[test]
    fn split_line_handles_quotes() {
        assert_eq!(
            split_line(r#"add "a b" 'c d' e"#).unwrap(),
            ["add", "a b", "c d", "e"]
        );
        assert!(split_line("add 'x").is_err());
    }
}
