//! # c06_match_patterns：`match` 全家桶——穷尽性、守卫、`@` 绑定、范围、嵌套、引用模式
//!
//! 运行：`cargo run -p lab --bin c06_match_patterns`
//!
//! ## 观察什么
//! - `match` 是表达式，所有分支类型必须一致；必须「穷尽」所有可能，编译器帮你查漏。
//! - 模式能绑定变量（`Coin::Quarter(state)`）、匹配范围（`1..=5`）、多选（`1 | 2`）、加守卫（`if`）。
//! - `n @ 1..=12`：既测试范围，又把整个值绑定到 `n`。
//! - `_` 通配与「命名通配」（`other`）的区别；`_` 不绑定、不移动。
//! - 匹配引用时的「匹配人体工学」：`match &x` 里绑定出来的是引用。
//!
//! ## 试着改改
//! 1. 删掉 `describe_coin` 中某个分支 → E0004（non-exhaustive patterns: `Coin::Dime` not covered）。
//! 2. 把 `_ => ()` 放在其它分支前面 → 编译通过但有警告 unreachable pattern（后面的分支永远到不了）。
//! 3. 步骤 6：把守卫 `if n % 2 == 0` 去掉，观察输出变化；理解「守卫不参与穷尽性检查」。
//! 4. 给 `u8` 的 match 写 `0..=100` 和 `100..=255`（重叠）——编译通过；再删去 `101..=255` → E0004（`101_u8..=u8::MAX` not covered）。
//! 5. 把某分支的返回类型改成不同类型 → E0308（`match` arms have incompatible types）。

// 本 demo 故意写出「教学用」的 match 形态（单分支 match、手写 Option::map、手写范围、重叠范围），
// clippy 会提示更简洁的写法；这里用文件级 allow 关闭，保持教学意图。
#![allow(
    clippy::single_match,
    clippy::manual_map,
    clippy::manual_range_patterns,
    clippy::match_overlapping_arm,
    clippy::manual_is_ascii_check
)]

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

#[derive(Debug, Clone, Copy)]
enum UsState {
    Alabama,
    Alaska,
}

impl UsState {
    fn existed_in(self, year: u16) -> bool {
        match self {
            UsState::Alabama => year >= 1819,
            UsState::Alaska => year >= 1959,
        }
    }
}

#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState), // 变体携带数据 → 模式里可以把它绑定出来
}

fn value_in_cents(coin: &Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("    幸运硬币！"); // 分支可以是代码块
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            // state: &UsState（因为我们 match 的是 &Coin）
            println!("    来自 {state:?} 的 25 分硬币");
            25
        }
    }
}

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

#[derive(Debug)]
enum Shape {
    Circle { r: f64 },
    Rect { w: f64, h: f64 },
    Triangle(f64, f64, f64),
}

#[derive(Debug)]
enum Expr {
    Num(i64),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
}

struct Point {
    x: i32,
    y: i32,
}

const LIMIT: i32 = 100; // 常量也可以出现在模式里

fn main() {
    println!("=== match 全家桶 ===");

    step(1, "基本 match + 绑定变体里的数据");
    let coins = [
        Coin::Penny,
        Coin::Nickel,
        Coin::Dime,
        Coin::Quarter(UsState::Alaska),
    ];
    let total: u32 = coins.iter().map(|c| value_in_cents(c) as u32).sum();
    println!("  总计 {total} 分");
    println!(
        "  Alaska 在 1900 年存在吗？{}；Alabama 在 1900 年？{}",
        UsState::Alaska.existed_in(1900),
        UsState::Alabama.existed_in(1900)
    );

    step(2, "Option<T> 的 match（几乎每天都在写）");
    println!(
        "  plus_one(Some(5)) = {:?}，plus_one(None) = {:?}",
        plus_one(Some(5)),
        plus_one(None)
    );
    println!("  （实战里直接 x.map(|i| i + 1)，见 c06_option_combinators）");

    step(3, "穷尽性（exhaustive）：漏掉分支是编译错误");
    let n: u8 = 200;
    let size = match n {
        0 => "零",
        1..=9 => "一位数",
        10..=99 => "两位数",
        100..=255 => "三位数", // 去掉它 → E0004：编译器知道 u8 的值域是 0..=255
    };
    println!("  {n} 是 {size}");
    let flag = true;
    let word = match flag {
        true => "真",
        false => "假", // bool 只有两个值，写全了就不需要 _
    };
    println!("  flag = {word}");

    step(4, "兜底：命名通配 vs `_`");
    let dice_roll = 9;
    match dice_roll {
        3 => println!("  得到 3：加帽子"),
        7 => println!("  得到 7：去掉帽子"),
        other => println!("  走 {other} 步（other 绑定了值，可以使用）"),
    }
    match dice_roll {
        3 => println!("  帽子"),
        _ => println!("  `_` 也兜底，但不绑定值：用不到值时用它"), // 不使用的值写 _ 不会有 unused 警告
    }
    match dice_roll {
        3 | 7 => println!("  特殊点数"),
        _ => (), // 什么都不做：用单元值 ()
    }
    println!(
        "  ⚠ 对枚举写 `_ =>` 的风险：以后新增变体时，编译器不再提醒你更新这个 match。想要「新增变体就报错」就老老实实列全变体。"
    );

    step(5, "多选 |、范围 ..=、常量模式");
    for x in [1, 5, 42, 100, 250, -3] {
        let kind = match x {
            1 | 2 | 3 => "很小",
            4..=9 => "小",
            LIMIT => "正好等于常量 LIMIT",
            10..LIMIT => "中", // 半开范围 a..b 模式：Rust 1.80 起稳定
            LIMIT.. => "大（半开范围 LIMIT..）",
            i32::MIN..=0 => "非正数",
        };
        println!("  {x:>4} → {kind}");
    }
    for c in ['a', 'Z', '5', '中', ' '] {
        let k = match c {
            'a'..='z' => "小写字母",
            'A'..='Z' => "大写字母",
            '0'..='9' => "数字",
            c if c.is_alphabetic() => "其它文字（守卫里用 is_alphabetic）",
            _ => "其它",
        };
        println!("  {c:?} → {k}");
    }

    step(6, "匹配守卫（match guard）：`模式 if 条件`");
    for n in [2, 3, -4, 0] {
        let desc = match n {
            n if n < 0 => "负数".to_string(),
            0 => "零".to_string(),
            n if n % 2 == 0 => format!("正偶数 {n}"),
            n => format!("正奇数 {n}"),
        };
        println!("  {desc}");
    }
    // 守卫与 | 的优先级：`1 | 2 if cond` 的 cond 作用于整个 `1 | 2`
    let pair = (4, 4);
    match pair {
        (x, y) if x == y => println!("  相等的一对 {pair:?}"),
        (x, y) if x + y == 8 => println!("  和为 8"),
        _ => println!("  其它"),
    }
    println!("  ⚠ 守卫里的条件不参与穷尽性检查：只靠守卫分支写不全时，仍需要兜底分支。");

    step(7, "`@` 绑定：既测试范围，又拿到值");
    for id in [3, 9, 15, 99] {
        match id {
            small @ 1..=5 => println!("  {id}: 小编号 {small}"),
            mid @ (6..=10 | 20..=30) => {
                println!("  {id}: 中编号 {mid}（@ 后面可以接带括号的 | 模式）")
            }
            other => println!("  {id}: 其它编号 {other}"),
        }
    }
    let msg = Some(7);
    if let Some(n @ 1..=9) = msg {
        println!("  Some(1..=9) 绑定到 n = {n}");
    }

    step(8, "嵌套模式 / 结构体模式 / 元组模式 / 忽略 ..");
    let shapes = [
        Shape::Circle { r: 1.0 },
        Shape::Rect { w: 2.0, h: 3.0 },
        Shape::Rect { w: 4.0, h: 4.0 },
        Shape::Triangle(3.0, 4.0, 5.0),
    ];
    for s in &shapes {
        let area = match s {
            Shape::Circle { r } => std::f64::consts::PI * r * r,
            Shape::Rect { w, h } if (w - h).abs() < f64::EPSILON => w * w, // 守卫识别正方形
            Shape::Rect { w, h } => w * h,
            Shape::Triangle(a, b, c) => {
                let p = (a + b + c) / 2.0; // 海伦公式
                (p * (p - a) * (p - b) * (p - c)).sqrt()
            }
        };
        println!("  {s:?} 面积 = {area:.2}");
    }
    let p = Point { x: 0, y: 7 };
    match p {
        Point { x: 0, y } => println!("  在 y 轴上，y = {y}"), // 字面量 + 绑定混用
        Point { x, y: 0 } => println!("  在 x 轴上，x = {x}"),
        Point { x, y } => println!("  普通点 ({x}, {y})"),
    }
    let Point { x: px, .. } = p; // 解构时只要 x，其余用 .. 忽略
    println!("  let 解构：px = {px}");
    // 嵌套：Expr 表达式树，直接匹配到「负的负数」
    fn simplify_text(e: &Expr) -> String {
        // 匹配 Box 里的内容：stable Rust 没有 box 模式，用 as_ref() 先得到 &Expr
        match e {
            Expr::Neg(inner) => match inner.as_ref() {
                Expr::Neg(inner2) => format!("双重取反，化简为 {inner2:?}"),
                other => format!("单次取反 {other:?}"),
            },
            Expr::Add(a, b) => format!("加法 {a:?} + {b:?}"),
            Expr::Num(n) => format!("数字 {n}"),
        }
    }
    let e = Expr::Neg(Box::new(Expr::Neg(Box::new(Expr::Num(5)))));
    println!("  {}", simplify_text(&e));
    println!(
        "  {}",
        simplify_text(&Expr::Add(Box::new(Expr::Num(1)), Box::new(Expr::Num(2))))
    );

    step(9, "元组 match：同时判断多个值（FizzBuzz 经典写法）");
    for i in [3, 5, 15, 7] {
        let out = match (i % 3, i % 5) {
            (0, 0) => "FizzBuzz".to_string(),
            (0, _) => "Fizz".to_string(),
            (_, 0) => "Buzz".to_string(),
            _ => i.to_string(),
        };
        println!("  {i} → {out}");
    }

    step(10, "切片模式（预览 ch19）");
    fn describe(xs: &[i32]) -> String {
        match xs {
            [] => "空".to_string(),
            [x] => format!("一个元素 {x}"),
            [first, .., last] if first == last => format!("首尾相同 {first}"),
            [first, rest @ ..] => format!("首元素 {first}，剩余 {} 个：{rest:?}", rest.len()),
        }
    }
    for xs in [&[][..], &[1][..], &[7, 8, 7][..], &[1, 2, 3][..]] {
        println!("  {xs:?} → {}", describe(xs));
    }

    step(11, "引用与 ref：匹配 &T、ref / ref mut（预览 ch19）");
    let name = Some(String::from("小明"));
    // match name { Some(s) => .., None => .. } 会把 String 从 name 里搬走，之后 name 不能用
    match &name {
        Some(s) => println!("  匹配 &Option<String>：s 是 &String = {s}"), // 默认绑定模式：自动变成引用
        None => {}
    }
    match name {
        Some(ref s) => println!("  ref 老写法：s 也是 &String = {s}"),
        None => {}
    }
    println!("  name 仍可用：{name:?}");
    let mut counter = Some(1);
    match &mut counter {
        Some(n) => *n += 10, // 匹配 &mut：n 是 &mut i32
        None => {}
    }
    println!("  修改后 counter = {counter:?}");
    let pair = (1, 2);
    let &(a, b) = &pair; // 在模式里写 & 解引用
    println!("  &(a, b) 解构引用：{a} {b}");

    step(12, "matches! 宏 与 match 作为表达式");
    let c = Coin::Quarter(UsState::Alabama);
    println!(
        "  matches!(c, Coin::Quarter(_)) = {}",
        matches!(c, Coin::Quarter(_))
    );
    println!(
        "  matches!(Some(5), Some(n) if n > 3) = {}",
        matches!(Some(5), Some(n) if n > 3)
    );
    println!(
        "  matches!('x', 'a'..='z' | 'A'..='Z') = {}",
        matches!('x', 'a'..='z' | 'A'..='Z')
    );
    let label = match 5 {
        n if n > 3 => "大",
        _ => "小",
    }; // match 本身是表达式，值可以直接赋给变量
    println!("  label = {label}");
    // 发散分支：continue / return / panic! 的类型是 !，可以与任意类型统一
    let mut sum = 0;
    for s in ["1", "x", "3"] {
        let n: i32 = match s.parse() {
            Ok(n) => n,
            Err(_) => continue, // 类型为 !，所以整个 match 仍是 i32
        };
        sum += n;
    }
    println!("  跳过非法输入后的和 = {sum}");

    println!("\n=== 结束 ===");
}
