//! # c13_iterator_collect：`collect` 能变出什么？（`FromIterator` 全家桶）
//!
//! 运行：`cargo run -p lab --bin c13_iterator_collect`
//!
//! `collect()` 的返回类型由“你想要什么”决定，所以必须写类型：变量标注、turbofish `::<T>`，
//! 或者让上下文（函数返回值、参数）推断出来。
//!
//! 观察：
//! - 步骤 1：Vec / VecDeque / HashSet / BTreeSet / HashMap / BTreeMap / String / Box<[T]> / Rc<[T]>
//! - 步骤 2：`Result<Vec<_>, E>` 和 `Option<Vec<_>>`：遇到第一个失败就短路
//! - 步骤 3：`collect::<String>()` 的几个来源：char、&str、String；`join` vs `collect`
//! - 步骤 4：`Vec<(K,V)>` 与 `HashMap` 互转；`unzip`；`extend` 追加到已有集合
//! - 步骤 5：为自己的类型实现 `FromIterator` / `Extend`，从此你的类型也能 `collect()`
//! - 步骤 6：`sum` / `product` 同样靠 `Sum` / `Product` trait：对 `Option` / `Result` / 自定义类型也能用
//!
//! ## 试着改改
//! 1. 步骤 1：把 `let v: Vec<_> = ...` 改成 `let v = ...collect();`：E0283 / E0282（类型注解缺失）。
//! 2. 步骤 2：把 `["1","2","x"]` 的 `"x"` 改成合法数字，观察结果从 Err 变成 Ok。
//! 3. 步骤 4：重复的 key 进 `HashMap` 时后者覆盖前者；试着打印确认。
//! 4. 步骤 5：删掉 `impl FromIterator for Bag`，`collect::<Bag>()` 会 E0277（`Bag` 没有实现 `FromIterator`）。

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::rc::Rc;

fn main() {
    step1_collections();
    step2_result_option();
    step3_strings();
    step4_maps_and_extend();
    step5_custom_from_iterator();
    step6_sum_product_traits();
}

fn step1_collections() {
    println!("== 步骤 1: 收集到各种容器 ==");
    let v: Vec<i32> = (1..=5).collect();
    println!("  Vec        {v:?}");
    // turbofish：不想单独写 let 类型时用，`_` 让编译器推断元素类型
    println!("  turbofish  {:?}", (1..=3).collect::<Vec<_>>());

    let dq: VecDeque<_> = (1..=3).collect();
    println!("  VecDeque   {dq:?}");

    let hs: HashSet<_> = [1, 2, 2, 3, 3, 3].into_iter().collect();
    let mut hs_sorted: Vec<_> = hs.iter().copied().collect(); // HashSet 顺序不定，排序后再显示
    hs_sorted.sort();
    println!("  HashSet    去重后 {hs_sorted:?}（共 {} 个）", hs.len());

    let bs: BTreeSet<_> = [5, 1, 3, 1].into_iter().collect();
    println!("  BTreeSet   {bs:?}（自动排序去重）");

    let hm: HashMap<_, _> = [("a", 1), ("b", 2)].into_iter().collect();
    let mut keys: Vec<_> = hm.keys().copied().collect();
    keys.sort();
    println!("  HashMap    键 {keys:?}，a -> {:?}", hm.get("a"));

    let bm: BTreeMap<_, _> = ["x", "y", "z"]
        .iter()
        .enumerate()
        .map(|(i, s)| (*s, i))
        .collect();
    println!("  BTreeMap   {bm:?}");

    let boxed: Box<[i32]> = (1..=3).collect();
    println!("  Box<[T]>   {boxed:?}（没有多余容量，比 Vec 少一个字段）");
    let shared: Rc<[i32]> = (1..=3).collect();
    println!("  Rc<[T]>    {shared:?}");

    // 收集到 () ：只为了驱动迭代并检查错误，见下一步 try 的变体
    let unit: () = [(), (), ()].into_iter().collect();
    println!("  ()         {unit:?}");
}

fn step2_result_option() {
    println!("\n== 步骤 2: 收集 Result / Option ==");
    // Result<Vec<T>, E>：全部 Ok 才得到 Ok(Vec)，遇到第一个 Err 立即返回，后面的不再解析
    let r: Result<Vec<i32>, _> = ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).collect();
    println!("  全部成功   {r:?}");
    let r: Result<Vec<i32>, _> = ["1", "x", "y"].iter().map(|s| s.parse::<i32>()).collect();
    println!("  遇到错误   {r:?}（只报告第一个错误 \"x\"，\"y\" 根本没被解析）");

    // 通过副作用验证短路
    let mut tried = vec![];
    let r: Result<Vec<i32>, String> = ["1", "x", "3"]
        .iter()
        .map(|s| {
            tried.push(*s);
            s.parse::<i32>().map_err(|e| e.to_string())
        })
        .collect();
    println!("  实际尝试过 {tried:?}，结果 {r:?}");

    // Option<Vec<T>>：任意一个 None 则整体 None
    let o: Option<Vec<u32>> = "123".chars().map(|c| c.to_digit(10)).collect();
    println!("  Option 全是数字   {o:?}");
    let o: Option<Vec<u32>> = "1a3".chars().map(|c| c.to_digit(10)).collect();
    println!("  Option 含非数字   {o:?}");

    // 想保留所有错误怎么办？先 partition 再分别 unwrap。
    let (oks, errs): (Vec<_>, Vec<_>) = ["1", "x", "3", "y"]
        .iter()
        .map(|s| s.parse::<i32>())
        .partition(|r| r.is_ok());
    let oks: Vec<i32> = oks.into_iter().map(Result::unwrap).collect();
    let errs: Vec<_> = errs.into_iter().map(Result::unwrap_err).collect();
    println!("  partition 分离     成功 {oks:?}，错误数 {}", errs.len());

    // 想忽略错误：filter_map(Result::ok) / flatten
    let nums: Vec<i32> = ["1", "x", "3"].iter().flat_map(|s| s.parse()).collect();
    println!("  忽略错误           {nums:?}");
}

fn step3_strings() {
    println!("\n== 步骤 3: 收集成 String ==");
    let s: String = ['R', 'u', 's', 't'].into_iter().collect();
    println!("  从 char       {s:?}");
    let s: String = ["foo", "bar", "baz"].into_iter().collect();
    println!("  从 &str       {s:?}（直接拼接，没有分隔符）");
    let s: String = vec![String::from("一"), String::from("二")]
        .into_iter()
        .collect();
    println!("  从 String     {s:?}");
    let s = ["a", "b", "c"].join("-");
    println!("  slice::join   {s:?}（有分隔符用 join）");
    let s: String = "hello world"
        .split(' ')
        .map(|w| {
            let mut cs = w.chars();
            match cs.next() {
                Some(f) => f.to_uppercase().chain(cs).collect::<String>(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    println!("  首字母大写     {s:?}");
    let rev: String = "abc".chars().rev().collect();
    println!("  反转字符串     {rev:?}");
}

fn step4_maps_and_extend() {
    println!("\n== 步骤 4: Map 与 extend ==");
    let names = ["小明", "小红", "小刚"];
    let scores = [90, 85, 70];
    let m: BTreeMap<_, _> = names.iter().zip(scores.iter()).collect();
    println!("  zip -> BTreeMap  {m:?}");

    // 重复 key：后者覆盖前者
    let m: HashMap<_, _> = [("k", 1), ("k", 2)].into_iter().collect();
    println!("  重复 key         {m:?}（后来者胜）");

    // Map -> Vec<(K,V)>，再按值排序
    let mut pairs: Vec<(&&str, &i32)> = names.iter().zip(scores.iter()).collect();
    pairs.sort_by_key(|&(_, s)| std::cmp::Reverse(*s));
    println!("  按分数降序       {pairs:?}");

    // extend：往已有集合里追加；Vec/String/HashMap/HashSet 都有
    let mut v = vec![1, 2];
    v.extend([3, 4]);
    v.extend(5..=6);
    v.extend(&[7, 8]); // 对 Copy 元素的 &T 也行
    println!("  Vec::extend      {v:?}");
    let mut s = String::from("ab");
    s.extend(['c', 'd']);
    s.extend(["ef", "gh"]);
    println!("  String::extend   {s:?}");

    // 同时收集到两个集合
    let (small, big): (Vec<_>, Vec<_>) = (1..=6).partition(|&x| x <= 3);
    println!("  partition        {small:?} | {big:?}");
    let (a, b): (Vec<_>, BTreeSet<_>) = [(1, 'x'), (2, 'y'), (3, 'x')].into_iter().unzip();
    println!("  unzip 到不同容器   {a:?} | {b:?}");
}

// ---------------------------------------------------------------------------
// 步骤 5：自己的 FromIterator
// ---------------------------------------------------------------------------

/// 一个“词袋”：统计每个词出现次数。
#[derive(Debug, Default)]
struct Bag {
    counts: BTreeMap<String, usize>,
}

impl<S: Into<String>> FromIterator<S> for Bag {
    fn from_iter<I: IntoIterator<Item = S>>(iter: I) -> Self {
        let mut bag = Bag::default();
        bag.extend(iter);
        bag
    }
}

impl<S: Into<String>> Extend<S> for Bag {
    fn extend<I: IntoIterator<Item = S>>(&mut self, iter: I) {
        for s in iter {
            *self.counts.entry(s.into()).or_insert(0) += 1;
        }
    }
}

fn step5_custom_from_iterator() {
    println!("\n== 步骤 5: 为自己的类型实现 FromIterator / Extend ==");
    let bag: Bag = "to be or not to be".split(' ').collect();
    println!("  collect::<Bag>   {:?}", bag.counts);

    let mut bag2 = Bag::from_iter(["a", "b"]);
    bag2.extend(["a", "c"]);
    println!("  extend 之后      {:?}", bag2.counts);
}

// ---------------------------------------------------------------------------
// 步骤 6：Sum / Product
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
struct Money(i64);

impl std::iter::Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        Money(iter.map(|m| m.0).sum())
    }
}

// 也支持对 &Money 求和（`iter()` 产出引用）
impl<'a> std::iter::Sum<&'a Money> for Money {
    fn sum<I: Iterator<Item = &'a Money>>(iter: I) -> Money {
        iter.copied().sum()
    }
}

fn step6_sum_product_traits() {
    println!("\n== 步骤 6: Sum / Product trait ==");
    let wallet = [Money(100), Money(250), Money(-30)];
    let by_ref: Money = wallet.iter().sum();
    let by_val: Money = wallet.into_iter().sum();
    println!("  自定义 Sum        {by_ref:?} / {by_val:?}");

    let factorial: u64 = (1..=10u64).product();
    println!("  product           10! = {factorial}");

    let total_len: usize = ["ab", "cde"].iter().map(|s| s.len()).sum();
    println!("  sum 的类型由标注决定   {total_len}");
    let f: f64 = [0.1, 0.2, 0.3].iter().sum();
    println!("  f64 求和          {f}（浮点误差：0.1+0.2+0.3 != 0.6）");
}
