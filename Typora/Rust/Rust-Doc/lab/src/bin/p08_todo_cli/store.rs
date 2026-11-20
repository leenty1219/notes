//! 存储层：`Store` trait + 文件实现 + 内存实现。
//!
//! 为什么要 trait？—— "测试缝"（testing seam）。`App<S: Store>` 只依赖接口，
//! 演示/单元测试里换成 `MemStore`，不碰磁盘；真正运行时用 `FileStore`。
//!
//! 文件格式（文本，一行一个任务，TAB 分隔）：
//! ```text
//! #todo v1 next=4
//! 1<TAB>0<TAB>high<TAB>rust,docs<TAB>写完 Rust 手册
//! ```
//! 标题里的 `\`、TAB、换行分别转义成 `\\`、`\t`、`\n`。

use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::PathBuf;

use super::error::{Result, TodoError};
use super::model::{Priority, Task, TodoList};

pub trait Store {
    fn load(&self) -> Result<TodoList>;
    fn save(&self, list: &TodoList) -> Result<()>;
}

// ───────────────────────── 编码 / 解码 ─────────────────────────

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => {} // 直接丢掉，免得 Windows 换行混进来
            c => out.push(c),
        }
    }
    out
}

fn unescape(s: &str) -> std::result::Result<String, String> {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('\\') => out.push('\\'),
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some(other) => return Err(format!("未知转义 `\\{other}`")),
            None => return Err("以单个反斜杠结尾".to_string()),
        }
    }
    Ok(out)
}

pub fn encode(list: &TodoList) -> String {
    let mut out = format!("#todo v1 next={}\n", list.next_id());
    for t in list.tasks() {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            t.id,
            u8::from(t.done),
            t.priority,
            t.tags.join(","),
            escape(&t.title),
        ));
    }
    out
}

pub fn decode(text: &str) -> Result<TodoList> {
    let mut lines = text.lines().enumerate();

    // 第 1 行：头
    let next_id = match lines.next() {
        None => return Ok(TodoList::default()), // 空文件 = 空列表
        Some((_, header)) => header
            .strip_prefix("#todo v1 next=")
            .and_then(|n| n.trim().parse::<u32>().ok())
            .ok_or_else(|| TodoError::Corrupt {
                line: 1,
                reason: format!("文件头应为 `#todo v1 next=<数字>`，实际是 `{header}`"),
            })?,
    };

    let mut tasks = Vec::new();
    for (idx, line) in lines {
        if line.trim().is_empty() {
            continue;
        }
        let corrupt = |reason: String| TodoError::Corrupt {
            line: idx + 1,
            reason,
        };
        // splitn(5)：标题是最后一列，里面就算有（未转义的）TAB 也不会被切碎
        let cols: Vec<&str> = line.splitn(5, '\t').collect();
        let [id, done, priority, tags, title] = cols[..] else {
            return Err(corrupt(format!("应有 5 列，实际 {} 列", cols.len())));
        };
        let id = id
            .parse::<u32>()
            .map_err(|e| corrupt(format!("id `{id}` 无效：{e}")))?;
        let done = match done {
            "0" => false,
            "1" => true,
            other => return Err(corrupt(format!("完成标记应为 0/1，实际 `{other}`"))),
        };
        let priority: Priority = priority.parse().map_err(|e| corrupt(format!("{e}")))?;
        let tags = tags
            .split(',')
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        let title = unescape(title).map_err(corrupt)?;
        tasks.push(Task {
            id,
            title,
            done,
            priority,
            tags,
        });
    }
    Ok(TodoList::from_parts(tasks, next_id))
}

// ───────────────────────── 文件存储 ─────────────────────────

pub struct FileStore {
    path: PathBuf,
}

impl FileStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        FileStore { path: path.into() }
    }
}

impl Store for FileStore {
    fn load(&self) -> Result<TodoList> {
        match fs::read_to_string(&self.path) {
            Ok(text) => decode(&text),
            // 第一次运行：文件还不存在，不算错误
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(TodoList::default()),
            Err(e) => Err(TodoError::io(&self.path)(e)),
        }
    }

    fn save(&self, list: &TodoList) -> Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).map_err(TodoError::io(dir))?;
        }
        // 先写临时文件再 rename：rename 在同一文件系统上是原子的，
        // 中途崩溃也不会留下写了一半的存储文件。
        let tmp = self.path.with_extension("tmp");
        fs::write(&tmp, encode(list)).map_err(TodoError::io(&tmp))?;
        fs::rename(&tmp, &self.path).map_err(TodoError::io(&self.path))
    }
}

// ───────────────────────── 内存存储 ─────────────────────────

/// 把"文件内容"存在内存里。`RefCell` 是因为 `Store::save` 只拿 `&self`
/// （内部可变性：对外是不可变接口，对内要改数据）。
#[derive(Default)]
pub struct MemStore {
    text: RefCell<Option<String>>,
}

impl MemStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Store for MemStore {
    fn load(&self) -> Result<TodoList> {
        match &*self.text.borrow() {
            Some(text) => decode(text),
            None => Ok(TodoList::default()),
        }
    }

    fn save(&self, list: &TodoList) -> Result<()> {
        *self.text.borrow_mut() = Some(encode(list));
        Ok(())
    }
}
