//! `Option` / `Result` 组合子速查，一条一个例子，输出就是答案。
//!
//! 运行: `cargo run -p lab --bin i17_option_result_chains`
//!
//! 观察输出: 每行形如 `表达式 => 结果`，按小节分组:
//! - `== 1 ==` 变换: map / map_or / and_then / filter / zip / flatten / transpose
//! - `== 2 ==` 取值: unwrap_or / unwrap_or_else / unwrap_or_default / ok_or / ok_or_else / expect 的使用场合
//! - `== 3 ==` 引用与所有权: as_ref / as_deref / as_mut / take / replace / copied / cloned / get_or_insert_with
//! - `== 4 ==` Result 专属: map_err / or_else / ok / err / inspect_err / is_ok_and
//! - `== 5 ==` 迭代器收集: collect::<Result<Vec<_>,_>>() / Option<Vec> / sum / product / try_fold / partition
//! - `== 6 ==` `?` 用在 Option 上、let-else、let 链 (let chains)、bool::then
//!
//! 试着改改:
//! 1. 在 `section_collect` 里把 `["1", "2", "x", "4"]` 换成全是合法数字: `collect::<Result<_,_>>()` 变成 `Ok([...])`。
//!    再换成 `["x", "y"]`: 只返回**第一个**错误 (短路，后面的 "y" 根本没被解析)。
//! 2. 把 `section_ref` 里的 `name.as_deref()` 换成 `name.as_ref()`: 类型从 `Option<&str>` 变成 `Option<&String>`，
//!    和 `Some("bob")` 比较时 E0308 mismatched types。
//! 3. 把 `section_ref` 里 `let taken = slot.take();` 之后再 `println!("{slot:?}")`: 看到 `None`;
//!    而 `Option::clone` 之后原值不变——体会 `take` 是"移走并留下 None"。
//! 4. 把 `section_try` 里 `first_even_square` 的 `?` 换成 `.unwrap()`:
//!    遇到没有偶数的输入会 panic `called `Option::unwrap()` on a `None` value`。

use std::collections::HashMap;
use std::num::ParseIntError;

// 演示直接对字面量 Some/None 调用组合子，clippy 会正确地指出"这可以直接化简"; 真实代码里值来自运行时。
#[allow(
    clippy::unnecessary_map_on_constructor,
    clippy::unnecessary_literal_unwrap
)]
fn section_transform() {
    println!("== 1. 变换 ==");
    let some = Some(4);
    let none: Option<i32> = None;
    println!(
        "  Some(4).map(|n| n * 2)                 => {:?}",
        some.map(|n| n * 2)
    );
    println!(
        "  None.map(|n| n * 2)                    => {:?}",
        none.map(|n| n * 2)
    );
    println!(
        "  Some(4).map_or(0, |n| n + 1)           => {}",
        some.map_or(0, |n| n + 1)
    );
    println!(
        "  None.map_or_else(|| -1, |n| n + 1)     => {}",
        none.map_or_else(|| -1, |n| n + 1)
    );
    // and_then = flat_map: 闭包本身返回 Option，避免 Option<Option<_>>
    let half = |n: i32| if n % 2 == 0 { Some(n / 2) } else { None };
    println!(
        "  Some(8).and_then(half).and_then(half)  => {:?}",
        Some(8).and_then(half).and_then(half)
    );
    println!(
        "  Some(6).and_then(half).and_then(half)  => {:?}",
        Some(6).and_then(half).and_then(half)
    );
    println!(
        "  Some(8).map(half)  (套了两层!)         => {:?}",
        Some(8).map(half)
    );
    println!(
        "  Some(Some(1)).flatten()                => {:?}",
        Some(Some(1)).flatten()
    );
    println!(
        "  Some(4).filter(|n| *n > 5)             => {:?}",
        some.filter(|n| *n > 5)
    );
    println!(
        "  Some(1).zip(Some('a'))                 => {:?}",
        Some(1).zip(Some('a'))
    );
    println!(
        "  Some(1).or(Some(9)) / None.or(Some(9)) => {:?} / {:?}",
        Some(1).or(Some(9)),
        none.or(Some(9))
    );
    println!(
        "  Some(1).xor(None)                      => {:?}",
        Some(1).xor(None::<i32>)
    );
    println!(
        "  Some(4).is_some_and(|n| n > 3)         => {}",
        some.is_some_and(|n| n > 3)
    );
    println!(
        "  None.is_none_or(|n| n > 3)             => {}",
        none.is_none_or(|n| n > 3)
    );
    // transpose: Option<Result<T,E>> <-> Result<Option<T>,E>
    let o: Option<Result<i32, ParseIntError>> = Some("5".parse());
    println!(
        "  Some(Ok(5)).transpose()                => {:?}",
        o.transpose()
    );
    let o: Option<Result<i32, ParseIntError>> = Some("x".parse());
    println!(
        "  Some(Err(..)).transpose()              => {:?}",
        o.transpose()
    );
    let o: Option<Result<i32, ParseIntError>> = None;
    println!(
        "  None.transpose()                       => {:?}",
        o.transpose()
    );
    // 典型用途: 可选配置项 Option<&str> -> 解析 -> 要的是 Result<Option<i32>, _>
    let cfg: Option<&str> = Some("42");
    let parsed: Result<Option<i32>, _> = cfg.map(str::parse::<i32>).transpose();
    println!("  可选配置解析 Option<&str> -> Result<Option<i32>> => {parsed:?}");
}

#[allow(
    clippy::unnecessary_literal_unwrap,
    clippy::unnecessary_lazy_evaluations
)]
fn section_unwrap() {
    println!("\n== 2. 取值 ==");
    let none: Option<i32> = None;
    println!(
        "  None.unwrap_or(7)                => {}",
        none.unwrap_or(7)
    );
    println!(
        "  None.unwrap_or_else(|| 7 * 6)    => {} (闭包惰性)",
        none.unwrap_or_else(|| 7 * 6)
    );
    println!(
        "  None.unwrap_or_default()         => {}",
        none.unwrap_or_default()
    );
    println!(
        "  None::<String>.unwrap_or_default() => {:?}",
        None::<String>.unwrap_or_default()
    );
    println!(
        "  None.ok_or(\"missing\")            => {:?}",
        none.ok_or("missing")
    );
    println!(
        "  None.ok_or_else(|| format!(..))  => {:?}",
        none.ok_or_else(|| format!("missing #{}", 3))
    );
    // 对比: unwrap_or(expensive()) 总是先算 expensive()
    fn expensive() -> i32 {
        println!("    (expensive 被调用)");
        99
    }
    println!(
        "  Some(1).unwrap_or(expensive())      => {}",
        Some(1).unwrap_or(expensive())
    );
    println!(
        "  Some(1).unwrap_or_else(expensive)   => {}",
        Some(1).unwrap_or_else(expensive)
    );
    // expect: 用来表达"这里不可能失败"的不变量，信息写"为什么不可能"
    let v = [3, 1, 2];
    let max = v.iter().max().expect("vec was just built with 3 elements");
    println!("  expect 例: max = {max}");
}

fn section_ref() {
    println!("\n== 3. 引用与所有权 ==");
    let name: Option<String> = Some("bob".to_string());
    // &Option<String> -> Option<&str>
    println!("  name.as_deref()            => {:?}", name.as_deref());
    println!(
        "  name.as_deref() == Some(\"bob\") => {}",
        name.as_deref() == Some("bob")
    );
    println!(
        "  name.as_ref().map(|s| s.len()) => {:?}",
        name.as_ref().map(|s| s.len())
    );
    println!("  (name 没被移走: {name:?})");

    let mut slot = Some(3);
    if let Some(x) = slot.as_mut() {
        *x += 1;
    }
    println!("  as_mut 之后 = {slot:?}");
    let taken = slot.take();
    println!("  take(): 取走 {taken:?}, slot 变成 {slot:?}");
    let old = slot.replace(10);
    println!("  replace(10): 旧值 {old:?}, 现在 {slot:?}");
    let mut cache: Option<Vec<i32>> = None;
    cache.get_or_insert_with(Vec::new).push(1);
    cache.get_or_insert_with(Vec::new).push(2);
    println!("  get_or_insert_with 两次 push => {cache:?}");

    let nums = [10, 20, 30];
    println!(
        "  nums.first() = {:?} -> .copied() = {:?}",
        nums.first(),
        nums.first().copied()
    );
    let words = ["a".to_string(), "b".to_string()];
    println!(
        "  words.first().cloned()     => {:?}",
        words.first().cloned()
    );
    // 常见写法: map.get(k).copied().unwrap_or(0)
    let mut counts: HashMap<&str, u32> = HashMap::new();
    counts.insert("x", 2);
    println!(
        "  counts.get(\"x\").copied().unwrap_or(0) => {}",
        counts.get("x").copied().unwrap_or(0)
    );
    println!(
        "  counts.get(\"y\").copied().unwrap_or(0) => {}",
        counts.get("y").copied().unwrap_or(0)
    );
    // take_if (Rust 1.80): 条件满足才取走
    let mut s = Some(5);
    let t = s.take_if(|v| *v > 3);
    println!("  take_if(>3): 取走 {t:?}, 留下 {s:?}");
}

fn section_result() {
    println!("\n== 4. Result 专属 ==");
    let ok: Result<i32, String> = Ok(1);
    let err: Result<i32, String> = Err("boom".into());
    println!(
        "  Ok(1).ok()  / Err.ok()   => {:?} / {:?}",
        ok.clone().ok(),
        err.clone().ok()
    );
    println!("  Err.err()                => {:?}", err.clone().err());
    println!(
        "  err.map_err(|e| e.len()) => {:?}",
        err.clone().map_err(|e| e.len())
    );
    println!(
        "  err.or_else(recover)     => {:?}",
        err.clone().or_else(|e| if e == "boom" {
            Ok::<i32, String>(0)
        } else {
            Err(e)
        })
    );
    println!(
        "  err.unwrap_or_default()  => {}",
        err.clone().unwrap_or_default()
    );
    println!(
        "  ok.is_ok_and(|n| n > 0)  => {}",
        ok.clone().is_ok_and(|n| n > 0)
    );
    println!(
        "  err.is_err_and(|e| e.starts_with('b')) => {}",
        err.clone().is_err_and(|e| e.starts_with('b'))
    );
    // inspect / inspect_err: 在链中间"窥视"而不改变值，用来打日志
    let _ = err
        .clone()
        .inspect_err(|e| println!("  inspect_err 看到: {e}"));
    let r: Result<i32, ParseIntError> = "7x".parse::<i32>();
    println!(
        "  \"7x\".parse() 的错误 Display => {}",
        r.as_ref().unwrap_err()
    );
    // and_then 串联: 每一步都可能失败
    let parse_then_double = |s: &str| s.parse::<i32>().map(|n| n * 2).map_err(|e| e.to_string());
    println!(
        "  parse_then_double(\"21\") => {:?}",
        parse_then_double("21")
    );
    println!(
        "  parse_then_double(\"?\")  => {:?}",
        parse_then_double("?")
    );
    // ok_or / ? 之间互转: Result -> Option 丢掉错误; Option -> Result 补上错误
}

fn section_collect() {
    println!("\n== 5. 迭代器收集 ==");
    let inputs = ["1", "2", "x", "4"];
    // 一次 collect 把 Iterator<Item=Result<T,E>> 变成 Result<Vec<T>,E>，遇到第一个 Err 短路
    let all: Result<Vec<i32>, _> = inputs.iter().map(|s| s.parse::<i32>()).collect();
    println!("  collect::<Result<Vec<_>,_>>()     => {all:?}");
    let good: Result<Vec<i32>, _> = ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).collect();
    println!("  全部合法                          => {good:?}");
    // Option 同理
    let opts: Option<Vec<u32>> = ["a", "b"]
        .iter()
        .map(|s| s.chars().next().and_then(|c| c.to_digit(16)))
        .collect();
    println!("  collect::<Option<Vec<_>>>()       => {opts:?}");
    // sum / product 也能直接吃 Result / Option
    let total: Result<i32, _> = ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).sum();
    println!("  sum::<Result<i32,_>>()            => {total:?}");
    let total: Result<i32, _> = inputs.iter().map(|s| s.parse::<i32>()).sum();
    println!("  含坏数据 sum                      => {total:?}");
    let prod: Option<u32> = [Some(2), Some(5)].into_iter().product();
    println!("  product::<Option<u32>>()          => {prod:?}");
    // try_fold: 带"可能失败"的折叠，checked_add 溢出就短路
    let r = [100u8, 100, 100]
        .iter()
        .try_fold(0u8, |acc, &x| acc.checked_add(x));
    println!("  try_fold + checked_add (溢出)     => {r:?}");
    let r = [10u8, 20, 30]
        .iter()
        .try_fold(0u8, |acc, &x| acc.checked_add(x));
    println!("  try_fold + checked_add (正常)     => {r:?}");
    // 想保留所有成功、同时收集所有错误: partition 或 filter_map
    let (oks, errs): (Vec<_>, Vec<_>) = inputs
        .iter()
        .map(|s| s.parse::<i32>())
        .partition(Result::is_ok);
    let oks: Vec<i32> = oks.into_iter().map(Result::unwrap).collect();
    println!("  partition: oks={oks:?}, errs 个数={}", errs.len());
    let only_ok: Vec<i32> = inputs.iter().filter_map(|s| s.parse().ok()).collect();
    println!("  filter_map(.ok()) 悄悄丢掉错误    => {only_ok:?}");
    let flat: Vec<i32> = inputs.iter().flat_map(|s| s.parse::<i32>()).collect(); // Result 实现了 IntoIterator，所以 flat_map 直接吃
    println!("  flat_map(parse) 同上         => {flat:?}");
    // try_for_each: 副作用 + 短路
    let r: Result<(), String> = [1, 2, 3].iter().try_for_each(|&n| {
        if n < 3 {
            Ok(())
        } else {
            Err(format!("hit {n}"))
        }
    });
    println!("  try_for_each                      => {r:?}");
}

fn first_even_square(v: &[i32]) -> Option<i32> {
    // ? 用在 Option 上: None 就提前 return None
    let e = v.iter().find(|n| *n % 2 == 0)?;
    Some(e * e)
}

fn describe(input: Option<&str>) -> String {
    // let-else: 解构失败走 else 分支必须发散 (return/continue/break/panic)，主线保持不缩进
    let Some(s) = input else {
        return "no input".to_string();
    };
    let Ok(n) = s.parse::<i32>() else {
        return format!("{s:?} is not a number");
    };
    format!("number {n}")
}

fn section_try() {
    println!("\n== 6. ? / let-else / let 链 / bool::then ==");
    println!(
        "  first_even_square([1,3,4,6]) => {:?}",
        first_even_square(&[1, 3, 4, 6])
    );
    println!(
        "  first_even_square([1,3])     => {:?}",
        first_even_square(&[1, 3])
    );
    for input in [None, Some("12"), Some("zz")] {
        println!("  describe({input:?}) => {}", describe(input));
    }
    // let 链 (edition 2024 稳定): if let 与布尔条件用 && 连起来
    let map: HashMap<&str, &str> = HashMap::from([("port", "8080"), ("host", "")]);
    for key in ["port", "host", "none"] {
        if let Some(raw) = map.get(key)
            && !raw.is_empty()
            && let Ok(n) = raw.parse::<u16>()
        {
            println!("  let 链: {key} => 有效端口 {n}");
        } else {
            println!("  let 链: {key} => 不满足");
        }
    }
    // bool -> Option
    let n = 10;
    println!(
        "  (n > 5).then_some(\"big\")      => {:?}",
        (n > 5).then_some("big")
    );
    println!(
        "  (n < 5).then(|| format!(..))   => {:?}",
        (n < 5).then(|| format!("computed {n}"))
    );
}

fn main() {
    section_transform();
    section_unwrap();
    section_ref();
    section_result();
    section_collect();
    section_try();
}
