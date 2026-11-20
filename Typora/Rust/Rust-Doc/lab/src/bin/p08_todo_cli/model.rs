//! 数据模型：优先级、任务、任务列表。
//!
//! 重点观察：
//! - `Priority` 用 `#[derive(PartialOrd, Ord)]`：变体声明顺序就是大小顺序（Low < Normal < High）；
//! - `#[default]` 标在枚举变体上，`Default` 不用手写；
//! - `FromStr` 让 `"high".parse::<Priority>()` 可用；
//! - `TodoList::select` 返回 `impl Iterator + 'a`，调用方想怎么链式处理都行，不用先 collect。

use std::fmt;
use std::str::FromStr;

use super::error::{Result, TodoError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Priority {
    Low,
    #[default]
    Normal,
    High,
}

impl Priority {
    pub const ALL: [Priority; 3] = [Priority::Low, Priority::Normal, Priority::High];

    pub fn as_str(self) -> &'static str {
        match self {
            Priority::Low => "low",
            Priority::Normal => "normal",
            Priority::High => "high",
        }
    }
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `pad` 会尊重 `{:<8}` 之类的宽度/对齐；直接 write_str 就不会
        f.pad(self.as_str())
    }
}

impl FromStr for Priority {
    type Err = TodoError;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_ascii_lowercase().as_str() {
            "low" | "l" => Ok(Priority::Low),
            "normal" | "n" | "med" | "m" => Ok(Priority::Normal),
            "high" | "h" => Ok(Priority::High),
            other => Err(TodoError::usage(format!(
                "未知优先级 `{other}`（可选 low / normal / high）"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
    pub priority: Priority,
    pub tags: Vec<String>,
}

/// 统计结果：普通 struct + `Default`，用结构体更新语法就能构造
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub total: usize,
    pub done: usize,
    /// 下标对应 `Priority::ALL` 的顺序（只统计未完成的）
    pub open_by_priority: [usize; 3],
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TodoList {
    tasks: Vec<Task>,
    /// 下一个要分配的 id。单调递增，删除任务后 id 也不会被复用，
    /// 所以"完成 #3"永远不会误伤后来新建的另一个任务。
    next_id: u32,
}

impl TodoList {
    /// 从存储层还原时用：已有任务 + 下一个 id（保证 next_id 至少比现有最大 id 大）
    pub fn from_parts(tasks: Vec<Task>, next_id: u32) -> Self {
        let min_next = tasks.iter().map(|t| t.id).max().map_or(1, |m| m + 1);
        TodoList {
            tasks,
            next_id: next_id.max(min_next),
        }
    }

    pub fn next_id(&self) -> u32 {
        self.next_id.max(1)
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    pub fn add(&mut self, title: String, priority: Priority, tags: Vec<String>) -> u32 {
        let id = self.next_id();
        self.next_id = id + 1;
        self.tasks.push(Task {
            id,
            title,
            done: false,
            priority,
            tags,
        });
        id
    }

    pub fn find_mut(&mut self, id: u32) -> Result<&mut Task> {
        self.tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(TodoError::NotFound(id))
    }

    pub fn set_done(&mut self, id: u32, done: bool) -> Result<&Task> {
        let task = self.find_mut(id)?;
        task.done = done;
        Ok(task)
    }

    pub fn rename(&mut self, id: u32, title: String) -> Result<&Task> {
        let task = self.find_mut(id)?;
        task.title = title;
        Ok(task)
    }

    pub fn remove(&mut self, id: u32) -> Result<Task> {
        let pos = self
            .tasks
            .iter()
            .position(|t| t.id == id)
            .ok_or(TodoError::NotFound(id))?;
        // 保持 id 顺序，所以用 remove 而不是 swap_remove
        Ok(self.tasks.remove(pos))
    }

    /// 删除所有已完成任务，返回删除了几个
    pub fn clear_done(&mut self) -> usize {
        let before = self.tasks.len();
        self.tasks.retain(|t| !t.done);
        before - self.tasks.len()
    }

    /// 按谓词筛选。返回 `impl Iterator`：惰性、零分配；
    /// `+ 'a` 表示迭代器借用着 `self` 和闭包，两者都得活得比它久。
    pub fn select<'a, P>(&'a self, pred: P) -> impl Iterator<Item = &'a Task> + 'a
    where
        P: Fn(&Task) -> bool + 'a,
    {
        self.tasks.iter().filter(move |t| pred(t))
    }

    pub fn stats(&self) -> Stats {
        self.tasks.iter().fold(Stats::default(), |mut s, t| {
            s.total += 1;
            if t.done {
                s.done += 1;
            } else {
                // 枚举转数组下标：`as usize` 对无字段枚举是它的判别值（Low=0, Normal=1, High=2）
                s.open_by_priority[t.priority as usize] += 1;
            }
            s
        })
    }
}
