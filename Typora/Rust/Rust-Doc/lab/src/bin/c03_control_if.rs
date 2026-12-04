//! # c03_control_if:if 表达式、if let、let-else、let 链、matches!
//!
//! 运行:`cargo run -p lab --bin c03_control_if`
//!
//! 对应文档:docs/ch03-common-concepts.md(3.5 控制流 / if 表达式)
//!
//! ## 观察什么
//! - `if` 的条件**必须**是 `bool`(没有“非零即真”),条件不用加括号,但花括号必须有。
//! - `if` 是表达式:`let x = if c { 1 } else { 2 };`,两个分支的类型必须相同。
//! - `if let` 是只关心一种模式的 `match`;`let ... else` 让“不匹配就提前退出”的写法一路向右不嵌套。
//! - 2024 版次起可以写**let 链**:`if let Some(a) = x && a > 3 && let Ok(b) = y { ... }`。
//!
//! ## 试着改改
//! 1. 写 `let n = 3; if n { }`。预期:`error[E0308]: mismatched types`(expected `bool`, found integer)。
//! 2. 写 `let x = if true { 5 } else { "six" };`。预期:`error[E0308]: `if` and `else` have incompatible types`。
//! 3. 写 `let x = if true { 5 };`(没有 else)。预期:`error[E0317]: `if` may be missing an `else` clause`。
//! 4. 把 `let Some(v) = maybe else { ... }` 里的 else 块末尾改成不发散(比如只写 `println!`)。
//!    预期:`error[E0308]: `else` clause of `let...else` does not diverge`(else 里必须 return/break/continue/panic)。
//! 5. 把 [步骤8] 的 let 链改回嵌套的 if let,体会缩进差异。

#[derive(Debug)]
enum Msg {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

fn parse_port(s: &str) -> Option<u16> {
    // let-else:匹配成功就把变量引入当前作用域;失败就必须在 else 里发散
    let Ok(n) = s.trim().parse::<u32>() else {
        return None;
    };
    let Ok(port) = u16::try_from(n) else {
        return None;
    };
    Some(port)
}

fn main() {
    println!("[步骤1] 基本 if / else if / else");
    let number = 6;
    if number % 4 == 0 {
        println!("  {number} 能被 4 整除");
    } else if number % 3 == 0 {
        println!("  {number} 能被 3 整除"); // 只执行第一个为真的分支
    } else if number % 2 == 0 {
        println!("  {number} 能被 2 整除(不会执行到这,因为上面已匹配)");
    } else {
        println!("  {number} 不能被 4、3、2 整除");
    }

    println!("[步骤2] 条件必须是 bool");
    let n = 3;
    if n != 0 {
        println!("  n 不为 0(要写 n != 0,不能只写 if n)");
    }

    println!("[步骤3] if 是表达式:可以放在 let 右边");
    let condition = true;
    let number = if condition { 5 } else { 6 };
    println!("  number = {number}");
    // 三元运算符 `?:` 在 Rust 里不存在,就用 if-else 表达式
    let label = if number > 5 { "大" } else { "小" };
    println!("  label = {label}");

    println!("[步骤4] if let:只处理一种情况");
    let config_max: Option<u8> = Some(3);
    if let Some(max) = config_max {
        println!("  最大值配置为 {max}");
    }
    // 带 else
    let none: Option<u8> = None;
    if let Some(v) = none {
        println!("  有值 {v}");
    } else {
        println!("  没有值(走 else)");
    }
    // 匹配枚举变体并解构
    let msgs = [Msg::Quit, Msg::Move { x: 1, y: 2 }, Msg::Write("hi".into())];
    for m in &msgs {
        if let Msg::Move { x, y } = m {
            println!("  移动到 ({x}, {y})");
        } else if let Msg::Write(text) = m {
            println!("  写入 {text:?}");
        } else {
            println!("  其他消息:{m:?}");
        }
    }

    println!("[步骤5] matches!:只要“是不是”,不要里面的值");
    println!(
        "  matches!(Some(3), Some(n) if n > 2) = {}",
        matches!(Some(3), Some(n) if n > 2)
    );
    println!("  matches!('c', 'a'..='f') = {}", matches!('c', 'a'..='f'));
    println!("  msgs[0] 是 Quit? {}", matches!(msgs[0], Msg::Quit));

    println!("[步骤6] let-else:不匹配就提前退出,主流程不缩进");
    for s in ["8080", " 443 ", "abc", "70000"] {
        println!("  parse_port({s:?}) = {:?}", parse_port(s));
    }
    // 在循环里 else 分支可以 continue / break
    let mut valid = vec![];
    for s in ["1", "x", "3"] {
        let Ok(v) = s.parse::<i32>() else {
            println!("  跳过 {s:?}");
            continue;
        };
        valid.push(v);
    }
    println!("  valid = {valid:?}");

    println!("[步骤7] 条件里的 && 和 ||(短路)");
    let v: Vec<i32> = vec![];
    // 因为短路,v[0] 在 v 为空时不会被求值
    if !v.is_empty() && v[0] > 0 {
        println!("  首项为正");
    } else {
        println!("  v 为空,没有访问 v[0]");
    }

    println!("[步骤8] let 链(2024 版次):多个条件和模式用 && 串起来");
    let a: Option<i32> = Some(10);
    let b: Result<i32, String> = Ok(5);
    if let Some(x) = a
        && x > 5
        && let Ok(y) = &b
    {
        println!("  x = {x}, y = {y}, x + y = {}", x + y);
    } else {
        println!("  条件不满足");
    }

    println!("[步骤9] if 的值是 () 时可以省略 else;有值时必须有 else");
    let mut count = 0;
    if count == 0 {
        count += 1; // 没有 else,分支块的类型是 ()
    }
    println!("  count = {count}");

    println!("[步骤10] 比较链不能连写:`a < b < c` 不合法,要拆成两个条件");
    let (lo, mid, hi) = (1, 5, 10);
    if lo < mid && mid < hi {
        println!("  {lo} < {mid} < {hi}");
    }
    println!(
        "  范围判断更习惯写:(1..=10).contains(&mid) = {}",
        (1..=10).contains(&mid)
    );
}
