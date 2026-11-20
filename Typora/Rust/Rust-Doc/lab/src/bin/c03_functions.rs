//! # c03_functions:函数、语句与表达式、返回值、`!` 类型
//!
//! 运行:`cargo run -p lab --bin c03_functions`
//!
//! 对应文档:docs/ch03-common-concepts.md(3.3 函数)
//!
//! ## 观察什么
//! - 函数参数**必须**写类型;返回类型写在 `->` 后面;不写 `->` 就返回 `()`。
//! - Rust 是“基于表达式”的语言:块 `{ ... }`、`if`、`match` 都有值。
//!   块里**最后一个没有分号的表达式**就是块的值。给它加上分号,它就变成语句,值变成 `()`。
//! - `return` 用于提前返回;函数末尾直接写表达式即可,不必写 `return`。
//! - `!`(never 类型)表示“这里永远不会正常返回”:`panic!`、`return`、`break`、`continue`、`loop {}` 都是 `!`,
//!   它能变成任何类型,所以可以出现在 `match` 的某个分支里。
//!
//! ## 试着改改
//! 1. 把 `fn plus_one(x: i32) -> i32 { x + 1 }` 里的 `x + 1` 改成 `x + 1;`。
//!    预期:`error[E0308]: mismatched types`(expected `i32`, found `()`),
//!    并带提示 “remove this semicolon to return this value”。这是最经典的新手坑。
//! 2. 把 `fn add(a: i32, b: i32)` 改成 `fn add(a, b)`。预期:`error: expected one of `:`, `@`, or `|`, found `,``。
//! 3. 调用 `add(1)`。预期:`error[E0061]: this function takes 2 arguments but 1 argument was supplied`。
//! 4. 写 `let x = (let y = 6);`。预期:`error: expected expression, found `let` statement`(let 是语句,没有值)。
//! 5. 写 `let a = b = 6;`(先声明 `let b;`)。预期:**能编译**!赋值也是表达式,值是 `()`,所以 `a` 是 `()`,不是 6(和 C 不同)。
//! 6. 在 `describe` 的 `match` 里给某个分支写成 `_ => "x"` 之外的类型,比如 `_ => 5`。预期:`error[E0308]: `match` arms have incompatible types`。

fn main() {
    println!("[步骤1] 最简单的函数调用(定义的顺序无所谓,可以定义在 main 之后)");
    another_function();

    println!("[步骤2] 参数:必须标注类型");
    print_labeled(5, 'h');
    println!("  add(3, 4) = {}", add(3, 4));

    println!("[步骤3] 语句 vs 表达式");
    // let 是语句:没有返回值。所以 `let x = (let y = 6)` 不成立。
    let y = {
        let x = 3; // 语句,以分号结尾
        x + 1 // 表达式,没有分号 → 这个块的值是 4
    };
    println!("  块表达式的值:y = {y}");
    // 这个块末尾加了分号,值是 ();clippy 与 rustc 都会提醒“这个表达式没用”,这里是故意演示
    #[allow(clippy::let_unit_value, clippy::no_effect, unused_must_use)]
    let z = {
        let x = 3;
        x + 1; // 加了分号变成语句,块的值是 ()
    };
    println!("  最后一行带分号的块:z = {z:?}");

    println!("[步骤4] 返回值");
    println!("  five() = {}", five());
    println!("  plus_one(5) = {}", plus_one(5));
    println!(
        "  sign(-9) = {}, sign(0) = {}, sign(9) = {}",
        sign(-9),
        sign(0),
        sign(9)
    );

    println!("[步骤5] return 提前返回");
    println!(
        "  first_even(&[1, 3, 4, 6]) = {:?}",
        first_even(&[1, 3, 4, 6])
    );
    println!("  first_even(&[1, 3]) = {:?}", first_even(&[1, 3]));

    println!("[步骤6] 返回多个值:元组");
    let (q, r) = div_rem(17, 5);
    println!("  17 / 5 = {q} 余 {r}");

    println!("[步骤7] if / match 也是表达式");
    let n = 7;
    let kind = if n % 2 == 0 { "偶数" } else { "奇数" };
    println!("  {n} 是{kind}");
    println!(
        "  describe(0) = {}, describe(5) = {}, describe(-5) = {}",
        describe(0),
        describe(5),
        describe(-5)
    );

    println!("[步骤8] ! 类型(never):让某个分支“永不返回”");
    let input = "42";
    let n: i32 = match input.parse() {
        Ok(v) => v,
        Err(_) => fail("无法解析"), // fail 返回 !,可以当作 i32 使用
    };
    println!("  解析得到 {n}");

    println!("[步骤9] 函数里的函数(嵌套函数)与函数指针");
    fn square(x: i32) -> i32 {
        x * x
    }
    let f: fn(i32) -> i32 = square; // 函数名可以赋给“函数指针”类型
    println!("  通过函数指针调用 f(7) = {}", f(7));
    println!("  apply_twice(square, 3) = {}", apply_twice(square, 3));
    println!("  apply_twice(闭包, 3) = {}", apply_twice(|x| x + 10, 3));

    println!("[步骤10] 函数没有默认参数、没有重载、没有可变参数;用结构体/Option/宏代替");
    println!("  greet(Some(\"Ferris\")) = {}", greet(Some("Ferris")));
    println!("  greet(None) = {}", greet(None));

    println!("[步骤11] 递归");
    println!("  factorial(10) = {}", factorial(10));
}

fn another_function() {
    println!("  我是 another_function,没有参数也没有返回值");
}

fn print_labeled(value: i32, unit_label: char) {
    println!("  测量值是 {value}{unit_label}");
}

fn add(a: i32, b: i32) -> i32 {
    a + b // 没有分号:这是返回值
}

fn five() -> i32 {
    5
}

fn plus_one(x: i32) -> i32 {
    x + 1
}

/// if 的每个分支都是表达式,整个 if 就是函数的返回值
fn sign(n: i32) -> i32 {
    if n < 0 {
        -1
    } else if n == 0 {
        0
    } else {
        1
    }
}

// 故意用 for + return 演示“提前返回”;clippy 会建议改成迭代器的 find,那是更地道的写法(见第 13 章)
#[allow(clippy::manual_find)]
fn first_even(xs: &[i32]) -> Option<i32> {
    for &x in xs {
        if x % 2 == 0 {
            return Some(x); // 提前返回
        }
    }
    None // 末尾表达式
}

fn div_rem(a: i32, b: i32) -> (i32, i32) {
    (a / b, a % b)
}

fn describe(n: i32) -> &'static str {
    match n {
        0 => "零",
        n if n > 0 => "正数",
        _ => "负数",
    }
}

/// 返回类型 `!`:永不返回。panic! 本身的类型就是 `!`。
fn fail(msg: &str) -> ! {
    panic!("致命错误:{msg}")
}

fn apply_twice(f: fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

fn greet(name: Option<&str>) -> String {
    match name {
        Some(n) => format!("你好,{n}!"),
        None => "你好,陌生人!".to_string(),
    }
}

fn factorial(n: u64) -> u64 {
    if n <= 1 { 1 } else { n * factorial(n - 1) }
}
