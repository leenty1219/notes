//! 背包：常量泛型容量、`Box<dyn Item>`、自定义借用迭代器、IntoIterator for &、迭代器扩展 trait。

use crate::item::{Item, Money};
use crate::plugin::{Registry, Verdict};
use std::error::Error;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum AddError {
    Full { cap: usize },
    Denied(String),
}
impl fmt::Display for AddError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddError::Full { cap } => write!(f, "背包已满（容量 {cap}）"),
            AddError::Denied(why) => write!(f, "被插件拒绝：{why}"),
        }
    }
}
impl Error for AddError {}

/// 容量 CAP 写进类型：Inventory<3> 与 Inventory<5> 是不同类型。
pub struct Inventory<const CAP: usize> {
    items: Vec<Box<dyn Item>>,
}

impl<const CAP: usize> Inventory<CAP> {
    pub fn new() -> Self {
        Inventory {
            items: Vec::with_capacity(CAP),
        }
    }

    pub fn total_weight(&self) -> u32 {
        self.iter().map(Item::weight).sum()
    }

    /// 入库：先问插件，再检查容量，成功后通知插件。
    /// `impl Item + 'static`：Box<dyn Item> 默认 'static，所以传进来的物品不能含短命借用。
    pub fn add(
        &mut self,
        item: impl Item + 'static,
        plugins: &mut Registry<'_>,
    ) -> Result<(), AddError> {
        if self.items.len() >= CAP {
            return Err(AddError::Full { cap: CAP });
        }
        if let Verdict::Deny(why) = plugins.ask(&item, self.total_weight()) {
            return Err(AddError::Denied(why));
        }
        plugins.notify(&item);
        self.items.push(Box::new(item));
        Ok(())
    }

    /// 借用迭代器：Item 是 `&dyn Item`，生命周期来自 &self。
    pub fn iter(&self) -> Iter<'_> {
        Iter {
            inner: self.items.iter(),
        }
    }

    /// 过滤：返回 `impl Iterator + '_`，不分配。
    pub fn heavier_than(&self, w: u32) -> impl Iterator<Item = &dyn Item> + '_ {
        self.iter().filter(move |i| i.weight() > w)
    }

    /// 泛型 + 闭包：按任意可排序的 key 取前 n 个。K: Ord 是泛型约束，F 是闭包。
    pub fn top_by<K: Ord, F>(&self, n: usize, key: F) -> Vec<&dyn Item>
    where
        F: Fn(&dyn Item) -> K,
    {
        let mut v: Vec<&dyn Item> = self.iter().collect();
        v.sort_by_key(|i| std::cmp::Reverse(key(*i)));
        v.truncate(n);
        v
    }

    /// 向下转型：找出特定类型的物品（as_any 模式 + 泛型）。
    pub fn find_all<T: Item + 'static>(&self) -> Vec<&T> {
        self.iter()
            .filter_map(|i| i.as_any().downcast_ref::<T>())
            .collect()
    }
}

impl<const CAP: usize> Default for Inventory<CAP> {
    fn default() -> Self {
        Self::new()
    }
}

/// 自己写的迭代器：包一层 slice::Iter。注意 Item 的生命周期是 `'a`（来自背包），
/// 而不是 `&mut self` 的借用——这正是迭代器能工作的原因。
pub struct Iter<'a> {
    inner: std::slice::Iter<'a, Box<dyn Item>>,
}
impl<'a> Iterator for Iter<'a> {
    type Item = &'a dyn Item;
    fn next(&mut self) -> Option<&'a dyn Item> {
        self.inner.next().map(|b| b.as_ref())
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}
impl ExactSizeIterator for Iter<'_> {}

/// 让 `for item in &inventory` 可用。
impl<'a, const CAP: usize> IntoIterator for &'a Inventory<CAP> {
    type Item = &'a dyn Item;
    type IntoIter = Iter<'a>;
    fn into_iter(self) -> Iter<'a> {
        self.iter()
    }
}

/// 扩展 trait + blanket impl：任何产出 `&dyn Item` 的迭代器都自动获得 total_value。
pub trait ItemIterExt<'a>: Iterator<Item = &'a dyn Item> + Sized {
    fn total_value(self) -> Money {
        self.map(|i| i.value()).sum()
    }
}
impl<'a, I: Iterator<Item = &'a dyn Item>> ItemIterExt<'a> for I {}
