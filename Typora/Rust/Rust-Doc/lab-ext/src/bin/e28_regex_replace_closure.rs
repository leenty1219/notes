//! # e28 · regex 进阶：命名组、模板与闭包替换、replacen、转义与编译错误
//!
//! 运行：`cargo run -p lab-ext --bin e28_regex_replace_closure`
//!
//! 与 e13_regex 的区别：e13 讲匹配与基础替换；这里聚焦 `(?P<name>…)` 命名组、
//! `$name` 模板与闭包替换的差别、`regex::escape` 处理用户输入，以及 `Regex::new` 返回的错误。
//!
//! 观察什么：
//! - `(?P<name>…)` 是命名组，`caps.name("name")` 取值，组不存在时返回 None；
//! - 字符串模板 `$name` 只能按名字搬运文本，闭包可以做计算、查表、条件判断；
//! - `replace_all` 替换全部匹配，`replacen(text, n, …)` 只替换前 n 个；
//! - `find_iter` 给出每个匹配的字节偏移，`split` 按匹配切分；
//! - 用户输入含 `+`、`(`、`.` 等元字符时直接拼进正则会改变语义，必须先 `regex::escape`；
//! - 语法错误不会 panic，`Regex::new` 返回 `Err`，用 `?` 向上传递。
//!
//! 试着改改：
//! 1. 把第 2 步模板里的 `${last}` 改成 `$last1`，观察 `last1` 被当成不存在的组，结果变成空串；
//! 2. 第 4 步的 `regex::escape(user)` 去掉，观察 `Regex::new` 把 `+` 当成量词，结果与原意不同；
//! 3. 第 2 步闭包里的 `c["last"].len()` 改成 `if c["last"].len() > 5 { "长" } else { "短" }`，
//!    观察闭包可以返回任意文本；
//! 4. 把 `Regex::new("(")` 换成 `Regex::new("(?=x)")`，观察环视在 regex 中不被支持。

use regex::{Captures, Regex};

fn step(title: &str) {
    println!("\n── {title} ──");
}

/// 返回模式里捕获组的数量（含整体匹配的第 0 组）。编译失败时把错误向上传递。
fn captures_len_of(pattern: &str) -> Result<usize, regex::Error> {
    Ok(Regex::new(pattern)?.captures_len())
}

fn main() -> Result<(), regex::Error> {
    step("1. 命名组 (?P<name>…) 与 caps.name");
    let name_re = Regex::new(r"(?P<last>\w+),\s*(?P<first>\w+)")?;
    if let Some(caps) = name_re.captures("Lovelace, Ada") {
        println!(
            "first={:?} last={:?}",
            caps.name("first").map(|m| m.as_str()),
            caps.name("last").map(|m| m.as_str())
        );
        println!(
            "不存在的组 middle = {:?}",
            caps.name("middle").map(|m| m.as_str())
        );
    }

    step("2. $name 模板 与 闭包替换");
    println!(
        "模板 \"${{first}} ${{last}}\": {}",
        name_re.replace_all("Lovelace, Ada", "${first} ${last}")
    );
    println!(
        "模板拼错 \"$last1\": [{}]",
        name_re.replace_all("Lovelace, Ada", "$last1 ${first}")
    );
    let shout = name_re.replace_all("Lovelace, Ada", |c: &Captures| {
        format!("{} (姓长 {})", c["first"].to_uppercase(), c["last"].len())
    });
    println!("闭包: {shout}");

    step("3. replacen / find_iter / split");
    let nums = Regex::new(r"\d+")?;
    println!("replacen 前 2 个: {}", nums.replacen("1 2 3 4", 2, "#"));
    let spans: Vec<(usize, &str)> = nums
        .find_iter("a=10,b=200")
        .map(|m| (m.start(), m.as_str()))
        .collect();
    println!("(字节偏移, 文本): {spans:?}");
    let sep = Regex::new(r"\s*[,;]\s*")?;
    println!("split: {:?}", sep.split("x , y;z").collect::<Vec<_>>());

    step("4. 用户输入：直接拼接 vs regex::escape");
    let user = "a+b";
    let raw = Regex::new(user)?; // 未转义：等价于 a 出现一次或多次，后接 b
    println!("未转义 匹配 \"aab\"? {}", raw.is_match("aab"));
    println!("未转义 匹配 \"a+b\"? {}", raw.is_match("a+b"));
    let escaped = Regex::new(&regex::escape(user))?;
    println!("转义后模式: {}", regex::escape(user));
    println!("转义后 匹配 \"aab\"? {}", escaped.is_match("aab"));
    println!("转义后 匹配 \"a+b\"? {}", escaped.is_match("a+b"));

    step("5. 编译错误：Regex::new 返回 Err，不 panic");
    match captures_len_of("(") {
        Ok(_) => println!("居然合法"),
        Err(e) => println!("captures_len_of(\"(\") 错误:\n{e}"),
    }
    match captures_len_of(r"a(b)c") {
        Ok(n) => println!("a(b)c 的捕获组数（含第 0 组）: {n}"),
        Err(e) => println!("错误: {e}"),
    }
    match captures_len_of(r"(?=x)") {
        Ok(n) => println!("居然合法: {n}"),
        Err(e) => println!("环视不支持，错误:\n{e}"),
    }

    Ok(())
}
