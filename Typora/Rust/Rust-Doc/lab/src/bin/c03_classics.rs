//! # c03_classics:第 3 章“通关小程序”——把变量、类型、函数、控制流、格式化用起来
//!
//! 运行:`cargo run -p lab --bin c03_classics`
//!
//! 对应文档:docs/ch03-common-concepts.md(章末“动手实验”)
//! 这是官方书第 3 章末尾建议的三个练习的完整版:温度转换、斐波那契、圣诞十二天,外加 FizzBuzz 和一个小统计表。
//!
//! ## 观察什么
//! - 数值运算:`f64` 做温度转换,`u64` + `checked_add` 做斐波那契(会在第 94 项溢出)。
//! - 控制流:`for` / `match` / `if` / 带标签 `break`。
//! - 格式化:对齐的表格输出。
//! - 数组与元组:圣诞歌词用数组存礼物,统计表用元组数组存数据。
//!
//! ## 试着改改
//! 1. 把 `fibonacci_checked` 里的 `checked_add` 改成 `+`,把 n 设为 100,用 debug 构建运行,
//!    观察 `attempt to add with overflow` panic;再用 `--release` 运行,看到悄悄回绕的错误结果。
//! 2. 给 `fizzbuzz` 加一个规则:能被 7 整除时输出 "Bazz"。注意 match 守卫的顺序。
//! 3. 把 `GIFTS` 数组少写一个元素(11 个)。预期:`error[E0308]: mismatched types`(expected an array with a size of 12)。
//! 4. 把 `celsius_to_fahrenheit` 的参数改成 `i32`,再传 `36.6`。预期:`error[E0308]: mismatched types`。
//! 5. 在 `main` 里用 `--nth 30` 之类的参数控制斐波那契项数(提示:`std::env::args()` + `parse`)。

const GIFTS: [&str; 12] = [
    "a partridge in a pear tree",
    "two turtle doves",
    "three french hens",
    "four calling birds",
    "five golden rings",
    "six geese a-laying",
    "seven swans a-swimming",
    "eight maids a-milking",
    "nine ladies dancing",
    "ten lords a-leaping",
    "eleven pipers piping",
    "twelve drummers drumming",
];
const ORDINALS: [&str; 12] = [
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth",
    "eleventh", "twelfth",
];

fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

/// 第 n 个斐波那契数(从 F(0)=0, F(1)=1 起)。u64 装不下时返回 None,而不是 panic 或回绕。
fn fibonacci_checked(n: u32) -> Option<u64> {
    let (mut a, mut b) = (0_u64, 1_u64);
    for _ in 0..n {
        let next = a.checked_add(b)?; // `?` 在 Option 上:None 就直接 return None
        a = b;
        b = next;
    }
    Some(a)
}

fn fizzbuzz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => n.to_string(),
    }
}

fn main() {
    println!("[步骤1] 温度转换(摄氏 <-> 华氏)");
    println!("  {:>8} {:>8}", "摄氏°C", "华氏°F");
    for c in [-40.0, 0.0, 36.6, 100.0] {
        let f = celsius_to_fahrenheit(c);
        println!(
            "  {c:>8.1} {f:>8.1}   (转回来:{:.1})",
            fahrenheit_to_celsius(f)
        );
    }

    println!("[步骤2] 斐波那契:前 15 项,以及溢出边界");
    let first: Vec<u64> = (0..15).map(|n| fibonacci_checked(n).unwrap()).collect();
    println!("  F(0..15) = {first:?}");
    let mut last_ok = 0;
    for n in 0.. {
        // 无限区间,直到溢出才 break
        if fibonacci_checked(n).is_none() {
            break;
        }
        last_ok = n;
    }
    println!(
        "  u64 能装下的最大项是 F({last_ok}) = {}",
        fibonacci_checked(last_ok).unwrap()
    );
    println!(
        "  F({}) 开始溢出:checked 返回 {:?}",
        last_ok + 1,
        fibonacci_checked(last_ok + 1)
    );

    println!("[步骤3] FizzBuzz(1..=15)");
    let line: Vec<String> = (1..=15).map(fizzbuzz).collect();
    println!("  {}", line.join(" "));

    println!("[步骤4] 圣诞十二天(只打印第 1、2、3、12 天,节省篇幅)");
    for day in [1, 2, 3, 12] {
        println!(
            "  On the {} day of Christmas my true love sent to me:",
            ORDINALS[day - 1]
        );
        for i in (0..day).rev() {
            // 最后一句如果不是第一天,要加 "And"
            if i == 0 && day > 1 {
                println!("    And {}", GIFTS[i]);
            } else {
                println!("    {}", GIFTS[i]);
            }
        }
    }

    println!("[步骤5] 一个小统计表:数组 + 元组 + 迭代器 + 格式化");
    let scores = [("小明", 92_u32), ("小红", 85), ("小刚", 77), ("小丽", 100)];
    let total: u32 = scores.iter().map(|&(_, s)| s).sum();
    let avg = total as f64 / scores.len() as f64; // 整数转浮点要用 as
    let (best_name, best_score) = scores.iter().copied().max_by_key(|&(_, s)| s).unwrap();
    println!("  {:<4}|{:>5}|{:>8}", "姓名", "分数", "等级");
    println!("  {:-<4}+{:->5}+{:->8}", "", "", "");
    for (name, score) in scores {
        let grade = match score {
            90..=100 => "优秀",
            80..=89 => "良好",
            60..=79 => "及格",
            _ => "不及格",
        };
        println!("  {name:<4}|{score:>5}|{grade:>8}");
    }
    println!("  平均分 {avg:.2},最高分 {best_name} {best_score}");
}
