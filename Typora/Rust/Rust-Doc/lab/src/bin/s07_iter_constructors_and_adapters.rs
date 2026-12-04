//! s07 迭代器: 构造器 / 适配器 / 消费者 / 自定义实现, 按"想做什么"分组
//!
//! 运行: `cargo run -p lab --bin s07_iter_constructors_and_adapters`
//!
//! 观察输出:
//! - `std::iter` 的构造器: once / repeat / repeat_n / repeat_with / empty / from_fn / successors / zip / chain;
//! - 适配器是惰性的(用计数器证明: 不消费就不执行), 以及 `by_ref`、`peekable`、`scan`、`take_while` vs `map_while` 的差别;
//! - 消费者: sum/product/fold/reduce/try_fold/min_by_key/max_by/position/find_map/partition/unzip/collect 的多种目标类型;
//! - 为自己的类型实现 `Iterator` / `IntoIterator` / `FromIterator` / `Extend` / `Sum`;
//! - itertools 才有而 std 没有的东西(dedup / chunk / interleave ...)用 std 怎么凑。
//!
//! 试着改改:
//! 1. 在 `section_lazy` 开头新增一行 `(1..=3).map(|x| x + 1);`(只创建不消费), 得到 `unused_must_use` 警告:
//!    unused `Map` that must be used(iterators are lazy and do nothing unless consumed)。
//! 2. 把 `section_collect` 里的 `let s: String = ...` 改成 `let s = ["a", "b", "c"].iter().copied().collect();`,
//!    得到 `E0283`: type annotations needed(collect 需要知道目标类型)。
//! 3. 在 `section_adapters` 的 `let mut it = v.iter();` 之前加 `let it0 = v.iter(); for _x in it0 {} it0.count();`,
//!    得到 `E0382`: use of moved value: `it0`(`for` 按值消耗了迭代器)。
//! 4. 把 `Fib { a: 0, b: 1 }.take(10)` 改成 `.take(100)`, debug 模式运行时 panic: `attempt to add with overflow`(u64 在第 94 项溢出)。
//! 5. 把 `(0..5).step_by(2)` 改成 `(0..5).step_by(0)`, 运行时 panic: `assertion failed: step != 0`。

// 本演示刻意用 repeat().take()、iter().cloned().collect()、iter().nth()、vec! 来展示迭代器 API 本身,
// clippy 会建议更专用的写法(repeat_n / to_vec / get / 数组), 真实代码里应当听它的。
#![allow(
    clippy::manual_str_repeat,
    clippy::manual_repeat_n,
    clippy::iter_cloned_collect,
    clippy::iter_nth,
    clippy::useless_vec
)]

use std::cell::Cell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::iter::{self, FromIterator, Sum};

// ---------- 自定义迭代器 ----------
struct Fib {
    a: u64,
    b: u64,
}

impl Iterator for Fib {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let r = self.a;
        self.a = self.b;
        self.b += r;
        Some(r) // 永不返回 None => 无限迭代器, 必须配合 take / take_while
    }
}

struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            None
        } else {
            self.0 -= 1;
            Some(self.0 + 1)
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.0 as usize, Some(self.0 as usize)) // 精确提示, 让 collect 一次分配到位
    }
}

impl ExactSizeIterator for Countdown {} // 有了精确 size_hint 即可空实现, 得到 .len()

// ---------- 自定义集合: IntoIterator(3 种形态) + FromIterator + Extend ----------
#[derive(Debug, Default)]
struct Bag(Vec<i32>);

impl IntoIterator for Bag {
    type Item = i32;
    type IntoIter = std::vec::IntoIter<i32>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a> IntoIterator for &'a Bag {
    type Item = &'a i32;
    type IntoIter = std::slice::Iter<'a, i32>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<'a> IntoIterator for &'a mut Bag {
    type Item = &'a mut i32;
    type IntoIter = std::slice::IterMut<'a, i32>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter_mut()
    }
}

impl FromIterator<i32> for Bag {
    fn from_iter<I: IntoIterator<Item = i32>>(iter: I) -> Self {
        Bag(iter.into_iter().collect())
    }
}

impl Extend<i32> for Bag {
    fn extend<I: IntoIterator<Item = i32>>(&mut self, iter: I) {
        self.0.extend(iter);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Money(i64);

impl Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        Money(iter.map(|m| m.0).sum())
    }
}

impl<'a> Sum<&'a Money> for Money {
    fn sum<I: Iterator<Item = &'a Money>>(iter: I) -> Money {
        Money(iter.map(|m| m.0).sum())
    }
}

fn section_constructors() {
    println!("== 1. std::iter 构造器 ==");
    println!(
        "once(5)               = {:?}",
        iter::once(5).collect::<Vec<_>>()
    );
    println!(
        "repeat('x').take(3)   = {}",
        iter::repeat('x').take(3).collect::<String>()
    );
    println!(
        "repeat_n(\"ab\", 3)     = {:?} (len={})",
        iter::repeat_n("ab", 3).collect::<Vec<_>>(),
        iter::repeat_n("ab", 3).len()
    );
    let mut n = 0;
    println!(
        "repeat_with(闭包)     = {:?}",
        iter::repeat_with(|| {
            n += 3;
            n
        })
        .take(4)
        .collect::<Vec<_>>()
    );
    println!(
        "empty::<i32>()        = {:?}",
        iter::empty::<i32>().collect::<Vec<_>>()
    );
    println!(
        "once_with(|| ..)      = {:?}",
        iter::once_with(|| "lazy").collect::<Vec<_>>()
    );
    let mut state = (0u32, 1u32);
    let from_fn: Vec<u32> = iter::from_fn(|| {
        let r = state.0;
        state = (state.1, state.0 + state.1);
        if r > 50 { None } else { Some(r) } // 返回 None 时结束
    })
    .collect();
    println!("from_fn(斐波那契)     = {from_fn:?}");
    let pow2: Vec<u32> = iter::successors(Some(1u32), |&x| x.checked_mul(2))
        .take(8)
        .collect();
    println!("successors(×2)        = {pow2:?}");
    let collatz: Vec<u32> = iter::successors(Some(6u32), |&n| {
        if n == 1 {
            None
        } else if n % 2 == 0 {
            Some(n / 2)
        } else {
            Some(3 * n + 1)
        }
    })
    .collect();
    println!("successors(Collatz 6) = {collatz:?}");
    println!(
        "iter::zip(a, b)       = {:?}",
        iter::zip([1, 2, 3], ['a', 'b']).collect::<Vec<_>>()
    );
    println!(
        "iter::chain(a, b)     = {:?}",
        iter::chain([1, 2], [3]).collect::<Vec<_>>()
    );
    println!(
        "(0..5).step_by(2)     = {:?}",
        (0..5).step_by(2).collect::<Vec<_>>()
    );
    println!(
        "(0..=4).rev()         = {:?}",
        (0..=4).rev().collect::<Vec<_>>()
    );
    println!(
        "('a'..='e')           = {}",
        ('a'..='e').collect::<String>()
    );
    println!(
        "Fib.take(10)          = {:?}",
        Fib { a: 0, b: 1 }.take(10).collect::<Vec<_>>()
    );
    println!(
        "Countdown(3)          = {:?} len={}",
        Countdown(3).collect::<Vec<_>>(),
        Countdown(3).len()
    );
}

fn section_lazy() {
    println!("\n== 2. 惰性: 不消费就不执行 ==");
    let calls = Cell::new(0);
    let it = (1..=5).map(|x| {
        calls.set(calls.get() + 1);
        x * 2
    });
    println!("只创建 map, 调用次数 = {}", calls.get());
    let first_two: Vec<i32> = it.take(2).collect();
    println!(
        "take(2).collect 之后, 闭包被调用 {} 次, 结果 {first_two:?}",
        calls.get()
    );
    calls.set(0);
    let found = (1..=100)
        .inspect(|_| calls.set(calls.get() + 1))
        .find(|x| x % 7 == 0);
    println!("find 短路: 找到 {found:?} 只检查了 {} 个元素", calls.get());
    let big: u64 = Fib { a: 0, b: 1 }
        .take_while(|&x| x < 100)
        .filter(|x| x % 2 == 0)
        .sum();
    println!("无限迭代器 + take_while: 100 以内偶数斐波那契和 = {big}");
}

fn section_adapters() {
    println!("\n== 3. 适配器(变换/截取/组合) ==");
    let v = vec![1, 2, 3, 4, 5, 6];
    println!(
        "map            = {:?}",
        v.iter().map(|x| x * x).collect::<Vec<_>>()
    );
    println!(
        "filter         = {:?}",
        v.iter().filter(|x| **x % 2 == 0).collect::<Vec<_>>()
    );
    println!(
        "filter_map     = {:?}",
        ["1", "x", "3"]
            .iter()
            .filter_map(|s| s.parse::<i32>().ok())
            .collect::<Vec<_>>()
    );
    println!(
        "flat_map       = {:?}",
        ["ab", "cd"]
            .iter()
            .flat_map(|s| s.chars())
            .collect::<String>()
    );
    println!(
        "flatten        = {:?}",
        vec![vec![1], vec![], vec![2, 3]]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
    );
    println!(
        "flatten Option = {:?}",
        [Some(1), None, Some(3)]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
    );
    println!(
        "enumerate      = {:?}",
        ["a", "b"].iter().enumerate().collect::<Vec<_>>()
    );
    println!(
        "enumerate().skip(1) 下标仍从 0 起算: {:?}",
        ["a", "b", "c"]
            .iter()
            .enumerate()
            .skip(1)
            .collect::<Vec<_>>()
    );
    println!(
        "zip(不等长以短的为准) = {:?}",
        [1, 2, 3].iter().zip(["a", "b"].iter()).collect::<Vec<_>>()
    );
    println!(
        "chain          = {:?}",
        (1..3).chain(7..9).collect::<Vec<_>>()
    );
    println!(
        "take/skip      = {:?} {:?}",
        v.iter().take(2).collect::<Vec<_>>(),
        v.iter().skip(4).collect::<Vec<_>>()
    );
    println!(
        "take_while     = {:?}",
        v.iter().take_while(|x| **x < 4).collect::<Vec<_>>()
    );
    println!(
        "skip_while     = {:?}",
        v.iter().skip_while(|x| **x < 4).collect::<Vec<_>>()
    );
    println!(
        "map_while(遇 None 即停) = {:?}",
        ["1", "2", "x", "4"]
            .iter()
            .map_while(|s| s.parse::<i32>().ok())
            .collect::<Vec<_>>()
    );
    println!(
        "step_by(2)     = {:?}",
        v.iter().step_by(2).collect::<Vec<_>>()
    );
    println!(
        "rev            = {:?}",
        v.iter().rev().take(2).collect::<Vec<_>>()
    );
    println!(
        "cycle.take(7)  = {:?}",
        [1, 2, 3].iter().cycle().take(7).collect::<Vec<_>>()
    );
    println!(
        "scan(累计和)   = {:?}",
        v.iter()
            .scan(0, |acc, &x| {
                *acc += x;
                Some(*acc)
            })
            .collect::<Vec<_>>()
    );
    let n = v.iter().inspect(|x| print!("<{x}>")).take(2).count(); // inspect 里的 print 在 count 消费时才发生
    println!(" <- inspect 经过的元素, take(2) 之后共 {n} 个");
    println!(
        "copied/cloned  = {:?} {:?}",
        v.iter().copied().sum::<i32>(),
        ["a".to_string()].iter().cloned().collect::<Vec<_>>()
    );
    println!("fuse: {:?}", {
        let mut f = [1].into_iter().fuse();
        (f.next(), f.next(), f.next())
    });
    println!(
        "windows 对照: {:?}",
        v.windows(2).map(|w| w[0] + w[1]).collect::<Vec<_>>()
    );
    println!(
        "chunks 对照 : {:?}",
        v.chunks(4)
            .map(|c| c.iter().sum::<i32>())
            .collect::<Vec<_>>()
    );
    let mut it = v.iter();
    let head: Vec<_> = it.by_ref().take(2).collect(); // by_ref: 借出迭代器而不消耗它
    let rest: Vec<_> = it.collect();
    println!("by_ref 先取 2 个 {head:?}, 剩下 {rest:?}");
    let mut pk = [1, 1, 2, 2, 2, 3].iter().peekable();
    let mut runs = vec![];
    while let Some(&x) = pk.next() {
        let mut n = 1;
        while pk.next_if(|&&y| y == x).is_some() {
            n += 1;
        }
        runs.push((x, n));
    }
    println!("peekable + next_if 做 run-length 编码: {runs:?}");
    let mut pk2 = [10, 20].iter().peekable();
    let p1 = pk2.peek().copied(); // peek 返回 Option<&&T>, 持有对迭代器的可变借用, 要先拷出来
    let n = pk2.next();
    let p2 = pk2.peek().copied();
    println!("peek={p1:?} next={n:?} peek={p2:?}");
}

fn section_consumers() {
    println!("\n== 4. 消费者(聚合/判断/查找) ==");
    let v = vec![3, 1, 4, 1, 5, 9, 2, 6];
    println!(
        "sum={} product={} count={}",
        v.iter().sum::<i32>(),
        v.iter().take(4).product::<i32>(),
        v.len()
    );
    println!(
        "min={:?} max={:?} last={:?} nth(2)={:?}",
        v.iter().min(),
        v.iter().max(),
        v.iter().last(),
        v.iter().nth(2)
    );
    println!(
        "min_by_key(|x| (x-5).abs()) = {:?}",
        v.iter().min_by_key(|x| (**x - 5).abs())
    );
    println!(
        "max_by(partial_cmp)         = {:?}",
        [1.5, 0.2, 9.1]
            .iter()
            .copied()
            .max_by(|a, b| a.partial_cmp(b).unwrap())
    );
    println!(
        "max_by(total_cmp)           = {:?}",
        [1.5, f64::NAN, 9.1].iter().copied().max_by(f64::total_cmp)
    );
    println!(
        "同值时: max 返回最后一个 {:?}, min 返回第一个 {:?}",
        [(1, 'a'), (1, 'b')].iter().max_by_key(|p| p.0),
        [(1, 'a'), (1, 'b')].iter().min_by_key(|p| p.0)
    );
    println!(
        "fold(拼接)      = {}",
        v.iter().fold(String::new(), |acc, x| format!("{acc}{x}"))
    );
    println!(
        "reduce(最大)    = {:?} (空迭代器返回 None)",
        v.iter().copied().reduce(i32::max)
    );
    println!(
        "try_fold(溢出短路)= {:?} / {:?}",
        [100u8, 100, 100]
            .iter()
            .try_fold(0u8, |a, &x| a.checked_add(x)),
        [1u8, 2].iter().try_fold(0u8, |a, &x| a.checked_add(x))
    );
    println!(
        "try_for_each    = {:?}",
        ["1", "x"]
            .iter()
            .try_for_each(|s| s.parse::<i32>().map(|_| ()))
    );
    println!(
        "any/all         = {} {}",
        v.iter().any(|&x| x > 8),
        v.iter().all(|&x| x > 0)
    );
    println!("find            = {:?}", v.iter().find(|&&x| x > 4));
    println!(
        "find_map        = {:?}",
        ["a", "7", "8"].iter().find_map(|s| s.parse::<i32>().ok())
    );
    println!(
        "position/rposition = {:?} {:?}",
        v.iter().position(|&x| x == 1),
        v.iter().rposition(|&x| x == 1)
    );
    println!("rfind           = {:?}", v.iter().rfind(|&&x| x < 3));
    println!(
        "eq/ne/lt/cmp    = {} {} {} {:?}",
        [1, 2].iter().eq([1, 2].iter()),
        [1, 2].iter().ne([1, 3].iter()),
        [1, 2].iter().lt([1, 3].iter()),
        [1, 2].iter().cmp([1, 2, 0].iter())
    );
    println!(
        "is_sorted       = {} {}",
        v.iter().is_sorted(),
        [1, 2, 2].iter().is_sorted()
    );
    println!(
        "is_sorted_by_key= {}",
        ["a", "bb", "ccc"].iter().is_sorted_by_key(|s| s.len())
    );
    println!("for_each        = ");
    v.iter().take(3).for_each(|x| print!("{x};"));
    println!();
    println!(
        "size_hint       = {:?} / {:?} / {:?}",
        v.iter().size_hint(),
        v.iter().filter(|_| true).size_hint(),
        iter::repeat(1).size_hint()
    );
    println!(
        "浮点求和: {} 平均: {:.3}",
        [0.1, 0.2, 0.3].iter().sum::<f64>(),
        [1.0, 2.0, 4.0].iter().sum::<f64>() / 3.0
    );
}

fn section_collect() {
    println!("\n== 5. collect / partition / unzip 的目标类型 ==");
    let v = vec![1, 2, 3, 4, 5];
    let evens: Vec<i32> = v.iter().copied().filter(|x| x % 2 == 0).collect();
    let s: String = ["a", "b", "c"].iter().copied().collect();
    let s2: String = vec!['x', 'y'].into_iter().collect();
    let s3: String = vec![String::from("p"), String::from("q")].concat();
    let hm: HashMap<&str, usize> = ["one", "three"].iter().map(|w| (*w, w.len())).collect();
    let bm: BTreeMap<i32, char> = [(2, 'b'), (1, 'a')].into_iter().collect();
    let hs: HashSet<i32> = [1, 1, 2].into_iter().collect();
    let boxed: Box<[i32]> = v.iter().copied().collect();
    let bs: std::collections::VecDeque<i32> = v.iter().copied().collect();
    println!("{evens:?} {s} {s2} {s3}");
    println!("{:?} {bm:?} {} {boxed:?} {bs:?}", hm.get("one"), hs.len());
    let (small, large): (Vec<i32>, Vec<i32>) = v.iter().partition(|&&x| x < 3);
    println!("partition = {small:?} | {large:?}");
    let (nums, chars): (Vec<i32>, Vec<char>) = [(1, 'a'), (2, 'b')].into_iter().unzip();
    println!("unzip     = {nums:?} {chars:?}");
    let r: Result<Vec<i32>, std::num::ParseIntError> =
        ["1", "2"].iter().map(|s| s.parse()).collect();
    let o: Option<Vec<i32>> = [Some(1), None].into_iter().collect();
    println!("collect Result={r:?} Option={o:?}");
    let unit: Result<(), String> = [Ok(()), Err("boom".to_string()), Ok(())]
        .into_iter()
        .collect();
    println!("collect 成 Result<(), E> = {unit:?}");
    let mut target = vec![0];
    target.extend(v.iter().map(|x| x * 100));
    println!("extend = {target:?}");
    let bag: Bag = (1..=3).collect(); // 自定义 FromIterator
    let mut bag2 = Bag::default();
    bag2.extend([7, 8]);
    println!("自定义 FromIterator={bag:?} Extend={bag2:?}");
}

fn section_custom() {
    println!("\n== 6. 自定义 IntoIterator / Sum ==");
    let mut bag: Bag = [1, 2, 3].into_iter().collect();
    for x in &mut bag {
        *x *= 10;
    }
    for x in &bag {
        print!("&{x} ");
    }
    let total: i32 = bag.into_iter().sum(); // 按值
    println!("-> sum={total}");
    let wallet = [Money(5), Money(7)];
    let by_ref: Money = wallet.iter().sum();
    let by_val: Money = wallet.into_iter().sum();
    println!("Sum<&Money>={by_ref:?} Sum<Money>={by_val:?}");
}

fn section_missing() {
    println!("\n== 7. itertools 才有的功能, 用 std 怎么凑 ==");
    let v = [1, 1, 2, 2, 3, 1];
    let mut dedup = v.to_vec();
    dedup.dedup();
    println!("dedup(相邻去重)     : Vec::dedup -> {dedup:?}");
    let uniq: Vec<i32> = {
        let mut seen = HashSet::new();
        v.iter().copied().filter(|x| seen.insert(*x)).collect()
    };
    println!("unique(保序全局去重): HashSet+filter -> {uniq:?}");
    println!(
        "chunks / tuples     : slice::chunks -> {:?}",
        v.chunks(4).collect::<Vec<_>>()
    );
    println!(
        "tuple_windows       : slice::windows -> {:?}",
        v.windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>()
    );
    let a = [1, 3, 5];
    let b = [2, 4];
    let inter: Vec<i32> = a
        .iter()
        .zip(b.iter())
        .flat_map(|(x, y)| [*x, *y])
        .chain(a.iter().skip(b.len()).copied())
        .collect();
    println!("interleave(交错)    : zip+flat_map+chain -> {inter:?}");
    println!(
        "join(分隔拼接)      : Vec<String>::join -> {}",
        ["a", "b"].join("/")
    );
    let words = ["apple", "avocado", "banana", "blueberry", "cherry"];
    let mut groups: BTreeMap<char, Vec<&str>> = BTreeMap::new();
    for w in words {
        groups.entry(w.chars().next().unwrap()).or_default().push(w);
    }
    println!("into_group_map      : entry().or_default() -> {groups:?}");
    println!(
        "cartesian_product   : flat_map+map -> {:?}",
        (1..=2)
            .flat_map(|x| ['a', 'b'].map(move |c| (x, c)))
            .collect::<Vec<_>>()
    );
    let counts = ["a", "b", "a"].iter().fold(BTreeMap::new(), |mut m, w| {
        *m.entry(*w).or_insert(0) += 1;
        m
    });
    println!("counts(频次表)      : fold+entry -> {counts:?}");
    println!("sorted()            : collect Vec + sort -> {:?}", {
        let mut t = vec![3, 1, 2];
        t.sort();
        t
    });
    println!(
        "minmax              : fold -> {:?}",
        v.iter()
            .fold((i32::MAX, i32::MIN), |(lo, hi), &x| (lo.min(x), hi.max(x)))
    );
    println!("intersperse(间隔插入, 仍是 nightly): 用 join 或 flat_map + skip(1)");
    println!("array_chunks(nightly): 用 slice.as_chunks::<N>() 或 chunks_exact(N)");
}

fn main() {
    section_constructors();
    section_lazy();
    section_adapters();
    section_consumers();
    section_collect();
    section_custom();
    section_missing();
}
