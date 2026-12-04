//! 插件系统：`Box<dyn Plugin + 'a>`（插件可以借用外部日志）、闭包插件、blanket 辅助 trait。

use crate::item::Item;
use std::cell::RefCell;

/// 插件对“入库”的裁决。
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Deny(String),
}

/// 插件接口。`&mut self`：插件可以有内部状态。
pub trait Plugin {
    fn name(&self) -> &str;
    /// 物品入库前被询问；`current_weight` 是入库前的总重量。
    fn before_add(&mut self, item: &dyn Item, current_weight: u32) -> Verdict;
    /// 入库成功后的通知（默认什么也不做）。
    fn after_add(&mut self, _item: &dyn Item) {}
}

/// 共享的日志：多个插件用 `&'a RefCell<Vec<String>>` 借用同一份，不需要 Rc。
pub type Log = RefCell<Vec<String>>;

/// 重量上限插件：借用日志。生命周期 'a 表示“插件不能比日志活得久”。
pub struct WeightLimit<'a> {
    pub max: u32,
    pub log: &'a Log,
}
impl Plugin for WeightLimit<'_> {
    fn name(&self) -> &str {
        "weight-limit"
    }
    fn before_add(&mut self, item: &dyn Item, current: u32) -> Verdict {
        if current + item.weight() > self.max {
            self.log.borrow_mut().push(format!(
                "拒绝 {}：超重 ({}+{} > {})",
                item.name(),
                current,
                item.weight(),
                self.max
            ));
            Verdict::Deny(format!("超过重量上限 {}", self.max))
        } else {
            Verdict::Allow
        }
    }
}

/// 稀有度统计插件：自己持有状态，不借用外部。
#[derive(Default)]
pub struct Counter {
    pub by_kind: Vec<(&'static str, u32)>,
}
impl Plugin for Counter {
    fn name(&self) -> &str {
        "counter"
    }
    fn before_add(&mut self, _: &dyn Item, _: u32) -> Verdict {
        Verdict::Allow
    }
    fn after_add(&mut self, item: &dyn Item) {
        match self.by_kind.iter_mut().find(|(k, _)| *k == item.kind()) {
            Some((_, n)) => *n += 1,
            None => self.by_kind.push((item.kind(), 1)),
        }
    }
}

/// 把任意闭包包装成插件：泛型 F + 名字。
pub struct FnPlugin<F> {
    pub name: &'static str,
    pub f: F,
}
impl<F> Plugin for FnPlugin<F>
where
    F: FnMut(&dyn Item) -> Verdict,
{
    fn name(&self) -> &str {
        self.name
    }
    fn before_add(&mut self, item: &dyn Item, _: u32) -> Verdict {
        (self.f)(item)
    }
}

/// 插件注册表：`'a` 是所有插件里“最短命”的借用。
#[derive(Default)]
pub struct Registry<'a> {
    plugins: Vec<Box<dyn Plugin + 'a>>,
}
impl<'a> Registry<'a> {
    /// `P: Plugin + 'a`：泛型参数也带生命周期约束，才能装进 `Box<dyn Plugin + 'a>`。
    pub fn register<P: Plugin + 'a>(&mut self, p: P) -> &mut Self {
        self.plugins.push(Box::new(p));
        self // 返回 &mut Self：链式调用
    }
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.plugins.iter().map(|p| p.name())
    }
    pub fn ask(&mut self, item: &dyn Item, weight: u32) -> Verdict {
        for p in &mut self.plugins {
            if let Verdict::Deny(why) = p.before_add(item, weight) {
                return Verdict::Deny(format!("[{}] {why}", p.name()));
            }
        }
        Verdict::Allow
    }
    pub fn notify(&mut self, item: &dyn Item) {
        self.plugins.iter_mut().for_each(|p| p.after_add(item));
    }
}
