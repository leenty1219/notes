//! 设计"返回迭代器"和"吃迭代器"的 API: `impl Iterator`、`Box<dyn Iterator>`、
//! `IntoIterator` 三件套 (`T` / `&T` / `&mut T`)、`FromIterator`、`Extend`、edition 2024 的捕获规则。
//!
//! 运行: `cargo run -p lab --bin i15_iterator_apis`
//!
//! 观察输出:
//! - `== 1 ==`: 返回 `impl Iterator<Item = _> + '_`，零分配、可内联。
//! - `== 2 ==`: 两个分支返回不同迭代器类型 => `impl Trait` 不行，要 `Box<dyn Iterator>` 或 `Either` 式 enum。
//! - `== 3 ==`: 给自定义集合实现 `IntoIterator` 的三种形态 + `iter()`/`iter_mut()`。
//! - `== 4 ==`: `FromIterator` / `Extend`: 让 `.collect()` 与 `.extend()` 认识你的类型。
//! - `== 5 ==`: 参数侧: `impl IntoIterator<Item = impl AsRef<str>>` 一个签名吃下 Vec / 数组 / 迭代器。
//! - `== 6 ==`: edition 2024 的 `impl Trait` 默认捕获所有生命周期，用 `use<..>` 精确控制。
//! - `== 7 ==`: 给自己的迭代器实现 `size_hint` / `DoubleEndedIterator` / `ExactSizeIterator`。
//!
//! 试着改改:
//! 1. 在 `evens_or_all` 里把返回类型改成 `impl Iterator<Item = u32>` 并去掉两处 `Box::new`:
//!    E0308 `if` and `else` have incompatible types (`Filter<..>` vs `Range<u32>`)。
//! 2. 删掉 `Bag` 的 `impl<'a> IntoIterator for &'a Bag {..}`: `for s in &bag` 报 E0277 `&Bag` is not an iterator。
//! 3. 在 `length_digits` 的返回类型里删掉 `+ use<>`: `section_capture` 里报
//!    E0597 `s` does not live long enough (edition 2024 默认捕获 `&str` 的生命周期，
//!    编译器还会提示 "this call may capture more lifetimes than intended")。
//! 4. 删掉 `impl ExactSizeIterator for Countdown {}` 这一行:
//!    `section_exact` 里的 `c.len()` 报 E0599 `no method named `len` found for struct `Countdown``。

use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// 1. 返回 impl Iterator
// ---------------------------------------------------------------------------

struct Inventory {
    items: Vec<(String, u32)>,
}

impl Inventory {
    /// 返回 `impl Iterator + '_`: 调用者可以继续链式 map/filter，且没有任何堆分配。
    /// 命名惯例: 返回迭代器的方法叫 `iter()` / `xxx_iter()`，而不是 `get_xxx_list()`。
    fn names(&self) -> impl Iterator<Item = &str> + '_ {
        self.items.iter().map(|(n, _)| n.as_str())
    }

    fn low_stock(&self, threshold: u32) -> impl Iterator<Item = &(String, u32)> {
        // edition 2024: 返回位置 impl Trait 自动捕获 `&self` 和 `threshold`，不再需要 `+ '_`
        self.items.iter().filter(move |(_, qty)| *qty < threshold)
    }
}

fn section_impl_iterator() {
    println!("== 1. 返回 impl Iterator ==");
    let inv = Inventory {
        items: vec![("apple".into(), 3), ("pear".into(), 30), ("fig".into(), 1)],
    };
    println!("  names     = {:?}", inv.names().collect::<Vec<_>>());
    println!(
        "  low_stock = {:?}",
        inv.low_stock(5)
            .map(|(n, q)| format!("{n}:{q}"))
            .collect::<Vec<_>>()
    );
    // 调用者可以只取第一个，不会为后面的元素付出代价 (惰性)
    println!("  first name = {:?}", inv.names().next());
}

// ---------------------------------------------------------------------------
// 2. 动态选择迭代器
// ---------------------------------------------------------------------------

fn evens_or_all(limit: u32, only_even: bool) -> Box<dyn Iterator<Item = u32>> {
    // if/else 两个分支是不同的具体类型 (Filter<Range> vs Range)，只能装箱统一成 dyn
    if only_even {
        Box::new((0..limit).filter(|n| n % 2 == 0))
    } else {
        Box::new(0..limit)
    }
}

/// 不想堆分配时的替代: 手写一个 enum 迭代器 (itertools::Either 就是这个思路)。
enum EvensOrAll {
    Evens(std::iter::StepBy<std::ops::Range<u32>>),
    All(std::ops::Range<u32>),
}

impl Iterator for EvensOrAll {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        match self {
            EvensOrAll::Evens(it) => it.next(),
            EvensOrAll::All(it) => it.next(),
        }
    }
}

fn evens_or_all_enum(limit: u32, only_even: bool) -> EvensOrAll {
    if only_even {
        EvensOrAll::Evens((0..limit).step_by(2))
    } else {
        EvensOrAll::All(0..limit)
    }
}

fn section_dyn() {
    println!("\n== 2. Box<dyn Iterator> 与 enum 迭代器 ==");
    println!("  Box:  {:?}", evens_or_all(7, true).collect::<Vec<_>>());
    println!("  Box:  {:?}", evens_or_all(7, false).collect::<Vec<_>>());
    println!(
        "  enum: {:?}",
        evens_or_all_enum(7, true).collect::<Vec<_>>()
    );
    println!(
        "  enum: {:?}",
        evens_or_all_enum(7, false).collect::<Vec<_>>()
    );
}

// ---------------------------------------------------------------------------
// 3. IntoIterator 三件套
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
struct Bag {
    items: Vec<String>,
}

impl Bag {
    // 约定: iter() => &T，iter_mut() => &mut T，into_iter() => T。
    fn iter(&self) -> std::slice::Iter<'_, String> {
        self.items.iter()
    }
    fn iter_mut(&mut self) -> std::slice::IterMut<'_, String> {
        self.items.iter_mut()
    }
}

// for x in bag  (消费)
impl IntoIterator for Bag {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}
// for x in &bag
impl<'a> IntoIterator for &'a Bag {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
// for x in &mut bag
impl<'a> IntoIterator for &'a mut Bag {
    type Item = &'a mut String;
    type IntoIter = std::slice::IterMut<'a, String>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

fn section_into_iterator() {
    println!("\n== 3. IntoIterator: T / &T / &mut T ==");
    let mut bag = Bag {
        items: vec!["a".into(), "b".into()],
    };
    for s in &mut bag {
        s.push('!'); // &mut String
    }
    for s in &bag {
        print!("{s} "); // &String，bag 仍可用
    }
    println!("| 借用遍历后 bag 还在: {} 个", bag.items.len());
    let lens: Vec<usize> = bag.into_iter().map(|s| s.len()).collect(); // 消费
    println!("  消费遍历 => {lens:?}");
}

// ---------------------------------------------------------------------------
// 4. FromIterator / Extend
// ---------------------------------------------------------------------------

impl FromIterator<String> for Bag {
    fn from_iter<I: IntoIterator<Item = String>>(iter: I) -> Self {
        Bag {
            items: iter.into_iter().collect(),
        }
    }
}

// 再给 &str 一个入口，让 `.collect::<Bag>()` 在更多场合可用
impl<'a> FromIterator<&'a str> for Bag {
    fn from_iter<I: IntoIterator<Item = &'a str>>(iter: I) -> Self {
        iter.into_iter().map(String::from).collect()
    }
}

impl Extend<String> for Bag {
    fn extend<I: IntoIterator<Item = String>>(&mut self, iter: I) {
        self.items.extend(iter);
    }
}

fn section_collect_extend() {
    println!("\n== 4. FromIterator / Extend ==");
    let mut bag: Bag = "x y z".split(' ').collect();
    println!("  collect::<Bag>() = {bag:?}");
    bag.extend(["p", "q"].iter().map(|s| s.to_string()));
    println!("  extend 之后      = {bag:?}");
    // 标准库同款: 一条 collect 变成 HashMap/BTreeMap/String/Result<Vec,_>/Option<Vec>
    let m: BTreeMap<_, _> = bag
        .iter()
        .enumerate()
        .map(|(i, s)| (s.clone(), i))
        .collect();
    println!("  collect::<BTreeMap>() = {m:?}");
}

// ---------------------------------------------------------------------------
// 5. 参数侧
// ---------------------------------------------------------------------------

/// `IntoIterator` + `AsRef<str>`: 调用者传 Vec<String>、[&str; N]、迭代器都行。
fn join_all(parts: impl IntoIterator<Item = impl AsRef<str>>, sep: &str) -> String {
    let mut out = String::new();
    for (i, p) in parts.into_iter().enumerate() {
        if i > 0 {
            out.push_str(sep);
        }
        out.push_str(p.as_ref());
    }
    out
}

fn section_param() {
    println!("\n== 5. impl IntoIterator<Item = impl AsRef<str>> ==");
    println!("  数组 &str : {}", join_all(["a", "b", "c"], "-"));
    println!(
        "  Vec<String>: {}",
        join_all(vec![String::from("x"), String::from("y")], "+")
    );
    println!(
        "  迭代器    : {}",
        join_all((1..=3).map(|n| n.to_string()), ",")
    );
    println!(
        "  &Vec<String>: {}",
        join_all(&vec![String::from("m"), String::from("n")], "/")
    );
}

// ---------------------------------------------------------------------------
// 6. edition 2024 捕获规则
// ---------------------------------------------------------------------------

/// edition 2024: `impl Trait` 返回值默认捕获**所有**泛型和生命周期参数。
/// 这里迭代器真的借用了 `s`，所以默认行为正好。
fn chars_upper(s: &str) -> impl Iterator<Item = char> {
    s.chars().flat_map(char::to_uppercase)
}

/// 如果返回值与入参没有借用关系，用 `use<>` 声明"什么都不捕获"，
/// 调用者就不会被 `s` 的生命周期无谓地钉住。
fn length_digits(s: &str) -> impl Iterator<Item = u32> + use<> {
    let n = s.len() as u32;
    // 数字拆成各位，不借用 s
    n.to_string()
        .into_bytes()
        .into_iter()
        .map(|b| (b - b'0') as u32)
}

fn section_capture() {
    println!("\n== 6. edition 2024: 默认捕获 + use<..> ==");
    let it;
    {
        let s = String::from("héllo");
        it = length_digits(&s); // 因为 use<>，it 不借用 s，所以 s 可以先 drop
    }
    println!(
        "  length_digits 迭代器在 s 释放后仍可用: {:?}",
        it.collect::<Vec<_>>()
    );
    let s = String::from("héllo");
    println!("  chars_upper = {}", chars_upper(&s).collect::<String>());
}

// ---------------------------------------------------------------------------
// 7. 自己的迭代器: size_hint / DoubleEnded / ExactSize
// ---------------------------------------------------------------------------

struct Countdown {
    lo: u32, // 剩余区间 [lo, hi)
    hi: u32,
}

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.lo < self.hi {
            self.hi -= 1;
            Some(self.hi)
        } else {
            None
        }
    }
    // 提供准确的 size_hint: collect 会据此一次性分配好容量
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = (self.hi - self.lo) as usize;
        (n, Some(n))
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.lo < self.hi {
            self.lo += 1;
            Some(self.lo - 1)
        } else {
            None
        }
    }
}

impl ExactSizeIterator for Countdown {}

fn section_exact() {
    println!("\n== 7. size_hint / DoubleEnded / ExactSize ==");
    let c = Countdown { lo: 0, hi: 5 };
    println!("  len() = {}, size_hint = {:?}", c.len(), c.size_hint());
    println!(
        "  next() 顺序 = {:?}",
        Countdown { lo: 0, hi: 5 }.collect::<Vec<_>>()
    );
    println!(
        "  .rev() = {:?}",
        Countdown { lo: 0, hi: 5 }.rev().collect::<Vec<_>>()
    );
    let mut c = Countdown { lo: 0, hi: 5 };
    println!(
        "  两头各取: front={:?} back={:?} 剩余 len={}",
        c.next(),
        c.next_back(),
        c.len()
    );
}

fn main() {
    section_impl_iterator();
    section_dyn();
    section_into_iterator();
    section_collect_extend();
    section_param();
    section_capture();
    section_exact();
}
