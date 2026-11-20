//! # c03_match_intro:match 入门(第 6、19 章会详细讲)
//!
//! 运行:`cargo run -p lab --bin c03_match_intro`
//!
//! 对应文档:docs/ch03-common-concepts.md(match 简介)、docs/ch02-guessing-game.md(match Ordering)
//!
//! ## 观察什么
//! - `match` 是**表达式**,每个分支的值类型必须一致;分支按**从上到下**的顺序匹配,第一个命中的执行。
//! - 必须**穷尽**(exhaustive):覆盖所有可能的值,否则编译不过。`_` 是“其他所有”。
//! - 模式可以是:字面量、范围 `1..=5`、多选 `1 | 2`、元组、变量绑定、`x @ 模式`、守卫 `if`。
//!
//! ## 试着改改
//! 1. 删掉 `describe_number` 里最后的 `_ => ...` 分支。预期:`error[E0004]: non-exhaustive patterns: `i32::MIN..=-1_i32` and `100_i32..=i32::MAX` not covered`(带守卫的分支不算穷尽)。
//! 2. 把 `describe_number` 里的 `_ =>` 兜底分支挪到第一行。预期:后面所有分支都得到 `warning: unreachable pattern`
//!    (分支从上往下匹配,第一个命中的执行,所以顺序很重要)。
//! 3. 在 `match` 的某个分支返回 `&str`,另一个返回 `i32`。预期:`error[E0308]: `match` arms have incompatible types`。
//! 4. 把 plus_one 里的 `Some(n) => Some(n + 1)` 改成 `Some(n) => { n + 1; }`。预期:`error[E0308]: mismatched types`
//!    (expected `Option<i32>`, found `()`)——分支块末尾加了分号。
//! 5. 把 `x @ 4..=9` 改成 `4..=9`,然后在该分支里仍使用 `x`,预期:`error[E0425]: cannot find value `x` in this scope`。

use std::cmp::Ordering;

#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: &Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}

// 故意手写 match 来演示 Option 的匹配(地道写法是 `x.map(|n| n + 1)`,见第 6 章)
#[allow(clippy::manual_map)]
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(n) => Some(n + 1),
    }
}

// 故意用 `|` 写多选来演示语法(clippy 会建议改成范围 1..=3)
#[allow(clippy::manual_range_patterns)]
fn describe_number(n: i32) -> String {
    match n {
        0 => "零".to_string(),
        1 | 2 | 3 => "很小".to_string(),    // 多选:用 | 连接
        x @ 4..=9 => format!("个位数 {x}"), // 范围 + @ 绑定
        10..=99 => "两位数".to_string(),
        x if x < 0 => format!("负数 {x}"), // 守卫(guard)
        _ => "很大".to_string(),           // 兜底
    }
}

fn main() {
    println!("[步骤1] 匹配枚举");
    for c in [Coin::Penny, Coin::Nickel, Coin::Dime, Coin::Quarter] {
        println!("  {c:?} = {} 分", value_in_cents(&c));
    }

    println!("[步骤2] 匹配 Option:绑定里面的值");
    println!("  plus_one(Some(5)) = {:?}", plus_one(Some(5)));
    println!("  plus_one(None)    = {:?}", plus_one(None));

    println!("[步骤3] 字面量、范围、多选、@ 绑定、守卫");
    for n in [0, 2, 7, 42, -5, 1000] {
        println!("  {n:>5} -> {}", describe_number(n));
    }

    println!("[步骤4] 匹配元组:一次看多个值");
    for (a, b) in [(0, 0), (0, 5), (3, 0), (3, 4)] {
        let desc = match (a, b) {
            (0, 0) => "原点",
            (0, _) => "在 y 轴上",
            (_, 0) => "在 x 轴上",
            _ => "其他",
        };
        println!("  ({a}, {b}) -> {desc}");
    }

    println!("[步骤5] 匹配 bool 与 Ordering");
    let n = 7;
    let parity = match n % 2 == 0 {
        true => "偶",
        false => "奇",
    };
    println!("  {n} 是{parity}数");
    let hint = match n.cmp(&5) {
        Ordering::Less => "小于 5",
        Ordering::Equal => "等于 5",
        Ordering::Greater => "大于 5",
    };
    println!("  {n} {hint}");

    println!("[步骤6] 匹配字符串切片(注意:要写 &str 字面量)");
    for cmd in ["start", "stop", "restart", ""] {
        let reply = match cmd {
            "start" => "启动中".to_string(),
            "stop" => "已停止".to_string(),
            "" => "空命令".to_string(),
            other => format!("未知命令:{other}"), // 变量名模式:绑定“剩下的所有值”
        };
        println!("  {cmd:?} -> {reply}");
    }

    println!("[步骤7] 匹配字符与范围");
    for ch in ['a', 'Z', '7', '中', ' '] {
        let kind = match ch {
            'a'..='z' => "小写字母",
            'A'..='Z' => "大写字母",
            '0'..='9' => "数字",
            c if c.is_alphabetic() => "其他文字",
            _ => "其他",
        };
        println!("  {ch:?} -> {kind}");
    }

    println!("[步骤8] match 的值可以直接赋给变量,也可以直接 return");
    let grade = 85;
    let letter = match grade {
        90..=100 => 'A',
        80..=89 => 'B',
        70..=79 => 'C',
        _ => 'F',
    };
    println!("  {grade} 分 -> {letter}");

    println!("[步骤9] 解构结构体/引用/嵌套");
    struct Point {
        x: i32,
        y: i32,
    }
    let p = Point { x: 0, y: 7 };
    match p {
        Point { x: 0, y } => println!("  在 y 轴上,y = {y}"),
        Point { x, y: 0 } => println!("  在 x 轴上,x = {x}"),
        Point { x, y } => println!("  普通点 ({x}, {y})"),
    }
    let nested = Some(Some(3));
    match nested {
        Some(Some(n)) if n > 2 => println!("  嵌套里的 {n} 大于 2"),
        Some(Some(_)) => println!("  嵌套里的值不大于 2"),
        Some(None) | None => println!("  里面没有值"),
    }

    println!("[步骤10] _ 与 变量名 的区别:变量名会绑定(取走/复制),_ 不会");
    let s = Some(String::from("hello"));
    match &s {
        Some(_) => println!("  s 里有值(没有移动它)"),
        None => println!("  空"),
    }
    println!("  s 仍可使用:{s:?}");
}
