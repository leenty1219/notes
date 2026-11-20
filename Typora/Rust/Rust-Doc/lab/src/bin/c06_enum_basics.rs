//! # c06_enum_basics：枚举（enum）——数据携带、方法、C 风格判别值与 `as` 转换
//!
//! 运行：`cargo run -p lab --bin c06_enum_basics`
//!
//! ## 观察什么
//! - Rust 的枚举是「和类型」（sum type / tagged union）：每个变体可以携带不同形状的数据。
//! - 变体名自带命名空间：`IpAddr::V4(..)`；变体构造器本身就是函数，可以直接传给 `map`。
//! - C 风格枚举有判别值（discriminant），可用 `as` 转成整数；反向（整数→枚举）没有 `as`，要用 `TryFrom`。
//! - 枚举也能 `impl`，方法里用 `match self` 分派。
//!
//! ## 试着改改
//! 1. 在 `Weekday` 里给两个变体写相同的判别值，如都 `= 1` → E0081（discriminant value `1` assigned more than once）。
//! 2. 写 `let w = 3 as Weekday;` → E0605（non-primitive cast: `i32` as `Weekday`）。
//! 3. 给携带 `String` 的枚举 derive `Copy` → E0204。
//! 4. 在 `IpAddr` 的 `match` 里漏掉一个变体 → E0004（non-exhaustive patterns）。
//! 5. 把 `Message::Move { x: 1, y: 2 }` 写成 `Message::Move(1, 2)` → E0533 / E0618（Move 是结构体风格变体）。

use std::fmt;

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

// ── 1. 最朴素：只有「种类」没有数据 ──
#[derive(Debug, Clone, Copy, PartialEq)]
enum IpAddrKind {
    V4,
    V6,
}

// ── 2. 每个变体携带不同类型的数据（不需要再包一层 struct）──
#[derive(Debug, Clone, PartialEq)]
enum IpAddr {
    V4(u8, u8, u8, u8), // 元组风格变体：4 个 u8
    V6(String),         // 另一个变体：携带 String
}

// ── 3. 三种变体风格混合：单元 / 元组 / 结构体 ──
#[derive(Debug, Clone, PartialEq)]
enum Message {
    Quit,                    // 单元变体：无数据
    Move { x: i32, y: i32 }, // 结构体风格变体：具名字段
    Write(String),           // 元组风格变体：一个 String
    ChangeColor(u8, u8, u8), // 元组风格变体：三个 u8
}

// 枚举也有 impl 块——和结构体一样。
impl Message {
    fn call(&self) -> String {
        match self {
            Message::Quit => "退出".to_string(),
            Message::Move { x, y } => format!("移动到 ({x}, {y})"),
            Message::Write(text) => format!("写入 {text:?}"),
            Message::ChangeColor(r, g, b) => format!("变色 #{r:02x}{g:02x}{b:02x}"),
        }
    }

    /// 在 impl 内部可以用 Self::Variant，少写类型名。
    fn is_quit(&self) -> bool {
        matches!(self, Self::Quit)
    }
}

impl fmt::Display for IpAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IpAddr::V4(a, b, c, d) => write!(f, "{a}.{b}.{c}.{d}"),
            IpAddr::V6(s) => write!(f, "{s}"),
        }
    }
}

// ── 4. C 风格枚举：判别值与 as ──
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)] // 指定底层类型；不写默认是 isize 大小（但编译器会选合适的存储）
enum Weekday {
    Mon = 1, // 手工指定起点
    Tue,     // 自动 +1 → 2
    Wed,     // 3
    Thu,
    Fri,
    Sat = 10, // 也可以跳着写
    Sun,      // 11
}

// 整数 → 枚举：没有 `as`（因为不是所有整数都有对应变体），要自己写 TryFrom。
impl TryFrom<u8> for Weekday {
    type Error = String;
    fn try_from(n: u8) -> Result<Self, Self::Error> {
        Ok(match n {
            1 => Weekday::Mon,
            2 => Weekday::Tue,
            3 => Weekday::Wed,
            4 => Weekday::Thu,
            5 => Weekday::Fri,
            10 => Weekday::Sat,
            11 => Weekday::Sun,
            other => return Err(format!("{other} 不是合法的星期值")),
        })
    }
}

impl Weekday {
    fn is_weekend(self) -> bool {
        matches!(self, Weekday::Sat | Weekday::Sun)
    }
}

// ── 5. 变体构造器就是函数 ──
#[derive(Debug)]
enum Shape {
    Circle(f64),
    Square(f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Square(s) => s * s,
        }
    }
}

fn main() {
    println!("=== 枚举基础 ===");

    step(1, "最简单的枚举 + 路径语法 Enum::Variant");
    let four = IpAddrKind::V4;
    let six = IpAddrKind::V6;
    println!("  {four:?} {six:?}，相等吗？{}", four == six);
    fn route(kind: IpAddrKind) -> &'static str {
        match kind {
            IpAddrKind::V4 => "走 v4 路由",
            IpAddrKind::V6 => "走 v6 路由",
        }
    }
    println!("  {}, {}", route(four), route(six));

    step(2, "变体携带数据：比「struct + 枚举」更紧凑");
    let home = IpAddr::V4(127, 0, 0, 1);
    let loopback = IpAddr::V6(String::from("::1"));
    println!("  home = {home}（Display），Debug：{home:?}");
    println!("  loopback = {loopback}，Debug：{loopback:?}");
    println!(
        "  每个变体可以有完全不同的形状——同样的需求用 struct 要么留一堆空字段，要么拆很多类型。"
    );

    step(3, "三种变体风格 + impl 方法");
    let msgs = [
        Message::Quit,
        Message::Move { x: 3, y: -1 },
        Message::Write("hi".to_string()),
        Message::ChangeColor(255, 128, 0),
    ];
    for m in &msgs {
        println!("  {:<30} → {}", format!("{m:?}"), m.call());
    }
    println!(
        "  msgs[0].is_quit() = {}，msgs[1].is_quit() = {}",
        msgs[0].is_quit(),
        msgs[1].is_quit()
    );

    step(4, "C 风格枚举：判别值 & as");
    println!(
        "  Mon as u8 = {}，Tue as u8 = {}，Fri as i32 = {}，Sat as u8 = {}，Sun as u8 = {}",
        Weekday::Mon as u8,
        Weekday::Tue as u8,
        Weekday::Fri as i32,
        Weekday::Sat as u8,
        Weekday::Sun as u8
    );
    println!("  枚举 → 整数用 as（总是安全）；整数 → 枚举没有 as，用 TryFrom：");
    for n in [1u8, 3, 7, 11] {
        match Weekday::try_from(n) {
            Ok(d) => println!("    {n} → {d:?}，周末？{}", d.is_weekend()),
            Err(e) => println!("    {n} → 错误：{e}"),
        }
    }
    let r: Result<Weekday, _> = 4u8.try_into(); // 实现了 TryFrom 就白送 TryInto
    println!("  4u8.try_into() = {r:?}");
    println!(
        "  社区：想少写这段样板可以用 num_enum / strum / enum-iterator 等 crate（见 x03-community-crates.md）"
    );
    println!(
        "  size_of::<Weekday>() = {}（repr(u8)）",
        size_of::<Weekday>()
    );

    step(5, "变体构造器是函数：可以直接传给 map");
    let radii = [1.0, 2.5, 4.0];
    let circles: Vec<Shape> = radii.iter().copied().map(Shape::Circle).collect(); // Shape::Circle: fn(f64) -> Shape
    println!("  {circles:?}");
    let squares: Vec<Shape> = radii.iter().copied().map(Shape::Square).collect();
    println!(
        "  面积：圆 {:.2}，方 {:.2}",
        circles[1].area(),
        squares[1].area()
    );
    println!("  {squares:?}");
    let owned: Vec<Message> = ["a", "b"]
        .into_iter()
        .map(String::from)
        .map(Message::Write)
        .collect();
    println!("  {owned:?}");

    step(6, "use Enum::* 把变体引入作用域（适度使用）");
    {
        use IpAddrKind::*; // 局部引入，避免到处写 IpAddrKind::
        let k = V4;
        println!("  现在可以直接写 V4：{k:?}");
    }
    println!(
        "  常见用法：match 前局部 use；库里的 Option::{{None, Some}} 正是通过 prelude 这样引入的"
    );

    step(7, "枚举比较与 Clone");
    let a = Message::Move { x: 1, y: 2 };
    let b = a.clone();
    println!("  a == b ? {}；a == Quit ? {}", a == b, a == Message::Quit);

    println!("\n=== 结束 ===");
}
