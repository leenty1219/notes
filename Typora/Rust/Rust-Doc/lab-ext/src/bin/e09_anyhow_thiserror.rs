//! # e09_anyhow_thiserror —— 错误处理的社区标配:thiserror(库)+ anyhow(应用)
//!
//! 运行:`cargo run -p lab-ext --bin e09_anyhow_thiserror`
//! 让 main 以错误退出,看 anyhow 的错误链输出:`cargo run -p lab-ext --bin e09_anyhow_thiserror -- fail`
//! 带回溯:`RUST_BACKTRACE=1 cargo run -p lab-ext --bin e09_anyhow_thiserror -- fail`
//!
//! 对应文档:docs/ch09-error-handling.md 的「社区实践:thiserror 与 anyhow」一节。
//! 纯 std 版本的同类写法见:`cargo run -p lab --bin c09_custom_error`(手写 Display/Error/From,对照着看)。
//!
//! ## 一句话分工
//! - **thiserror**:给**库**用。用 derive 宏替你写 `Display` / `Error` / `From`,保留**具体的错误类型**,调用方可以 match。
//! - **anyhow**:给**应用**用。一个 `anyhow::Error` 装下任何错误,加上下文(`.context`),打印整条链,调用方通常只需要"报告并退出"。
//!
//! ## 观察什么
//! - `#[error("...")]` 生成 `Display`;`#[from]` 同时生成 `From` impl 和 `source()`;`#[source]` 只标记 source。
//! - `{}` 只打印最外层;`{:#}` 用 `: ` 连接整条链;`{:?}` 多行打印 `Caused by:`。
//! - `err.downcast_ref::<DataError>()` 能从 `anyhow::Error` 里取回具体类型。
//!
//! ## 试着改改
//! 1. 去掉 `#[from]` 属性,看 **E0277**:`?` 没法把 `ParseIntError` 转成 `DataError`。
//! 2. 把 `.context("...")` 去掉,对比 `{:?}` 输出少了哪一层。
//! 3. 把 `bail!` 换成 `return Err(anyhow!(...))`,体会它们等价。
//! 4. 给 `DataError::Range` 加一个字段,看所有 `#[error("...{0}...")]` 的占位符怎么跟着变。

use anyhow::{Context, Result, anyhow, bail, ensure};
use std::fs;
use std::io;
use std::num::ParseIntError;
use thiserror::Error;

// ---------- 库风格:thiserror ----------

#[derive(Debug, Error)]
pub enum DataError {
    /// `#[source]`:这个字段是"原因",会出现在 `source()` 里;`{path}` 引用字段做格式化
    #[error("读取 {path} 失败")]
    Io {
        path: String,
        #[source]
        source: io::Error,
    },

    /// `#[from]`:自动生成 `impl From<ParseIntError> for DataError`,同时它也是 source
    #[error("不是合法整数")]
    Parse(#[from] ParseIntError),

    /// 元组变体用 `{0}` 引用第 0 个字段
    #[error("值 {0} 超出范围 1..=100")]
    Range(i64),

    /// 没有 source 的普通变体
    #[error("缺少键 {key}")]
    Missing { key: &'static str },
}

/// 库函数:返回具体的错误类型,调用者可以 match
pub fn parse_score(text: &str) -> Result<i64, DataError> {
    let n: i64 = text.trim().parse()?; // ParseIntError → DataError::Parse(自动 From)
    if !(1..=100).contains(&n) {
        return Err(DataError::Range(n));
    }
    Ok(n)
}

pub fn read_score_file(path: &str) -> Result<i64, DataError> {
    let text = fs::read_to_string(path).map_err(|source| DataError::Io {
        path: path.to_string(),
        source,
    })?;
    parse_score(&text)
}

// ---------- 应用风格:anyhow ----------

/// 应用层函数:返回 anyhow::Result<T>(= Result<T, anyhow::Error>),随手 `?`,随手 `.context`
fn load_average(paths: &[&str]) -> Result<f64> {
    ensure!(!paths.is_empty(), "至少要给一个文件"); // 条件不成立就 return Err(anyhow!(...))
    let mut sum = 0;
    for p in paths {
        // with_context:闭包只在出错时才执行(惰性),适合要 format! 的场景
        let name = std::path::Path::new(p)
            .file_name()
            .map_or_else(|| p.to_string(), |n| n.to_string_lossy().into_owned());
        let n = read_score_file(p).with_context(|| format!("处理成绩文件 {name} 时出错"))?;
        sum += n;
    }
    Ok(sum as f64 / paths.len() as f64)
}

fn main() -> Result<()> {
    let dir = std::env::temp_dir().join("lab_ext_e09");
    fs::create_dir_all(&dir)?;
    let good = dir.join("good.txt");
    let bad = dir.join("bad.txt");
    let range = dir.join("range.txt");
    fs::write(&good, "88\n")?;
    fs::write(&bad, "eighty\n")?;
    fs::write(&range, "500\n")?;
    let (good, bad, range) = (
        good.to_string_lossy(),
        bad.to_string_lossy(),
        range.to_string_lossy(),
    );

    println!("【步骤 1】thiserror:具体类型,调用者可以 match");
    for text in ["88", "eighty", "500"] {
        match parse_score(text) {
            Ok(n) => println!("  {text:?} => Ok({n})"),
            Err(DataError::Parse(inner)) => println!("  {text:?} => 解析失败,底层: {inner}"),
            Err(DataError::Range(n)) => println!("  {text:?} => 越界 {n}"),
            Err(other) => println!("  {text:?} => 其他: {other}"),
        }
    }
    let e = read_score_file("/no/such/file").unwrap_err();
    println!("  Display      : {e}");
    println!("  Debug        : {e:?}");
    println!(
        "  source().is_some() = {}",
        std::error::Error::source(&e).is_some()
    );
    println!("  Missing 变体 : {}", DataError::Missing { key: "name" });

    println!("【步骤 2】anyhow:加上下文、打印整条链");
    println!("  平均分 = {:.1}", load_average(&[&good, &good])?);
    let err = load_average(&[&good, &bad]).unwrap_err();
    println!("  {{}}   只有最外层 : {err}");
    println!("  {{:#}} 一行链     : {err:#}");
    println!("  {{:?}} 多行链     :\n{}", indent(&format!("{err:?}")));

    println!("【步骤 3】遍历链、找根因、downcast");
    for (i, cause) in err.chain().enumerate() {
        println!("  chain[{i}] = {cause}");
    }
    println!("  root_cause = {}", err.root_cause());
    // 把 anyhow::Error 变回具体类型:downcast_ref 沿 context 层穿透
    if let Some(DataError::Parse(inner)) = err.downcast_ref::<DataError>() {
        println!("  downcast 成 DataError::Parse,底层 = {inner}");
    }
    let err2 = load_average(&[&range]).unwrap_err();
    println!("  越界的情形: {err2:#}");

    println!("【步骤 4】bail! / ensure! / anyhow!");
    fn check(n: i32) -> Result<i32> {
        ensure!(n >= 0, "n 不能为负,收到 {n}");
        if n > 1000 {
            bail!("n 太大了: {n}"); // = return Err(anyhow!(...))
        }
        if n == 13 {
            return Err(anyhow!("不吉利的数字 {}", n));
        }
        Ok(n)
    }
    for n in [5, -1, 2000, 13] {
        println!("  check({n}) = {:?}", check(n).map_err(|e| e.to_string()));
    }
    let e = load_average(&[]).unwrap_err();
    println!("  load_average(&[]) => {e}");

    println!("【步骤 5】Option 也能 .context(把 None 变成错误)");
    let first = [0_u8; 0].first().copied().context("数组是空的");
    println!("  {:?}", first.map_err(|e| e.to_string()));

    // 想亲眼看 main 返回 anyhow::Error 的输出格式:加参数 fail
    if std::env::args().nth(1).as_deref() == Some("fail") {
        println!("【步骤 6】让 main 返回 Err(看 stderr 里的 `Error:` 和 `Caused by:`)");
        load_average(&[&good, &bad])?; // 失败 → main 返回 Err → 退出码 1
    } else {
        println!("(加 `-- fail` 参数可以看到 main 返回 anyhow 错误时的格式)");
    }
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

fn indent(s: &str) -> String {
    s.lines()
        .map(|l| format!("    | {l}"))
        .collect::<Vec<_>>()
        .join("\n")
}
