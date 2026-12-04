//! # c06_if_let_let_else：`if let`、`else if let`、`let ... else`、`while let`、let 链
//!
//! 运行：`cargo run -p lab --bin c06_if_let_let_else`
//!
//! ## 观察什么
//! - `if let PATTERN = EXPR { .. }` 是「只关心一种情况」的 match 语法糖，代价是放弃穷尽性检查。
//! - `if let ... else ...` 对应 match 的 `_ =>` 分支；`else if let` 可以串联。
//! - `let PATTERN = EXPR else { diverge };`：模式不匹配就必须离开当前流程（return / continue / break / panic!）。
//!   好处：成功路径不缩进，「快乐路径」一路向下读。
//! - `while let` 是循环版本，常用来 `pop` 栈、读迭代器。
//! - Rust 2024 + 1.88 起稳定了 **let 链**（`if let Some(x) = a && x > 3`），仅限 edition 2024。
//!
//! ## 试着改改
//! 1. 把 `let ... else` 里的 else 块改成不发散（比如只 `println!`）→ E0308（`else` clause of `let...else` does not diverge）。
//! 2. 步骤 1：在 `if let Some(n) = x` 后面加 `else if let Some(m) = y` 再多试几种组合。
//! 3. 步骤 5：把 `&&` 链里 `let` 的位置挪到 `||` 里 → 编译错误（let 条件不能和 `||` 混用）。
//! 4. 写 `if let x = 5 {}`（不可反驳模式）→ 警告 irrefutable `if let` pattern。

// 第 1 步故意先写 match 版本再写 if let 版本做对比；第 6 步故意用 `while let Some(c) = it.next()` 展示手动驱动迭代器的形态。
#![allow(clippy::single_match, clippy::while_let_on_iterator)]

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

#[derive(Debug, Clone, Copy)]
enum UsState {
    Alabama,
    Alaska,
}

#[derive(Debug)]
enum Coin {
    Penny,
    Quarter(UsState),
}

impl UsState {
    fn existed_in(self, year: u16) -> bool {
        match self {
            UsState::Alabama => year >= 1819,
            UsState::Alaska => year >= 1959,
        }
    }
}

/// 书里 Listing 6-8：用 if let 写「先判断，再处理」，成功路径被缩进在里面。
fn describe_state_quarter_nested(coin: &Coin) -> Option<String> {
    if let Coin::Quarter(state) = coin {
        if state.existed_in(1900) {
            Some(format!("{state:?} 很古老"))
        } else {
            Some(format!("{state:?} 比较年轻"))
        }
    } else {
        None
    }
}

/// 书里 Listing 6-9：用 let ... else 把「失败」尽早分流，「快乐路径」不缩进。
fn describe_state_quarter(coin: &Coin) -> Option<String> {
    let Coin::Quarter(state) = coin else {
        return None; // else 块必须「发散」：return / break / continue / panic!
    };
    if state.existed_in(1900) {
        Some(format!("{state:?} 很古老"))
    } else {
        Some(format!("{state:?} 比较年轻"))
    }
}

/// 解析 "key=value"：let else 在「解析/校验」类函数里特别常见。
fn parse_kv(line: &str) -> Result<(&str, i32), String> {
    let Some((k, v)) = line.split_once('=') else {
        return Err(format!("{line:?} 缺少 '='"));
    };
    let Ok(n) = v.trim().parse::<i32>() else {
        return Err(format!("{v:?} 不是整数"));
    };
    Ok((k.trim(), n))
}

fn main() {
    println!("=== if let / let else / while let ===");

    step(1, "if let：只关心一种情况");
    let config_max = Some(3u8);
    // match 版本：_ => () 是噪音
    match config_max {
        Some(max) => println!("  match 版本：最大值 {max}"),
        _ => (),
    }
    // if let 版本
    if let Some(max) = config_max {
        println!("  if let 版本：最大值 {max}");
    }
    println!("  取舍：if let 更短，但失去了穷尽性检查——新增变体时编译器不会提醒你。");

    step(2, "if let ... else / else if let：对应 match 的 _ 分支");
    let coins = [
        Coin::Penny,
        Coin::Quarter(UsState::Alaska),
        Coin::Quarter(UsState::Alabama),
    ];
    let mut count = 0;
    for coin in &coins {
        if let Coin::Quarter(state) = coin {
            println!("  25 分硬币，来自 {state:?}");
        } else {
            count += 1; // 非 Quarter 都走这里
        }
    }
    println!("  非 Quarter 的数量 = {count}");
    let a: Option<i32> = None;
    let b: Option<i32> = Some(7);
    if let Some(x) = a {
        println!("  a = {x}");
    } else if let Some(y) = b {
        println!("  a 为 None，b = {y}（else if let 可以串联）");
    } else {
        println!("  都没有");
    }

    step(3, "快乐路径：嵌套 if let vs let else");
    for coin in &coins {
        println!(
            "  嵌套版：{:?}；let-else 版：{:?}",
            describe_state_quarter_nested(coin),
            describe_state_quarter(coin)
        );
    }

    step(4, "let else 在解析函数里的典型用法");
    for line in ["width = 30", "height=abc", "no_equals"] {
        println!("  {line:?} → {:?}", parse_kv(line));
    }
    // 在循环里用 continue 作为发散分支
    let mut total = 0;
    for s in ["10", "oops", "20"] {
        let Ok(n) = s.parse::<i32>() else {
            println!("  跳过 {s:?}");
            continue; // 发散：回到循环开头
        };
        total += n;
    }
    println!("  合法数字之和 = {total}");
    // let else 里 else 分支不能用外面的 let 绑定（变量只在成功时才存在）
    println!("  注意：let else 绑定的变量在 let 语句之后的整个块内都可用（不是只在某个子块里）。");

    step(
        5,
        "let 链（let chains）：if let ... && 条件（edition 2024，Rust 1.88+）",
    );
    let user: Option<&str> = Some("alice");
    let age: Option<u32> = Some(20);
    // 以前要嵌套：if let Some(u) = user { if let Some(a) = age { if a >= 18 { ... } } }
    if let Some(u) = user
        && let Some(a) = age
        && a >= 18
    {
        println!("  {u} 已成年（{a}），三个条件写成一条链，没有缩进金字塔");
    }
    let words = ["apple", "", "kiwi"];
    for w in words {
        if let Some(first) = w.chars().next()
            && first.is_ascii_lowercase()
            && w.len() > 4
        {
            println!("  {w:?}：首字母小写且长度 > 4");
        } else {
            println!("  {w:?}：不满足");
        }
    }
    println!(
        "  限制：let 链里只能用 &&，不能用 ||（报错 `||` operators are not supported in let chain conditions）；只能写在 edition 2024 的 if / while 条件里（2021 报错 let chains are only allowed in Rust 2024 or later）。"
    );
    // match 守卫里也可以写 if let（本机 rustc 1.97 实测在 2021/2024 都能编译）：
    let opt = Some(5u32);
    match opt {
        Some(n) if let Some(m) = n.checked_sub(1) => {
            println!("  match 守卫里的 if let：{n} - 1 = {m}")
        }
        _ => println!("  不匹配"),
    }

    step(6, "while let：反复解构直到失败");
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("  弹出 {top}");
    }
    println!();
    let mut it = "a1b2c3".chars();
    while let Some(c) = it.next() {
        if let Some(d) = c.to_digit(10) {
            print!("  数字 {d}");
        }
    }
    println!();

    step(7, "也可以用在 for / 函数参数 / let 里的『不可反驳模式』");
    let pairs = [(1, 'a'), (2, 'b')];
    for (n, ch) in pairs {
        // for 的循环变量位置就是一个模式
        print!("  ({n},{ch})");
    }
    println!();
    let (x, y) = (10, 20); // let 本身也是模式匹配（要求不可反驳）
    println!("  let (x, y) = (10, 20) → x={x}, y={y}");
    fn sum_pair(&(a, b): &(i32, i32)) -> i32 {
        a + b // 函数参数也是模式
    }
    println!("  sum_pair(&(3,4)) = {}", sum_pair(&(3, 4)));
    // let Some(z) = Some(1);   // ← E0005：refutable pattern in local binding；想用就写成 let else

    step(8, "选择指南");
    println!("  只处理一种情况 → if let；其余也要处理 → match；");
    println!(
        "  不匹配就要提前离开 → let else；循环弹出 → while let；多条件组合 → let 链（2024）。"
    );

    println!("\n=== 结束 ===");
}
