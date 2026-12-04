//! s02 Option / Result 全方法巡礼: 按"想做什么"分组, 每组都对比相近的方法
//!
//! 运行: `cargo run -p lab --bin s02_option_result_methods`
//!
//! 观察输出:
//! - unwrap_or / unwrap_or_else / unwrap_or_default 谁会提前求值(用计数器 `calls` 证明);
//! - map vs and_then, ok_or vs ok_or_else, filter / take / replace / take_if / get_or_insert_with 对"原 Option"的改动;
//! - as_ref / as_mut / as_deref 为什么能避免移动; transpose / flatten / zip / xor / unzip;
//! - Result 的 map_err / and_then / or_else / ok / err / inspect_err / is_ok_and, 以及 collect/sum 进 Result/Option;
//! - `?` 在 Option 与 Result 中的行为, 以及 `From` 自动转换错误类型。
//!
//! 试着改改:
//! 1. 把 `section_eager_vs_lazy` 里 `unwrap_or(expensive("a"))` 的参数换成 `unwrap_or_else(|| expensive("a"))`,
//!    观察 `calls` 计数从 1 变成 0(Some 时闭包根本不会被调用)。
//! 2. 在 `section_borrow` 里把 `name.as_ref().map(|s| s.len())` 改成 `name.map(|s| s.len())`,
//!    然后在后面再用一次 `name`, 编译器报 `E0382`: borrow of moved value: `name`。
//! 3. 把 `let n: Option<i32> = "12".parse().ok();` 改成 `let n: i32 = "12".parse().ok();`,
//!    首个错误是 `E0308` mismatched types (expected `i32`, found `Option<_>`), 后面还会连带 `E0599`。
//! 4. 在 `fn first_even_square` 里把 `find(..)?` 换成 `find(..).unwrap()`, 传入没有偶数的切片(`&[1, 3]`), 程序会 panic:
//!    `called `Option::unwrap()` on a `None` value`。
//! 5. 在返回 `Option` 的函数里对 `Result` 使用 `?`(例如 `"1".parse::<i32>()?`), 得到 `E0277`:
//!    the `?` operator can only be used on `Option`s, not `Result`s, in a function that returns `Option`
//!    (编译器还会提示 `.ok()?`)。

// 本演示为了"一眼看清返回值", 到处在字面量 Some/None 上调用方法, 这正是下面几条 clippy 提示要抓的坏味道;
// 真实代码里这些值来自运行时数据, 所以这里刻意放行。
#![allow(
    clippy::unnecessary_literal_unwrap,
    clippy::unnecessary_lazy_evaluations,
    clippy::useless_vec
)]

use std::cell::Cell;
use std::collections::HashMap;
use std::num::ParseIntError;

thread_local! {
    // 用线程局部计数器记录"昂贵计算"被调用了几次, 以观察是否被提前求值
    static CALLS: Cell<u32> = const { Cell::new(0) };
}

fn expensive(tag: &str) -> String {
    CALLS.with(|c| c.set(c.get() + 1));
    format!("expensive({tag})")
}

fn calls() -> u32 {
    CALLS.with(|c| c.replace(0))
}

fn section_inspect_and_extract() {
    println!("== 1. 判断与取值 ==");
    let some = Some(3);
    let none: Option<i32> = None;
    println!("is_some={} is_none={}", some.is_some(), none.is_none());
    println!(
        "is_some_and(>2)={} is_none_or(>5)={}",
        some.is_some_and(|x| x > 2),
        some.is_none_or(|x| x > 5)
    );
    println!(
        "None.is_none_or(..)={} (None 时恒为 true)",
        none.is_none_or(|x| x > 5)
    );
    println!(
        "unwrap_or(0)={} unwrap_or_default()={}",
        none.unwrap_or(0),
        none.unwrap_or_default()
    );
    println!("expect 会 panic 并带上你的消息; unwrap 的消息是固定的");
    let words: Option<Vec<&str>> = None;
    println!(
        "None::<Vec>.unwrap_or_default() = {:?}",
        words.unwrap_or_default()
    );
}

fn section_eager_vs_lazy() {
    println!("\n== 2. 急切 vs 惰性: unwrap_or / unwrap_or_else ==");
    let _ = calls();
    let a = Some("hit".to_string()).unwrap_or(expensive("a"));
    println!(
        "unwrap_or(expensive) -> {a}, expensive 被调用 {} 次(即使是 Some!)",
        calls()
    );
    let b = Some("hit".to_string()).unwrap_or_else(|| expensive("b"));
    println!("unwrap_or_else(|| expensive) -> {b}, 调用 {} 次", calls());
    let c = None.unwrap_or_else(|| expensive("c"));
    println!("None.unwrap_or_else -> {c}, 调用 {} 次", calls());
    let r = None::<i32>.ok_or(expensive("d"));
    println!("ok_or(expensive) -> {r:?}, 调用 {} 次", calls());
    let r = None::<i32>.ok_or_else(|| expensive("e"));
    println!("ok_or_else -> {r:?}, 调用 {} 次", calls());
}

fn section_transform() {
    println!("\n== 3. 变换: map / and_then / filter / or / and / xor / zip ==");
    let n: Option<i32> = "12".parse().ok();
    println!("parse().ok() = {n:?}");
    println!("map(+1)             = {:?}", n.map(|x| x + 1));
    println!("map 返回 Option 会嵌套 = {:?}", n.map(|x| x.checked_sub(1)));
    println!(
        "and_then 拍平        = {:?}",
        n.and_then(|x| x.checked_sub(1))
    );
    println!(
        "filter(偶数)         = {:?} / filter(奇数) = {:?}",
        n.filter(|x| x % 2 == 0),
        n.filter(|x| x % 2 == 1)
    );
    println!("map_or(0, *2)        = {}", n.map_or(0, |x| x * 2));
    println!(
        "map_or_else(默认闭包) = {}",
        None::<i32>.map_or_else(|| -1, |x| x * 2)
    );
    println!(
        "inspect 窥探(不改值)  = {:?}",
        n.inspect(|x| println!("  (窥探到 {x})"))
    );
    let a = Some(1);
    let b = Some(2);
    let z: Option<i32> = None;
    println!("or  : {:?} {:?} {:?}", a.or(b), z.or(b), z.or(z));
    println!("and : {:?} {:?} {:?}", a.and(b), z.and(b), a.and(z));
    println!("xor : {:?} {:?} {:?}", a.xor(b), a.xor(z), z.xor(b));
    println!("or_else: {:?}", z.or_else(|| Some(99)));
    println!("zip  : {:?} {:?}", a.zip(b), a.zip(z));
    let (l, r): (Option<i32>, Option<&str>) = Some((1, "x")).unzip();
    println!("unzip: {l:?} {r:?}");
}

fn section_mutate() {
    println!("\n== 4. 原地修改: take / replace / insert / get_or_insert_with / take_if ==");
    let mut slot = Some(5);
    let taken = slot.take();
    println!("take          : 取出 {taken:?}, 原位置变成 {slot:?}");
    let old = slot.replace(7);
    println!("replace(7)    : 旧值 {old:?}, 现在 {slot:?}");
    let old = slot.replace(8);
    println!("replace(8)    : 旧值 {old:?}, 现在 {slot:?}");
    let r = slot.insert(9); // 无条件覆盖, 并返回 &mut T
    *r += 1;
    println!("insert(9)+1   : {slot:?}");
    let mut cache: Option<String> = None;
    let v = cache.get_or_insert_with(|| expensive("init"));
    v.push('!');
    println!("get_or_insert_with: {cache:?}, 调用 {} 次", calls());
    let _ = cache.get_or_insert_with(|| expensive("again"));
    println!("再次调用: 已有值, 闭包调用 {} 次", calls());
    let mut d: Option<Vec<i32>> = None;
    d.get_or_insert_default().push(1);
    println!("get_or_insert_default: {d:?}");
    let mut t = Some(10);
    println!("take_if(>5)   : {:?}, 剩下 {t:?}", t.take_if(|x| *x > 5));
    let mut t = Some(1);
    println!("take_if(>5)   : {:?}, 剩下 {t:?}", t.take_if(|x| *x > 5));
    let mut m = Some(1);
    if let Some(x) = m.as_mut() {
        *x += 41;
    }
    println!("as_mut 就地改 : {m:?}");
}

fn section_borrow() {
    println!("\n== 5. 借用: as_ref / as_mut / as_deref / copied / cloned ==");
    let name: Option<String> = Some("Ferris".to_string());
    // as_ref: Option<String> -> Option<&String>, 不消耗 name
    let len = name.as_ref().map(|s| s.len());
    // as_deref: Option<String> -> Option<&str>, 一步脱掉 String 这一层
    let slice: Option<&str> = name.as_deref();
    println!("len={len:?} slice={slice:?} name 仍可用: {name:?}");
    let nums = vec![10, 20, 30];
    let first: Option<&i32> = nums.first();
    println!("first()={first:?} copied()={:?}", first.copied()); // Copy 类型用 copied
    let names = vec!["a".to_string()];
    println!("cloned()={:?}", names.first().cloned()); // 非 Copy 用 cloned
    let boxed: Option<Box<i32>> = Some(Box::new(5));
    println!("Option<Box<i32>>.as_deref()={:?}", boxed.as_deref());
    let mut owned: Option<String> = Some("hi".into());
    if let Some(s) = owned.as_deref_mut() {
        s.make_ascii_uppercase();
    }
    println!("as_deref_mut: {owned:?}");
    println!(
        "as_slice: {:?} / {:?}",
        Some(1).as_slice(),
        None::<i32>.as_slice()
    );
    for x in Some(1).iter().chain(None.iter()).chain(Some(3).iter()) {
        print!("iter 遍历 Option: {x} ");
    }
    println!();
}

fn section_nesting() {
    println!("\n== 6. 嵌套: flatten / transpose ==");
    let nested: Option<Option<i32>> = Some(Some(1));
    println!(
        "flatten: {:?} {:?}",
        nested.flatten(),
        Some(None::<i32>).flatten()
    );
    let o: Option<Result<i32, String>> = Some(Ok(1));
    let t: Result<Option<i32>, String> = o.transpose();
    println!("Option<Result>.transpose() = {t:?}");
    let o: Option<Result<i32, String>> = Some(Err("bad".into()));
    println!("Some(Err).transpose()      = {:?}", o.transpose());
    let o: Option<Result<i32, String>> = None;
    println!("None.transpose()           = {:?}", o.transpose());
    let rr: Result<Result<i32, String>, String> = Ok(Ok(2));
    println!("Result::flatten(1.89+)     = {:?}", rr.flatten());
}

fn section_result() {
    println!("\n== 7. Result 专属: map_err / and_then / or_else / ok / err ... ==");
    let good: Result<i32, ParseIntError> = "42".parse();
    let bad: Result<i32, ParseIntError> = "x".parse();
    println!("good={good:?}\nbad ={bad:?}");
    println!(
        "is_ok_and(>40)={} is_err_and(..)={}",
        good.clone().is_ok_and(|x| x > 40),
        bad.clone()
            .is_err_and(|e| e.to_string().contains("invalid"))
    );
    println!(
        "map_err -> String : {:?}",
        bad.clone().map_err(|e| format!("解析失败: {e}"))
    );
    println!(
        "and_then(checked_mul): {:?}",
        good.clone().map(|x| x.checked_mul(2))
    );
    println!(
        "or_else(恢复为 0)    : {:?}",
        bad.clone().or_else(|_| Ok::<i32, ParseIntError>(0))
    );
    println!(
        "ok()={:?} err()={:?}",
        good.clone().ok(),
        bad.clone().err().map(|e| e.to_string())
    );
    println!(
        "unwrap_or={} unwrap_or_default={} unwrap_or_else(len)={}",
        bad.clone().unwrap_or(-1),
        bad.clone().unwrap_or_default(),
        bad.clone().unwrap_or_else(|e| e.to_string().len() as i32)
    );
    println!(
        "map_or={} map_or_else={}",
        good.clone().map_or(0, |x| x + 1),
        bad.clone().map_or_else(|_| -1, |x| x + 1)
    );
    println!("unwrap_err()={}", bad.clone().unwrap_err());
    let _ = good.clone().inspect(|x| println!("  inspect Ok: {x}"));
    let _ = bad.clone().inspect_err(|e| println!("  inspect_err: {e}"));
    println!(
        "as_ref().map(..) 不消耗: {:?}",
        good.as_ref().map(|x| x + 1)
    );
    println!("expect_err: {}", bad.clone().expect_err("应该是 Err"));
    println!("iter: {:?}", good.iter().collect::<Vec<_>>());
    let r: Result<&i32, ()> = Ok(&5);
    println!("copied: {:?}", r.copied());
    println!(
        "and/or: {:?} {:?}",
        good.clone().and(Ok::<&str, ParseIntError>("next")),
        bad.clone().or(Ok::<i32, ()>(7))
    );
}

fn section_collect() {
    println!("\n== 8. collect / sum / product 进 Result 与 Option ==");
    let r: Result<Vec<i32>, _> = "1,2,3".split(',').map(str::parse::<i32>).collect();
    println!("全部成功 -> {r:?}");
    let r: Result<Vec<i32>, _> = "1,x,3,y".split(',').map(str::parse::<i32>).collect();
    println!("遇到第一个错误就停 -> {r:?}");
    let o: Option<Vec<i32>> = ["1", "2"].iter().map(|s| s.parse().ok()).collect();
    println!("Option<Vec> -> {o:?}");
    let sum: Option<i32> = [Some(1), Some(2)].into_iter().sum();
    let sum_none: Option<i32> = [Some(1), None].into_iter().sum();
    println!("sum Option: {sum:?} {sum_none:?}");
    let prod: Result<i32, String> = [Ok(2), Ok(5)].into_iter().product();
    println!("product Result: {prod:?}");
    let (oks, errs): (Vec<_>, Vec<_>) = ["1", "x", "3"]
        .iter()
        .map(|s| s.parse::<i32>())
        .partition(|r| r.is_ok());
    println!("partition: oks={} errs={}", oks.len(), errs.len());
    let good: Vec<i32> = ["1", "x", "3"]
        .iter()
        .filter_map(|s| s.parse().ok())
        .collect();
    println!("filter_map(ok) 忽略错误 = {good:?}");
    #[allow(clippy::map_flatten)] // 刻意展示 flatten; 惯用写法是 flat_map 或 filter_map(Result::ok)
    let flat: Vec<i32> = ["1", "x", "3"]
        .iter()
        .map(|s| s.parse::<i32>())
        .flatten()
        .collect(); // Result 实现了 IntoIterator
    println!("flatten 同样丢掉 Err = {flat:?}");
}

#[derive(Debug)]
enum AppError {
    Parse(ParseIntError),
    Negative(i32),
}

impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError::Parse(e)
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::Parse(e) => write!(f, "不是整数: {e}"),
            AppError::Negative(n) => write!(f, "不能为负: {n}"),
        }
    }
}

fn parse_positive(s: &str) -> Result<i32, AppError> {
    let n: i32 = s.trim().parse()?; // ParseIntError 经 From 自动转成 AppError
    if n < 0 {
        return Err(AppError::Negative(n));
    }
    Ok(n)
}

fn first_even_square(xs: &[i32]) -> Option<i32> {
    let first = xs.iter().find(|x| **x % 2 == 0)?; // None 时提前 return None
    first.checked_mul(*first)
}

fn lookup(map: &HashMap<&str, &str>, k: &str) -> Option<usize> {
    let v = map.get(k)?;
    Some(v.len())
}

fn section_question_mark() {
    println!("\n== 9. ? 运算符 ==");
    println!("{:?}", parse_positive(" 5 "));
    println!("{:?}", parse_positive("-3"));
    println!("{:?}", parse_positive("abc"));
    if let Err(e) = parse_positive("-3") {
        println!("Display: {e}");
    }
    if let Err(e) = parse_positive("abc") {
        println!("Display: {e}");
    }
    println!(
        "{:?} {:?}",
        first_even_square(&[1, 3, 4]),
        first_even_square(&[1, 3])
    );
    let m = HashMap::from([("k", "value")]);
    println!("{:?} {:?}", lookup(&m, "k"), lookup(&m, "zz"));
}

fn main() {
    section_inspect_and_extract();
    section_eager_vs_lazy();
    section_transform();
    section_mutate();
    section_borrow();
    section_nesting();
    section_result();
    section_collect();
    section_question_mark();
}
