//! 命令解析：把 `["add", "买牛奶", "-p", "high"]` 变成 `Command` 枚举。
//!
//! 手写解析是为了展示迭代器（`next()` / `by_ref()`）、`let else`、`matches!`。
//! 真实项目通常直接用 clap（见 lab-ext 的 e* 演示）。

use super::error::{Result, TodoError};
use super::model::{Priority, Task};

/// `list` 的筛选条件。一个 struct 装全部条件，比一堆 bool 参数清楚
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Filter {
    /// 默认只显示未完成；`--all` 连已完成的一起显示
    pub include_done: bool,
    /// `--done`：只看已完成
    pub only_done: bool,
    pub tag: Option<String>,
    pub min_priority: Option<Priority>,
}

impl Filter {
    /// 把条件变成闭包。`impl Fn(&Task) -> bool + 'a` 借用着 self 里的 tag，
    /// 不需要克隆字符串。
    pub fn predicate(&self) -> impl Fn(&Task) -> bool + '_ {
        move |t| {
            let state_ok = if self.only_done {
                t.done
            } else {
                self.include_done || !t.done
            };
            let tag_ok = self
                .tag
                .as_deref()
                .is_none_or(|want| t.tags.iter().any(|x| x == want));
            let pri_ok = self.min_priority.is_none_or(|min| t.priority >= min);
            state_ok && tag_ok && pri_ok
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Add {
        title: String,
        priority: Priority,
        tags: Vec<String>,
    },
    List(Filter),
    Done(u32),
    Undo(u32),
    Remove(u32),
    Edit {
        id: u32,
        title: String,
    },
    Stats,
    ClearDone,
    Help,
}

impl Command {
    /// 这个命令会修改数据吗？（决定要不要落盘）
    pub fn is_mutating(&self) -> bool {
        matches!(
            self,
            Command::Add { .. }
                | Command::Done(_)
                | Command::Undo(_)
                | Command::Remove(_)
                | Command::Edit { .. }
                | Command::ClearDone
        )
    }

    /// 参数用泛型 `S: AsRef<str>`：`&[String]`、`&[&str]` 都能传
    pub fn parse<S: AsRef<str>>(args: &[S]) -> Result<Command> {
        let mut it = args.iter().map(AsRef::as_ref);
        let Some(name) = it.next() else {
            return Err(TodoError::usage("缺少命令（试试 help）"));
        };
        match name {
            "add" | "a" => parse_add(it),
            "list" | "ls" | "l" => parse_list(it),
            "done" | "d" => Ok(Command::Done(one_id(it, "done")?)),
            "undo" | "u" => Ok(Command::Undo(one_id(it, "undo")?)),
            "rm" | "remove" => Ok(Command::Remove(one_id(it, "rm")?)),
            "edit" | "e" => {
                let id = parse_id(
                    it.next()
                        .ok_or_else(|| TodoError::usage("edit 需要 <id> <新标题>"))?,
                )?;
                let title = join_words(it);
                if title.is_empty() {
                    return Err(TodoError::usage("edit 需要新标题"));
                }
                Ok(Command::Edit { id, title })
            }
            "stats" => Ok(Command::Stats),
            "clear-done" | "clear" => Ok(Command::ClearDone),
            "help" | "-h" | "--help" => Ok(Command::Help),
            other => Err(TodoError::usage(format!(
                "不认识的命令 `{other}`（试试 help）"
            ))),
        }
    }
}

fn join_words<'a>(words: impl Iterator<Item = &'a str>) -> String {
    words.collect::<Vec<_>>().join(" ")
}

fn parse_id(s: &str) -> Result<u32> {
    s.trim_start_matches('#')
        .parse()
        .map_err(|source| TodoError::BadId {
            text: s.to_string(),
            source,
        })
}

fn one_id<'a>(mut it: impl Iterator<Item = &'a str>, cmd: &str) -> Result<u32> {
    let id = it
        .next()
        .ok_or_else(|| TodoError::usage(format!("{cmd} 需要一个 <id>")))?;
    if it.next().is_some() {
        return Err(TodoError::usage(format!("{cmd} 只接受一个 <id>")));
    }
    parse_id(id)
}

/// 选项后面必须跟一个值；没有就报用法错误
fn flag_value<'a>(it: &mut impl Iterator<Item = &'a str>, flag: &str) -> Result<&'a str> {
    it.next()
        .ok_or_else(|| TodoError::usage(format!("{flag} 后面需要一个值")))
}

fn parse_add<'a>(mut it: impl Iterator<Item = &'a str>) -> Result<Command> {
    let mut priority = Priority::default();
    let mut tags: Vec<String> = Vec::new();
    let mut words: Vec<&str> = Vec::new();

    // 注意：这里用 `while let` 手动 next()，因为 -p/-t 还要继续从同一个迭代器取值
    while let Some(arg) = it.next() {
        match arg {
            "-p" | "--priority" => priority = flag_value(&mut it, arg)?.parse()?,
            "-t" | "--tag" => {
                let tag = flag_value(&mut it, arg)?;
                if tag.is_empty() || tag.contains(|c: char| c == ',' || c.is_whitespace()) {
                    return Err(TodoError::usage(format!(
                        "标签 `{tag}` 不能为空，也不能含逗号/空白"
                    )));
                }
                tags.push(tag.to_string());
            }
            word => words.push(word),
        }
    }

    let title = words.join(" ");
    if title.trim().is_empty() {
        return Err(TodoError::usage(
            "add 需要标题，例如：add 买牛奶 -p high -t life",
        ));
    }
    Ok(Command::Add {
        title,
        priority,
        tags,
    })
}

fn parse_list<'a>(mut it: impl Iterator<Item = &'a str>) -> Result<Command> {
    let mut filter = Filter::default();
    while let Some(arg) = it.next() {
        match arg {
            "--all" | "-a" => filter.include_done = true,
            "--done" => filter.only_done = true,
            "--tag" | "-t" => filter.tag = Some(flag_value(&mut it, arg)?.to_string()),
            "--min" | "-p" => filter.min_priority = Some(flag_value(&mut it, arg)?.parse()?),
            other => return Err(TodoError::usage(format!("list 不认识的选项 `{other}`"))),
        }
    }
    Ok(Command::List(filter))
}

/// 像 shell 一样切分一行：空白分隔，`"双引号"` / `'单引号'` 包住的部分算一个参数。
/// 只在 REPL 和演示脚本里用（真正的命令行由 shell 替我们切好了）。
pub fn split_line(line: &str) -> Result<Vec<String>> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut in_token = false; // 区分"空串参数 ''"和"没有参数"
    let mut quote: Option<char> = None;

    for c in line.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => cur.push(c),
            (None, '"' | '\'') => {
                quote = Some(c);
                in_token = true;
            }
            (None, c) if c.is_whitespace() => {
                if in_token {
                    args.push(std::mem::take(&mut cur));
                    in_token = false;
                }
            }
            (None, c) => {
                cur.push(c);
                in_token = true;
            }
        }
    }
    if quote.is_some() {
        return Err(TodoError::usage("引号没有闭合"));
    }
    if in_token {
        args.push(cur);
    }
    Ok(args)
}

pub const HELP: &str = "\
命令：
  add <标题...> [-p low|normal|high] [-t 标签]...   新增任务
  list [--all] [--done] [-t 标签] [--min 优先级]    列出任务（默认只列未完成）
  done <id>        标记完成          undo <id>   取消完成
  edit <id> <新标题...>              rm <id>     删除
  stats            统计              clear-done  删除所有已完成
  help             显示本帮助";
