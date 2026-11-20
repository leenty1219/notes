//! # c09_question_mark —— `?` 运算符:传播错误、自动 From 转换、用于 Option、能用在哪里
//!
//! 运行:`cargo run -p lab --bin c09_question_mark`
//!
//! 对应官方:ch09-02 的 Propagating Errors / The ? Operator Shortcut / Where to Use the ? Operator。
//! 对应文档:docs/ch09-error-handling.md 的「传播错误与 ? 运算符」一节。
//!
//! ## 观察什么
//! - 手写 `match` 传播 vs 一个 `?`:行为完全等价。
//! - `?` 会调用 `From::from` 做错误类型转换(`io::Error`/`ParseIntError` → 自定义错误 / `Box<dyn Error>`)。
//! - `?` 用在 `Option` 上:遇到 `None` 就提前返回 `None`。
//! - `?` 只能用在返回 `Result` / `Option`(或实现了 `Try` 的类型)的函数里。
//!
//! ## 试着改改
//! 1. 在 `fn main()` 里直接写 `let n: i32 = "5".parse()?;`,看 **E0277**:
//!    `the `?` operator can only be used in a function that returns `Result` or `Option``。
//! 2. 在返回 `Option<i32>` 的函数里对一个 `Result` 使用 `?`,看 **E0277**(不能混用),
//!    再用 `.ok()?` 修复。
//! 3. 把 `AppError` 上的 `impl From<ParseIntError> for AppError` 删掉,看 **E0277**
//!    (`?` couldn't convert the error to `AppError`)。
//! 4. 在 `read_username_from_file` 里把中间的 `?` 换成 `.unwrap()`,对比出错时是"返回给调用方"还是"直接 panic"。

use std::error::Error;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read};
use std::num::ParseIntError;
use std::path::Path;

fn main() {
    let dir = std::env::temp_dir().join("lab_c09_question_mark");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("创建临时目录失败");
    fs::write(dir.join("username.txt"), "ferris\n第二行\n").expect("写入失败");

    step_manual_vs_question(&dir);
    step_chain(&dir);
    step_from_conversion();
    step_box_dyn_error();
    step_option_question();
    step_mixing();
    step_closures_and_blocks();

    let _ = fs::remove_dir_all(&dir);
}

// ---------- 1. 手写传播 vs ? ----------

/// 完整版:每一步 match,出错就 return Err
#[allow(clippy::question_mark)] // 故意写成手动 match,对照下面的 ? 版本
fn read_username_manual(path: &Path) -> Result<String, io::Error> {
    let username_file_result = File::open(path);
    let mut username_file = match username_file_result {
        Ok(file) => file,
        Err(e) => return Err(e),
    };
    let mut username = String::new();
    match username_file.read_to_string(&mut username) {
        Ok(_) => Ok(username),
        Err(e) => Err(e),
    }
}

/// `?` 版:`expr?` 的含义 = 成功就取出 Ok 里的值继续;失败就 `return Err(From::from(e))`
fn read_username_q(path: &Path) -> Result<String, io::Error> {
    let mut username_file = File::open(path)?;
    let mut username = String::new();
    username_file.read_to_string(&mut username)?;
    Ok(username)
}

/// 链式版:`?` 之后可以直接点方法
fn read_username_chain(path: &Path) -> Result<String, io::Error> {
    let mut username = String::new();
    File::open(path)?.read_to_string(&mut username)?;
    Ok(username)
}

/// 终极版:标准库直接提供
fn read_username_fs(path: &Path) -> Result<String, io::Error> {
    fs::read_to_string(path)
}

fn step_manual_vs_question(dir: &Path) {
    println!("【步骤 1】手写 match 传播 vs ?");
    let p = dir.join("username.txt");
    println!("  manual: {:?}", read_username_manual(&p).map(|s| s.len()));
    println!("  ?     : {:?}", read_username_q(&p).map(|s| s.len()));
    println!("  chain : {:?}", read_username_chain(&p).map(|s| s.len()));
    println!("  fs    : {:?}", read_username_fs(&p).map(|s| s.len()));
    let missing = dir.join("none.txt");
    println!(
        "  不存在时 ? 版返回 : {:?}",
        read_username_q(&missing).map_err(|e| e.kind())
    );
}

// ---------- 2. 一串 ? ----------

fn first_line_number(path: &Path) -> Result<i32, Box<dyn Error>> {
    let text = fs::read_to_string(path)?; // io::Error -> Box<dyn Error>
    let line = text.lines().next().ok_or("文件是空的")?; // &str -> Box<dyn Error>
    let n = line.trim().parse::<i32>()?; // ParseIntError -> Box<dyn Error>
    Ok(n)
}

fn step_chain(dir: &Path) {
    println!("【步骤 2】一个函数里混用多种错误类型(Box<dyn Error>)");
    fs::write(dir.join("num.txt"), "  42 \n").unwrap();
    fs::write(dir.join("bad.txt"), "forty-two\n").unwrap();
    fs::write(dir.join("empty.txt"), "").unwrap();
    for name in ["num.txt", "bad.txt", "empty.txt", "ghost.txt"] {
        match first_line_number(&dir.join(name)) {
            Ok(n) => println!("  {name:<10} => Ok({n})"),
            Err(e) => println!("  {name:<10} => Err({e})"),
        }
    }
}

// ---------- 3. ? 做 From 转换 ----------

#[derive(Debug)]
enum AppError {
    Io(io::Error),
    Parse(ParseIntError),
    Negative(i64),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(e) => write!(f, "I/O 错误: {e}"),
            AppError::Parse(e) => write!(f, "解析错误: {e}"),
            AppError::Negative(n) => write!(f, "不允许负数: {n}"),
        }
    }
}
impl Error for AppError {}

// `?` 在 Err 分支里调用 From::from(e):只要有这两个 impl,io::Error 与 ParseIntError 就会被自动转换
impl From<io::Error> for AppError {
    fn from(e: io::Error) -> Self {
        AppError::Io(e)
    }
}
impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError::Parse(e)
    }
}

fn read_positive(path: &Path) -> Result<i64, AppError> {
    let text = fs::read_to_string(path)?; // io::Error -> AppError::Io
    let n: i64 = text.trim().parse()?; // ParseIntError -> AppError::Parse
    if n < 0 {
        return Err(AppError::Negative(n)); // 自己的错误直接构造
    }
    Ok(n)
}

fn step_from_conversion() {
    println!("【步骤 3】? 会调用 From 做类型转换");
    let dir = std::env::temp_dir().join("lab_c09_question_mark");
    fs::write(dir.join("pos.txt"), "7").unwrap();
    fs::write(dir.join("neg.txt"), "-3").unwrap();
    fs::write(dir.join("text.txt"), "abc").unwrap();
    for name in ["pos.txt", "neg.txt", "text.txt", "ghost.txt"] {
        match read_positive(&dir.join(name)) {
            Ok(n) => println!("  {name:<9} => Ok({n})"),
            Err(e) => println!("  {name:<9} => Err({e})   (Debug: {e:?})"),
        }
    }
}

// ---------- 4. Box<dyn Error> ----------

fn step_box_dyn_error() {
    println!("【步骤 4】Box<dyn Error> 能装下任何错误;&str / String 也能直接转");
    fn demo(kind: u8) -> Result<(), Box<dyn Error>> {
        match kind {
            0 => Err("字面量也能变成错误")?, // &str -> Box<dyn Error>
            1 => Err(format!("格式化出来的错误 #{kind}"))?, // String -> Box<dyn Error>
            2 => Err(AppError::Negative(-1))?, // 自定义类型
            _ => Ok(()),
        }
    }
    for k in 0..4 {
        println!("  demo({k}) => {:?}", demo(k).map_err(|e| e.to_string()));
    }
    // 需要跨线程传递时,写 Box<dyn Error + Send + Sync>
    fn needs_send() -> Result<(), Box<dyn Error + Send + Sync>> {
        let _n: i32 = "x".parse()?; // ParseIntError: Send + Sync,可以转
        Ok(())
    }
    println!(
        "  Send + Sync 版本: {:?}",
        needs_send().map_err(|e| e.to_string())
    );
    // 取回具体类型:downcast_ref
    let boxed: Box<dyn Error> = Box::new(AppError::Negative(-9));
    if let Some(AppError::Negative(n)) = boxed.downcast_ref::<AppError>() {
        println!("  downcast_ref 取回具体错误: Negative({n})");
    }
}

// ---------- 5. ? 用在 Option ----------

fn last_char_of_first_line(text: &str) -> Option<char> {
    // 书里的例子:lines().next() 返回 Option<&str>;为 None 就整体返回 None
    text.lines().next()?.chars().last()
}

fn step_option_question() {
    println!("【步骤 5】? 也能用在 Option 上");
    println!(
        "  \"hi\\nthere\" => {:?}",
        last_char_of_first_line("hi\nthere")
    );
    println!("  \"\"          => {:?}", last_char_of_first_line(""));
    println!(
        "  \"\\nabc\"     => {:?}(第一行是空的,chars().last() 是 None)",
        last_char_of_first_line("\nabc")
    );

    // 多级 Option 取值:一串 ? 比嵌套 if let 清爽得多
    struct Config {
        db: Option<Db>,
    }
    struct Db {
        port: Option<u16>,
    }
    fn port_of(c: &Config) -> Option<u16> {
        let db = c.db.as_ref()?;
        let port = db.port?;
        Some(port)
    }
    let c1 = Config {
        db: Some(Db { port: Some(5432) }),
    };
    let c2 = Config {
        db: Some(Db { port: None }),
    };
    let c3 = Config { db: None };
    println!(
        "  port_of: {:?} {:?} {:?}",
        port_of(&c1),
        port_of(&c2),
        port_of(&c3)
    );
}

// ---------- 6. Result 与 Option 不能直接混用 ----------

fn step_mixing() {
    println!("【步骤 6】Result 与 Option 之间要显式转换");
    // 在返回 Option 的函数里用 Result:先 .ok() 丢掉错误细节
    fn parse_opt(s: &str) -> Option<i32> {
        let n = s.parse::<i32>().ok()?;
        Some(n * 2)
    }
    // 在返回 Result 的函数里用 Option:用 ok_or / ok_or_else 补上错误
    fn first_even(v: &[i32]) -> Result<i32, String> {
        let x = v.iter().find(|x| *x % 2 == 0).ok_or("没有偶数")?;
        Ok(*x)
    }
    println!(
        "  parse_opt(\"21\") = {:?},parse_opt(\"x\") = {:?}",
        parse_opt("21"),
        parse_opt("x")
    );
    println!("  first_even([1,3,4]) = {:?}", first_even(&[1, 3, 4]));
    println!("  first_even([1,3])   = {:?}", first_even(&[1, 3]));
}

// ---------- 7. 闭包 / try 块的替代:立即调用的闭包 ----------

fn step_closures_and_blocks() {
    println!("【步骤 7】在不返回 Result 的地方想用 ?:包一层闭包");
    // 稳定版 Rust 没有 try { } 块。想在局部使用 ?,可以用立即调用的闭包
    let result: Result<i32, ParseIntError> = (|| {
        let a: i32 = "10".parse()?;
        let b: i32 = "20".parse()?;
        Ok(a + b)
    })();
    println!("  立即调用闭包里的 ? : {result:?}");

    // 或者起一个内部函数。注意:闭包里的 ? 返回的是"闭包"而不是外层函数
    let outer = || -> Result<(), ParseIntError> {
        let _x: i32 = "不是数字".parse()?; // 只让闭包返回 Err
        Ok(())
    };
    println!("  闭包返回: {:?}", outer().map_err(|e| e.to_string()));

    // main 里不能直接写 ?,除非 main 返回 Result(见 c09_main_result)
}
