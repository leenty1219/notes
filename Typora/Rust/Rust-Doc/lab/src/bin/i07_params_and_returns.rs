//! # i07_params_and_returns：参数与返回值的惯例
//!
//! 运行：`cargo run -p lab --bin i07_params_and_returns`
//!
//! 观察输出：
//! - 第 1 节：参数收"最宽"的借用类型：`&str` 而不是 `&String`，`&[T]` 而不是 `&Vec<T>`；
//! - 第 2 节：`impl Into<String>` / `impl AsRef<str>` / `impl AsRef<Path>` / `impl IntoIterator`；
//! - 第 3 节：返回 `impl Iterator<Item = _> + '_`（不分配）vs `Box<dyn Iterator>`（需要运行时选择时）；
//! - 第 4 节：`Option<&T>`：`as_ref()` / `as_deref()` / `as_deref_mut()`；
//! - 第 5 节：返回值：元组 vs 具名结构体；out-param 反模式；bool 参数 vs 枚举；
//! - 第 6 节：`Option<Option<T>>` 的含义与 `flatten`。
//!
//! ## 试着改改
//! 1. 把 `fn first_word(s: &str)` 的参数改成 `&String`
//!    → 编译错误 E0308（expected `&String`, found `&str`：调用处的字面量传不进去）；
//!    同时 `cargo clippy` 会对这种签名报 `clippy::ptr_arg`（见 `sum_vec` 上被 allow 掉的那一个）。
//! 2. 第 3 节 `evens` 的返回类型 `impl Iterator<Item = i32> + '_` 改成 `impl Iterator<Item = i32> + use<>`
//!    → 编译错误 E0700（hidden type captures lifetime that does not appear in bounds）。
//!    直接去掉 `+ '_` 在 edition 2024 里仍能编译（返回位置 impl Trait 自动捕获所有生命周期）；
//!    在 edition 2021 里同样的写法才是 E0700。
//! 3. 第 3 节把 `numbers` 的返回类型改成 `impl Iterator<Item = i32>`，并去掉两处 `Box::new(..)`
//!    → 编译错误 E0308（`if` and `else` have incompatible types；编译器还会建议改回 Box<dyn Iterator>）。
//! 4. 第 5 节把 `sort_dir(&mut a, Direction::Ascending)` 改成 `sort_dir(&mut a, true)`
//!    → 编译错误 E0308（expected `Direction`, found `bool`）。

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

// ============ 1. 借用参数：收最宽的类型 ============
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

fn sum(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

// 反模式（clippy::ptr_arg 会警告），仅演示，所以用 allow：
#[allow(clippy::ptr_arg)]
fn sum_vec(xs: &Vec<i32>) -> i32 {
    xs.iter().sum()
}

// ============ 2. 泛型参数转换 ============
struct User {
    name: String,
}

impl User {
    // impl Into<String>：调用者传 &str 或 String 都行；传 String 时零拷贝
    fn new(name: impl Into<String>) -> Self {
        User { name: name.into() }
    }
}

// 只读场景用 AsRef<str>：不需要拥有所有权，不用 Into
fn count_chars(s: impl AsRef<str>) -> usize {
    s.as_ref().chars().count()
}

fn read_len(path: impl AsRef<Path>) -> std::io::Result<u64> {
    Ok(fs::metadata(path)?.len())
}

// IntoIterator：Vec、数组、切片的引用、迭代器……都能传
fn total_len<I>(items: I) -> usize
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    items.into_iter().map(|s| s.as_ref().len()).sum()
}

// 回调：impl Fn（静态分发，可内联）
fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

// ============ 3. 返回迭代器 ============
// 借用 v，不分配 Vec。edition 2024 下 impl Trait 自动捕获生命周期，
// 但写上 `+ '_` 更显式、而且在 2021 也能工作。
fn evens(v: &[i32]) -> impl Iterator<Item = i32> + '_ {
    v.iter().copied().filter(|x| x % 2 == 0)
}

// 两个分支类型不同 → 需要 Box<dyn Iterator>（动态分发 + 一次堆分配）
fn numbers(descending: bool) -> Box<dyn Iterator<Item = i32>> {
    if descending {
        Box::new((0..4).rev())
    } else {
        Box::new(vec![10, 20, 30].into_iter())
    }
}

// ============ 4. Option<&T> ============
struct Profile {
    nickname: Option<String>,
}

impl Profile {
    // 返回 Option<&str> 而不是 &Option<String>：
    // 调用者不需要知道内部是 String
    fn nickname(&self) -> Option<&str> {
        self.nickname.as_deref()
    }
    fn nickname_mut(&mut self) -> Option<&mut str> {
        self.nickname.as_deref_mut()
    }
}

// ============ 5. 返回值与参数风格 ============
// 5a. 元组 vs 具名结构体
fn min_max_tuple(xs: &[i32]) -> Option<(i32, i32)> {
    Some((*xs.iter().min()?, *xs.iter().max()?))
}

#[derive(Debug)]
struct MinMax {
    min: i32,
    max: i32,
}

fn min_max_struct(xs: &[i32]) -> Option<MinMax> {
    Some(MinMax {
        min: *xs.iter().min()?,
        max: *xs.iter().max()?,
    })
}

// 5b. out-param（C 风格）反模式 vs 直接返回
#[allow(clippy::ptr_arg)] // 演示用
fn collect_evens_out(xs: &[i32], out: &mut Vec<i32>) {
    for &x in xs {
        if x % 2 == 0 {
            out.push(x);
        }
    }
}

fn collect_evens(xs: &[i32]) -> Vec<i32> {
    xs.iter().copied().filter(|x| x % 2 == 0).collect()
}

// 5c. bool 参数 vs 枚举
#[derive(Debug, Clone, Copy)]
enum Direction {
    Ascending,
    Descending,
}

// 调用点 `sort_it(&mut v, true)` 谁看得懂？
fn sort_bool(v: &mut [i32], ascending: bool) {
    v.sort();
    if !ascending {
        v.reverse();
    }
}

// 调用点 `sort_dir(&mut v, Direction::Descending)` 自解释
fn sort_dir(v: &mut [i32], dir: Direction) {
    v.sort();
    if let Direction::Descending = dir {
        v.reverse();
    }
}

fn main() {
    println!("== 1. 借用参数 ==");
    let owned = String::from("hello world");
    println!(
        "{:?} {:?} {:?}",
        first_word(&owned),
        first_word("literal str"),
        first_word(&owned[6..])
    );
    let v = vec![1, 2, 3];
    let arr = [4, 5, 6];
    println!(
        "sum(&v)={} sum(&arr)={} sum(&v[1..])={}",
        sum(&v),
        sum(&arr),
        sum(&v[1..])
    );
    println!(
        "sum_vec(&v)={}  （&Vec 只能传 Vec，传不了数组/切片）",
        sum_vec(&v)
    );

    println!("\n== 2. 泛型参数转换 ==");
    let name = String::from("小明");
    let u1 = User::new("alice"); // &str → 分配一次
    let u2 = User::new(name); // String → 直接 move，不复制
    println!("{} {}", u1.name, u2.name);
    println!(
        "count_chars: {} {}",
        count_chars("你好"),
        count_chars(String::from("abc"))
    );
    let tmp: PathBuf = std::env::temp_dir().join(format!("i07_demo_{}", std::process::id()));
    fs::write(&tmp, b"12345").unwrap();
    println!(
        "read_len(&PathBuf)={:?} read_len(&Path)={:?}",
        read_len(&tmp),
        read_len(tmp.as_path())
    );
    println!(
        "read_len(String) = {:?}",
        read_len(tmp.to_string_lossy().into_owned())
    );
    fs::remove_file(&tmp).unwrap();
    println!("total_len(Vec<&str>)={}", total_len(vec!["ab", "cde"]));
    println!(
        "total_len([String;2])={}",
        total_len([String::from("x"), String::from("yz")])
    );
    println!("total_len(&[&str])={}", total_len(&["a", "bb", "ccc"]));
    println!("apply_twice(+3)={}", apply_twice(|x| x + 3, 10));

    println!("\n== 3. 返回迭代器 ==");
    let data = [1, 2, 3, 4, 5, 6];
    println!("evens = {:?}", evens(&data).collect::<Vec<_>>());
    println!("numbers(true)  = {:?}", numbers(true).collect::<Vec<_>>());
    println!("numbers(false) = {:?}", numbers(false).collect::<Vec<_>>());

    println!("\n== 4. Option<&T> ==");
    let mut p = Profile {
        nickname: Some("阿花".to_string()),
    };
    println!("nickname() = {:?}", p.nickname());
    if let Some(n) = p.nickname_mut() {
        n.make_ascii_uppercase(); // 只对 ASCII 起作用，中文不变（用来演示 &mut str）
    }
    let opt: Option<String> = Some("abc".to_string());
    let r1: Option<&String> = opt.as_ref(); // Option<T> → Option<&T>，不消耗 opt
    let r2: Option<&str> = opt.as_deref(); // Option<String> → Option<&str>，利用 Deref
    println!("as_ref={r1:?} as_deref={r2:?}  opt 仍可用={opt:?}");
    let mut map: HashMap<&str, String> = HashMap::new();
    map.insert("k", "v".to_string());
    // get 返回 Option<&String>；想要 Option<&str> 就 as_deref，再 unwrap_or 给默认值
    println!(
        "map.get(\"k\").map(String::as_str)={:?}  map.get(\"x\").map(..).unwrap_or(\"默认\")={:?}",
        map.get("k").map(String::as_str),
        map.get("x").map(String::as_str).unwrap_or("默认")
    );

    println!("\n== 5. 返回值与参数风格 ==");
    let (lo, hi) = min_max_tuple(&data).unwrap();
    println!("元组：lo={lo} hi={hi}（哪个是哪个？看签名才知道）");
    if let Some(mm) = min_max_struct(&data) {
        println!(
            "结构体：{mm:?}  mm.min={} mm.max={}（字段有名字，不会弄反）",
            mm.min, mm.max
        );
    }
    let mut out = Vec::new();
    collect_evens_out(&data, &mut out);
    println!("out-param：{out:?}  直接返回：{:?}", collect_evens(&data));
    let mut a = vec![3, 1, 2];
    sort_bool(&mut a, false);
    println!("sort_bool(.., false) = {a:?}（false 是什么意思？）");
    sort_dir(&mut a, Direction::Ascending);
    println!("sort_dir(.., Ascending) = {a:?}");
    sort_dir(&mut a, Direction::Descending);
    println!("sort_dir(.., Descending) = {a:?}");

    println!("\n== 6. Option<Option<T>> ==");
    let m: HashMap<&str, Option<i32>> = HashMap::from([("a", Some(1)), ("b", None)]);
    // get 返回 Option<&Option<i32>>：三种情况各不同
    for k in ["a", "b", "c"] {
        let r = m.get(k);
        let meaning = match r {
            Some(Some(n)) => format!("键存在，值 {n}"),
            Some(None) => "键存在，但值是 None".to_string(),
            None => "键不存在".to_string(),
        };
        println!("{k}: {r:?} → {meaning}");
    }
    let flat: Option<i32> = m.get("b").copied().flatten();
    println!("如果不关心区别，用 copied().flatten()：{flat:?}");
}
