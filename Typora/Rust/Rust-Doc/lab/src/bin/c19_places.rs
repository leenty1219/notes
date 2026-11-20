//! # c19_places：模式能出现在哪些地方 + 可反驳性（refutability）
//!
//! 运行：`cargo run -p lab --bin c19_places`
//!
//! 观察：
//! - 模式出现在：match 分支、`if let`、`while let`、`for`、`let`、函数参数、闭包参数、`let else`。
//! - 不可反驳（irrefutable）模式永远匹配成功，`let`/`for`/参数只接受这种；
//!   可反驳（refutable）模式可能失败，用在 `if let` / `while let` / `match` / `let else`。
//!
//! 试着改改：
//! 1. 写 `let Some(x) = opt;`（无 else）：E0005（可反驳模式用在 let）。
//! 2. 写 `if let x = 5 {}`：warning irrefutable_let_patterns（不可反驳模式用在 if let 没意义）。
//! 3. 把 `for (i, c) in ...enumerate()` 改成 `for Some(i) in ...`：E0005。
//! 4. 把函数 `print_point(&(x, y): &(i32, i32))` 的参数模式 `&(x, y)` 改成 `(x, y)`：E0308（类型不匹配）。

#[derive(Debug)]
enum Msg {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

// 函数参数里的模式：直接把元组拆开
fn print_point(&(x, y): &(i32, i32)) {
    println!("  坐标 ({x}, {y})");
}

fn main() {
    println!("== 1. match 分支（必须穷尽）==");
    for m in [Msg::Quit, Msg::Move { x: 1, y: 2 }, Msg::Write("hi".into())] {
        match m {
            Msg::Quit => println!("  退出"),
            Msg::Move { x, y } => println!("  移动到 {x},{y}"),
            Msg::Write(s) => println!("  写 {s}"),
        }
    }

    println!("== 2. if let / else if let / else（可混用，不要求穷尽）==");
    let favorite: Option<&str> = None;
    let is_tuesday = false;
    let age: Result<u8, _> = "34".parse::<u8>();
    if let Some(c) = favorite {
        println!("  喜欢的颜色 {c}");
    } else if is_tuesday {
        println!("  周二是绿色的日子");
    } else if let Ok(age) = age {
        // 新的 age 遮蔽了旧的；作用域只在这个块里
        println!("  年龄 {age}");
    } else {
        println!("  默认");
    }

    println!("== 3. while let ==");
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("  {top}");
    }
    println!();

    println!("== 4. for 里的模式 ==");
    for (i, c) in "héy".chars().enumerate() {
        println!("  {i}: {c}");
    }

    println!("== 5. let 里的模式 ==");
    let (a, b, c) = (1, "two", 3.0);
    println!("  {a} {b} {c}");
    let [x, y, z] = [10, 20, 30];
    println!("  {x} {y} {z}");

    println!("== 6. 函数 / 闭包参数 ==");
    print_point(&(3, 5));
    let pairs = [(1, 'a'), (2, 'b')];
    let s: Vec<String> = pairs.iter().map(|&(n, ch)| format!("{n}{ch}")).collect();
    println!("  {s:?}");

    println!("== 7. let else：失败就必须发散 ==");
    for input in ["42", "oops"] {
        let Ok(n) = input.parse::<i32>() else {
            println!("  {input:?} 解析失败，跳过");
            continue; // else 块必须 return/break/continue/panic 等
        };
        println!("  解析成功 {n}");
    }
}
