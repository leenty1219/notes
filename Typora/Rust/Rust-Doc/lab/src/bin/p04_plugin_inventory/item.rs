//! 物品：trait（含 supertrait / as_any）、newtype `Money`（运算符重载 + Sum）、三种具体物品。

use std::any::Any;
use std::fmt::{self, Debug, Display};
use std::iter::Sum;
use std::ops::Add;

/// 金额：newtype。给它实现 Add / Sum / Display，就能 `iter().sum::<Money>()`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Money(pub u32);

impl Add for Money {
    type Output = Money;
    fn add(self, o: Money) -> Money {
        Money(self.0 + o.0)
    }
}
impl Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        iter.fold(Money(0), Add::add)
    }
}
impl Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}金", self.0)
    }
}

/// 物品 trait：对象安全（所有方法都用 &self，无泛型，返回值不含 Self）。
/// 返回 `&str` 的方法按省略规则 3 借用 self，所以实现者可以直接返回自己字段的切片。
pub trait Item: Debug {
    fn name(&self) -> &str;
    fn weight(&self) -> u32;
    fn value(&self) -> Money;
    /// 类型标签：关联常量不能用在 dyn 上，所以用方法。
    fn kind(&self) -> &'static str;
    /// as_any：让调用方在需要时还原具体类型。
    fn as_any(&self) -> &dyn Any;
}

#[derive(Debug)]
pub struct Weapon {
    pub name: String,
    pub damage: u32,
    pub weight: u32,
}
#[derive(Debug)]
pub struct Potion {
    pub name: &'static str, // 字面量 -> &'static str，不需要 String
    pub heal: u32,
}
#[derive(Debug)]
pub struct Gem {
    pub name: String,
    pub carat: u32,
}

impl Item for Weapon {
    fn name(&self) -> &str {
        &self.name
    }
    fn weight(&self) -> u32 {
        self.weight
    }
    fn value(&self) -> Money {
        Money(self.damage * 10)
    }
    fn kind(&self) -> &'static str {
        "武器"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl Item for Potion {
    fn name(&self) -> &str {
        self.name
    }
    fn weight(&self) -> u32 {
        1
    }
    fn value(&self) -> Money {
        Money(self.heal * 2)
    }
    fn kind(&self) -> &'static str {
        "药水"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl Item for Gem {
    fn name(&self) -> &str {
        &self.name
    }
    fn weight(&self) -> u32 {
        0
    }
    fn value(&self) -> Money {
        Money(self.carat * 100)
    }
    fn kind(&self) -> &'static str {
        "宝石"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
