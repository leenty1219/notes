//! # i05_conversions：From / Into / TryFrom / FromStr / AsRef / Borrow / Display
//!
//! 运行：`cargo run -p lab --bin i05_conversions`
//!
//! 观察输出：
//! - 第 1 节：只实现 `From`，`Into` 自动获得；
//! - 第 2 节：`as` 截断（lossy）vs `From`（只允许无损）vs `TryFrom`（可能失败）；
//! - 第 3 节：`FromStr` → `"..".parse::<T>()`；`Display` → `.to_string()`；
//! - 第 4 节：`From<io/parse error> for MyError` 让 `?` 自动转换错误；
//! - 第 5 节：`AsRef` 让函数同时收 `&str` / `String` / `&String`；
//! - 第 6 节：`Borrow` 让 `HashMap<String, V>` 用 `&str` 查询；
//! - 第 7 节：`ToOwned`、`From<&str>` 的各种便利写法。
//!
//! ## 试着改改
//! 1. 在第 1 节再写一个 `impl Into<Celsius> for Kelvin`，同时保留 `impl From<Kelvin> for Celsius`
//!    → 编译错误 E0119（conflicting implementations：blanket impl 已经给了 Into）。
//! 2. 在第 2 节把 `u8::try_from(big)` 换成 `u8::from(big)`
//!    → 编译错误 E0277（the trait bound `u8: From<i32>` is not satisfied）。
//! 3. 在第 4 节 `parse_and_double` 里把 `s.parse()?` 换成 `s.parse().unwrap()`
//!    → 运行到 "abc" 时 panic（called `Result::unwrap()` on an `Err` value: ParseIntError），对比 `?` 把错误交给调用者。
//! 4. 在第 6 节把 `map.get("apple")` 改成 `map.get(&5)`（类型对不上）
//!    → 编译错误 E0277（the trait bound `String: Borrow<{integer}>` is not satisfied）。
//! 5. 把 `impl fmt::Display for Celsius` 整个删掉（`describe` 里的 `{c}` 会先报错）
//!    → 编译错误 E0277（`Celsius` doesn't implement `std::fmt::Display`）；
//!    如果直接对一个没有 Display 的类型调用 `.to_string()` 则是 E0599（method `to_string` exists but trait bounds not satisfied）。

use std::borrow::Borrow;
use std::collections::HashMap;
use std::convert::TryFrom;
use std::fmt;
use std::num::ParseIntError;
use std::path::Path;
use std::str::FromStr;

// ============ 1. From → Into ============
#[derive(Debug, Clone, Copy, PartialEq)]
struct Kelvin(f64);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Celsius(f64);

impl From<Kelvin> for Celsius {
    fn from(k: Kelvin) -> Celsius {
        Celsius(k.0 - 273.15)
    }
}

// Display 一写，to_string() 就白送（blanket impl: impl<T: Display> ToString for T）
impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.1}°C", self.0)
    }
}

// 接受 impl Into<Celsius> 的函数：既收 Celsius 也收 Kelvin
fn describe(t: impl Into<Celsius>) -> String {
    let c: Celsius = t.into();
    format!("温度 {c}")
}

// ============ 2. TryFrom：可能失败的转换 ============
#[derive(Debug, PartialEq)]
struct Percent(u8);

#[derive(Debug, PartialEq)]
struct OutOfRange(i32);

impl TryFrom<i32> for Percent {
    type Error = OutOfRange;
    fn try_from(v: i32) -> Result<Self, Self::Error> {
        if (0..=100).contains(&v) {
            Ok(Percent(v as u8)) // 已检查范围，这里的 as 是安全的
        } else {
            Err(OutOfRange(v))
        }
    }
}

// ============ 3. FromStr ============
#[derive(Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, PartialEq)]
enum ParsePointError {
    Format,
    Num(ParseIntError),
}

// 同时让 `?` 能把 ParseIntError 自动转成 ParsePointError
impl From<ParseIntError> for ParsePointError {
    fn from(e: ParseIntError) -> Self {
        ParsePointError::Num(e)
    }
}

impl FromStr for Point {
    type Err = ParsePointError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x, y) = s.split_once(',').ok_or(ParsePointError::Format)?;
        Ok(Point {
            x: x.trim().parse()?, // ParseIntError --From--> ParsePointError
            y: y.trim().parse()?,
        })
    }
}

// ============ 4. 错误转换与 ? ============
#[derive(Debug)]
enum AppError {
    Parse(ParseIntError),
    Negative(i64),
}

impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError::Parse(e)
    }
}

fn parse_and_double(s: &str) -> Result<i64, AppError> {
    let n: i64 = s.parse()?; // 这个 ? 内部做 From::from(e)
    if n < 0 {
        return Err(AppError::Negative(n));
    }
    Ok(n * 2)
}

// ============ 5. AsRef ============
fn shout(s: impl AsRef<str>) -> String {
    s.as_ref().to_uppercase()
}

fn file_name_len(p: impl AsRef<Path>) -> usize {
    p.as_ref().file_name().map_or(0, |n| n.len())
}

// ============ 6. Borrow：HashMap 查询 ============
// 手写一个"Borrow 版"查询函数，看清标准库 HashMap::get 的签名在干什么：
//   fn get<Q: ?Sized>(&self, k: &Q) -> Option<&V> where K: Borrow<Q>, Q: Hash + Eq
fn lookup<'a, K, Q>(map: &'a HashMap<K, i32>, key: &Q) -> Option<&'a i32>
where
    K: Borrow<Q> + std::hash::Hash + Eq,
    Q: std::hash::Hash + Eq + ?Sized,
{
    map.get(key)
}

fn main() {
    println!("== 1. From → Into，Display → to_string ==");
    let c: Celsius = Kelvin(300.0).into(); // 只写了 From，免费得到 Into
    println!("Kelvin(300) → {c}  to_string={:?}", c.to_string());
    println!("{}", describe(Kelvin(0.0)));
    println!("{}", describe(Celsius(36.6)));

    println!("\n== 2. as / From / TryFrom ==");
    let big: i32 = 300;
    println!(
        "300_i32 as u8        = {}  （as：默默截断，lossy）",
        big as u8
    );
    println!(
        "-1_i32 as u32        = {}  （as：符号位被重新解释）",
        -1_i32 as u32
    );
    println!(
        "i64::from(7_i32)     = {}  （From：只给无损转换）",
        i64::from(7_i32)
    );
    println!("u8::try_from(300)    = {:?}", u8::try_from(big));
    println!("u8::try_from(200)    = {:?}", u8::try_from(200_i32));
    let r: Result<u8, _> = (-1_i32).try_into(); // TryInto 自动来自 TryFrom
    println!("(-1).try_into::<u8>  = {r:?}");
    println!("Percent::try_from(50)  = {:?}", Percent::try_from(50));
    println!("Percent::try_from(150) = {:?}", Percent::try_from(150));

    println!("\n== 3. FromStr / parse ==");
    println!("\"3, 4\".parse()  = {:?}", "3, 4".parse::<Point>());
    println!("\"3;4\".parse()   = {:?}", "3;4".parse::<Point>());
    println!("\"x,4\".parse()   = {:?}", "x,4".parse::<Point>());
    let p = Point::from_str("10,20"); // 也可以直接调用 from_str
    println!("Point::from_str  = {p:?}");

    println!("\n== 4. 错误转换 ==");
    for input in ["21", "abc", "-5"] {
        match parse_and_double(input) {
            Ok(v) => println!("{input:>4} → Ok({v})"),
            Err(AppError::Parse(e)) => println!("{input:>4} → Parse 错误：{e}"),
            Err(AppError::Negative(n)) => println!("{input:>4} → 负数 {n} 不允许"),
        }
    }

    println!("\n== 5. AsRef ==");
    let owned = String::from("owned");
    println!(
        "{} {} {}",
        shout("literal"),
        shout(&owned),
        shout(owned.clone())
    );
    println!(
        "file_name_len(\"/tmp/a.txt\") = {}",
        file_name_len("/tmp/a.txt")
    );
    println!(
        "file_name_len(String)       = {}",
        file_name_len(String::from("b.rs"))
    );
    println!(
        "file_name_len(PathBuf)      = {}",
        file_name_len(std::path::PathBuf::from("/x/yy"))
    );

    println!("\n== 6. Borrow 与 HashMap ==");
    let mut map: HashMap<String, i32> = HashMap::new();
    map.insert("apple".to_string(), 3);
    // key 类型是 String，却可以用 &str 查询：String: Borrow<str>
    println!("map.get(\"apple\")   = {:?}", map.get("apple"));
    println!("lookup(&map, \"apple\") = {:?}", lookup(&map, "apple"));
    println!(
        "lookup(&map, &String) = {:?}",
        lookup(&map, &"apple".to_string())
    );

    println!("\n== 7. ToOwned / From<&str> ==");
    let s1: String = "hi".to_owned(); // str: ToOwned<Owned = String>
    let s2: String = "hi".into(); // String: From<&str>
    let s3 = String::from("hi");
    let s4 = "hi".to_string(); // Display 的 blanket impl（特化过，不会走格式化机器）
    assert!(s1 == s2 && s2 == s3 && s3 == s4);
    let boxed: Box<str> = "hi".into();
    let v: Vec<u8> = "hi".into(); // Vec<u8>: From<&str>
    let chars: Vec<char> = "hi".chars().collect();
    println!("Box<str>={boxed:?} Vec<u8>={v:?} Vec<char>={chars:?}");
    let slice_owned: Vec<i32> = [1, 2, 3][..].to_owned(); // [T]: ToOwned<Owned = Vec<T>>
    println!("[T].to_owned() = {slice_owned:?}");
}
