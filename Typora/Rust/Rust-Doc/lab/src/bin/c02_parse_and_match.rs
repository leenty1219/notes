//! # c02_parse_and_match:parse + 遮蔽(shadowing)+ match Ordering
//!
//! 运行:`cargo run -p lab --bin c02_parse_and_match`
//!
//! 对应文档:docs/ch02-guessing-game.md(“Comparing the Guess to the Secret Number”和“Handling Invalid Input”)
//!
//! ## 观察什么
//! - `"abc".parse::<u32>()` 不会崩,返回 `Err`;`.expect()` 才会把 Err 变成崩溃。
//! - `parse` 对输入非常严格:空格、`+` 之外的符号、下划线、`0x` 前缀都不认。
//!   所以才要先 `trim()`。
//! - `match` 必须覆盖 `Ordering` 的全部三个变体(Less / Equal / Greater),漏一个编译不过。
//! - `match` 本身是表达式,可以直接拿它的值。
//!
//! ## 试着改改
//! 1. 删掉 `match guess.cmp(&secret)` 里的 `Ordering::Equal` 那一行。
//!    预期:`error[E0004]: non-exhaustive patterns: `std::cmp::Ordering::Equal` not covered`。
//! 2. 把 `let guess: u32` 的类型标注去掉,写成 `let guess = guess.trim().parse().unwrap();` 。
//!    预期:`error[E0284]: type annotations needed`(编译器不知道你想 parse 成什么数)。
//! 3. 把 `secret: u32` 改成 `secret: i32` 而 guess 仍是 u32。
//!    预期:`error[E0308]: mismatched types`(expected `&u32`, found `&i32`)。
//!    Rust 绝不会悄悄在不同整数类型之间转换。
//! 4. 给 PARSE_CASES 多加几个输入,例如 `"1e3"`、`"٣"`(阿拉伯数字 3)、`"００７"`(全角数字),
//!    猜猜结果再运行验证。

use std::cmp::Ordering;

fn main() {
    println!("[步骤1] cmp 返回 Ordering,三种结果");
    for (a, b) in [(1, 2), (2, 2), (3, 2)] {
        // `a.cmp(&b)`:参数是引用 &b,因为比较不需要拿走所有权
        let ord: Ordering = a.cmp(&b);
        println!("  {a}.cmp(&{b}) = {ord:?}");
    }

    println!("[步骤2] match 是表达式:每个分支的值类型必须一致");
    let secret: u32 = 38;
    for guess in [50_u32, 10, 38] {
        let hint = match guess.cmp(&secret) {
            Ordering::Less => "太小了",
            Ordering::Greater => "太大了",
            Ordering::Equal => "猜对了",
        };
        println!("  猜 {guess:>2} vs 答案 {secret}:{hint}");
    }

    println!("[步骤3] parse 对各种输入的反应(目标类型 u32)");
    const PARSE_CASES: [&str; 11] = [
        "42",
        " 42 ",
        "42\n",
        "+7",
        "-5",
        "",
        "abc",
        "4_2",
        "0x2A",
        "4294967295",
        "4294967296",
    ];
    for s in PARSE_CASES {
        // 用 Debug 格式 {:?} 打印,能看见引号和 \n,空白字符不会“隐形”。
        // 注意:str 的 Debug 实现会忽略宽度参数,{s:<14?} 不会补空格,
        // 所以先 format! 成 String,再用 {shown:<14} 对齐。
        let shown = format!("{s:?}");
        match s.parse::<u32>() {
            Ok(n) => println!("  {shown:<14} -> Ok({n})"),
            Err(e) => println!("  {shown:<14} -> Err: {e}"),
        }
    }

    println!("[步骤4] 先 trim 再 parse:书里那一行的拆解");
    let raw = String::from("  76\n"); // 假装这是 read_line 读到的
    println!("  raw           = {raw:?}");
    let trimmed = raw.trim();
    println!("  raw.trim()    = {trimmed:?}");
    // 遮蔽:新的 guess(u32)盖住旧的 guess(String)。旧的还在,只是名字够不着了。
    let guess = raw;
    let guess: u32 = guess.trim().parse().expect("请输入数字");
    println!("  遮蔽后的 guess = {guess}(类型 u32)");

    println!("[步骤5] 不用 expect,自己处理 Err:这是“输入错了继续玩”的基础");
    for text in ["50", "fifty", "101"] {
        let guess: u32 = match text.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("  {text:?} 不是数字,跳过");
                continue; // 在 for/loop 里,continue 直接进入下一轮
            }
        };
        println!("  {text:?} 解析成功:{guess}");
    }

    println!("[步骤6] 其他进制:parse 只认十进制,别的用 from_str_radix");
    println!(
        "  u32::from_str_radix(\"2A\", 16) = {:?}",
        u32::from_str_radix("2A", 16)
    );
    println!(
        "  u32::from_str_radix(\"101010\", 2) = {:?}",
        u32::from_str_radix("101010", 2)
    );

    println!("[步骤7] Ordering 的小工具");
    let o = 1.cmp(&2);
    println!("  Less.reverse() = {:?}", o.reverse());
    println!("  Less.is_lt() = {}, is_ge() = {}", o.is_lt(), o.is_ge());
    // then_with:第一关键字相等时,才看第二关键字(排序多字段时的标准写法)
    let by_len_then_alpha = "pear"
        .len()
        .cmp(&"fig".len())
        .then_with(|| "pear".cmp("fig"));
    println!("  先比长度再比字母:\"pear\" vs \"fig\" = {by_len_then_alpha:?}");
}
