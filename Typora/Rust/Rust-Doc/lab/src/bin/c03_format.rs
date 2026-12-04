//! # c03_format:println! / format! 的格式化“迷你语言”
//!
//! 运行:`cargo run -p lab --bin c03_format`
//!
//! 对应文档:docs/ch03-common-concepts.md(格式化输出一节)
//!
//! ## 格式串语法速记
//! `{ 参数 : 填充 对齐 符号 # 0 宽度 .精度 类型 }`
//! - 参数:空 / 序号 `0` / 名字 `name`
//! - 对齐:`<` 左  `^` 居中  `>` 右(数字默认右对齐,字符串默认左对齐)
//! - 符号:`+` 强制显示正号
//! - `#`:“备用格式”——`{:#x}` 加 `0x`,`{:#?}` 变成多行美化
//! - `0`:用 0 补宽度(跟在 `#` 后面,如 `{:#06x}`)
//! - 宽度/精度可以是字面量,也可以是 `名字$` / `序号$` / `*`
//! - 类型:空=Display  `?`=Debug  `x X o b e E p`
//!
//! ## 观察什么
//! 每一行输出都带“格式串 → 结果”,左边是你写的,右边是实际打印的,方便对照。
//!
//! ## 试着改改
//! 1. 写 `println!("{}")`。预期:`error: 1 positional argument in format string, but no arguments were given`。
//! 2. 写 `println!("{}", 1, 2)`。预期:`error: argument never used`。
//! 3. 写 `struct P; println!("{}", P);`。预期:`error[E0277]: `P` doesn't implement `std::fmt::Display``。
//! 4. 写 `struct P; println!("{:?}", P);`。预期:`error[E0277]: `P` doesn't implement `Debug``(加 `#[derive(Debug)]` 即可)。
//! 5. 写 `println!("{:>w$}", 1)`,但没有定义 `w`。预期:`error[E0425]: cannot find value `w` in this scope`。
//! 6. 把 [步骤10] 里的 `{:^10}` 对中文字符串使用,观察宽度:Rust 按“字符个数”补空格,不是按显示宽度,
//!    所以中英混排的表格会错位(解决:`unicode-width` crate)。

// 本 demo 故意把字面量直接作为参数传给 println!,用来展示各种占位符写法
#![allow(clippy::print_literal)]

use std::collections::BTreeMap;
use std::fmt;
use std::fmt::Write as _; // 引入 write! 到 String 所需的 trait,`as _` 表示只引入 trait、不引入名字

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

// 自己实现 Display(给用户看的格式)
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

// 想让自定义类型也支持 {:>10} 这样的宽度/对齐,用 f.pad
struct Tag(&'static str);
impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.pad(self.0)
    }
}

// 字段只被 derive(Debug) 读取时,rustc 的 dead_code 分析会认为“从没读过”并警告,
// 这里字段的唯一用途就是被 Debug 打印,所以用 allow 说明。
#[allow(dead_code)]
#[derive(Debug)]
enum Shape {
    Circle { radius: f64 },
    Rect(f64, f64),
    Unit,
}

fn main() {
    let pi = std::f64::consts::PI;
    let n = 255;
    let name = "Ferris";

    println!("[步骤1] 基础占位符:{{}} 按顺序、{{0}} 按序号、{{name}} 按名字、内联捕获");
    println!("  {{}} {{}}        -> {} {}", "a", "b");
    println!("  {{1}} {{0}} {{1}}   -> {1} {0} {1}", "a", "b");
    println!("  {{x}} 命名参数   -> {x} {y}", x = 1, y = 2);
    println!("  内联捕获 {{name}} -> {name}");
    println!("  混用           -> {} {name} {0}", 7); // 位置参数和内联捕获可以混用
    println!("  表达式不能直接写进花括号,要放在后面当参数:{}", 1 + 2);

    println!("[步骤2] 进制与类型字母");
    println!("  {{}}    -> {n}");
    println!("  {{:x}}  -> {n:x}      {{:X}} -> {n:X}");
    println!("  {{:o}}  -> {n:o}");
    println!("  {{:b}}  -> {n:b}");
    println!("  {{:#x}} -> {n:#x}     {{:#X}} -> {n:#X}  {{:#o}} -> {n:#o}  {{:#b}} -> {n:#b}");
    println!("  {{:08b}}  -> {n:08b}     {{:#010b}} -> {n:#010b}   {{:#06x}} -> {n:#06x}");
    println!(
        "  {{:e}} -> {:e}   {{:E}} -> {:E}   (科学计数法)",
        1234.5_f64, 0.00012_f64
    );
    println!(
        "  负数十六进制(补码):{{:x}} of -1_i8 -> {:x}   -1_i32 -> {:x}",
        -1_i8, -1_i32
    );

    println!("[步骤3] 宽度、对齐、填充");
    println!(
        "  [{{:8}}]    -> [{:8}]    [{{:8}}] 字符串 -> [{:8}](数字默认右对齐,字符串默认左对齐)",
        42, "ab"
    );
    println!("  [{{:<8}}]   -> [{:<8}]", 42);
    println!("  [{{:>8}}]   -> [{:>8}]", "ab");
    println!(
        "  [{{:^8}}]   -> [{:^8}]  [{{:^7}}] -> [{:^7}](奇数空格时右边多一个)",
        "ab", "ab"
    );
    println!("  [{{:*^9}}]  -> [{:*^9}]", "mid");
    println!("  [{{:-<9}}]  -> [{:-<9}]", "left");
    println!("  [{{:0>5}}]  -> [{:0>5}]", 42);
    println!(
        "  [{{:05}}]   -> [{:05}]   [{{:05}}] of -42 -> [{:05}](0 填充会把符号放最前面)",
        42, -42
    );

    println!("[步骤4] 精度 .N:浮点是小数位,字符串是截断长度");
    println!("  {{:.2}}   -> {pi:.2}");
    println!("  {{:.0}}   -> {pi:.0}");
    println!("  {{:8.3}}  -> [{pi:8.3}]");
    println!("  {{:<8.3}} -> [{pi:<8.3}]");
    println!("  {{:>8.2}} -> [{pi:>8.2}]");
    println!("  {{:08.3}} -> [{pi:08.3}]");
    println!("  {{:+.1}}  -> {:+.1}   {{:+}} -> {:+}", pi, 5);
    println!("  {{:.3}} 字符串 -> {:.3}(只保留前 3 个字符)", "abcdefg");
    println!(
        "  {{:.1}} of 0.25 -> {:.1}(0.25 精确可表示,恰好在中间,取偶数 0.2)   of 0.35 -> {:.1}(0.35 实际存成 0.34999…,所以舍成 0.3)",
        0.25, 0.35
    );
    println!("  {{:.2}} of 2.675 -> {:.2}(2.675 实际存成 2.67499…,所以是 2.67)", 2.675);

    println!("[步骤5] 宽度和精度来自变量:name$ / 序号$ / .*");
    let width = 10;
    let precision = 3;
    println!("  {{:width$}}            -> [{n:width$}]");
    println!("  {{:>width$.precision$}} -> [{pi:>width$.precision$}]");
    println!("  {{:>1$}} (序号 1 当宽度) -> [{:>1$}]", 7, 6);
    println!("  {{:.*}} (先给精度再给值) -> {:.*}", 2, pi);
    println!("  {{:>w$}} 显式命名      -> [{:>w$}]", "x", w = 5);

    println!("[步骤6] 符号与特殊值");
    println!("  {{:+}} -> {:+} {:+} {:+.1}", 5, -5, 0.0);
    println!(
        "  浮点 inf/NaN -> {} {} {}",
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN
    );
    println!(
        "  浮点默认不带多余的 .0:{} {} {};Debug 会带:{:?} {:?}",
        1.0, 1.5, 1e21, 1.0, 1e21
    );
    println!("  很小/很大的浮点 Display:{} {}", 1e-7, 1e15);

    println!("[步骤7] Debug {{:?}} 与美化 Debug {{:#?}}");
    let p = Point { x: 1, y: -2 };
    println!("  Display  {{}}   -> {p}");
    println!("  Debug    {{:?}} -> {p:?}");
    println!("  美化     {{:#?}} ->\n{p:#?}");
    let shapes = vec![
        Shape::Circle { radius: 1.5 },
        Shape::Rect(2.0, 3.0),
        Shape::Unit,
    ];
    println!("  枚举 Vec Debug -> {shapes:?}");
    println!("  枚举 Vec 美化  ->\n{shapes:#?}");
    let mut map = BTreeMap::new();
    map.insert("b", vec![1, 2]);
    map.insert("a", vec![]);
    println!("  BTreeMap Debug -> {map:?}");
    println!(
        "  Option / 元组 / 字符串 Debug -> {:?} {:?} {:?}",
        Some(1),
        (1, "x", 'c'),
        "a\"b\n"
    );
    println!(
        "  Debug 会转义:'\\n' -> {:?},中文 -> {:?}(不转成 \\u{{..}})",
        '\n', "你好"
    );
    println!(
        "  Debug 与整数十六进制:{{:x?}} -> {:x?}  {{:X?}} -> {:X?}",
        vec![10, 255],
        vec![10, 255]
    );
    println!("  {{:#?}} 与 Option -> {:#?}", Some((1, 2)));

    println!("[步骤8] 自定义类型与宽度:f.pad");
    println!("  Display for Point 忽略宽度:[{:>12}]", p);
    println!(
        "  用 f.pad 的 Tag 支持宽度:[{:>8}] [{:<8}] [{:^8}]",
        Tag("ab"),
        Tag("ab"),
        Tag("ab")
    );
    println!("  Point 先 to_string() 再对齐:[{:>12}]", p.to_string());
    // 内建类型的 Debug 对宽度的态度不一:数字尊重,str / char 忽略,Option 把宽度套给里面的字段
    println!(
        "  {{:>8?}} 的怪脾气:[{:>8?}] [{:>8?}] [{:>8?}] [{:>8?}]",
        42,
        "ab",
        'c',
        Some(1)
    );

    println!("[步骤9] format!、write!、writeln!、print! 的关系");
    let s1 = format!("{name}:{n:#x}"); // 返回 String,不打印
    println!("  format! -> {s1:?}");
    let mut buf = String::new();
    write!(buf, "{}-{}", 1, 2).unwrap(); // 写进 String(需要 use std::fmt::Write)
    writeln!(buf, "!").unwrap();
    write!(&mut buf, "第二行").unwrap();
    println!("  write!/writeln! 到 String -> {buf:?}");
    print!("  print! 不换行……");
    println!("(接着写)");
    eprint!("  eprint! 不换行,");
    eprintln!("eprintln! 换行(都写 stderr)");
    let args = format_args!("{}+{}", 1, 2).to_string(); // format_args! 是底层的零分配构造器
    println!("  format_args!(...).to_string() -> {args}");
    println!("  panic!/assert!/expect 的消息也用同样的格式串语法");

    println!("[步骤10] 表格:把前面的东西拼起来");
    let rows = [("苹果", 3, 4.5), ("香蕉", 12, 0.99), ("榴莲", 1, 128.0)];
    println!("  {:<6}|{:>5}|{:>9}", "名称", "数量", "单价");
    println!("  {:-<6}+{:->5}+{:->9}", "", "", "");
    for (item, qty, price) in rows {
        println!("  {item:<6}|{qty:>5}|{price:>9.2}");
    }
    let total: f64 = rows.iter().map(|&(_, q, p)| q as f64 * p).sum();
    println!("  {:>6}  {:>5}  {total:>9.2}", "合计", "");

    println!("[步骤11] 字面花括号:连写两个");
    println!("  {{}} 和 {{{n}}} 和 {{{{}}}}");

    println!("[步骤12] 指针:{{:p}}(每次运行地址不同)");
    let boxed = Box::new(5);
    let addr = format!("{boxed:p}");
    println!("  Box 的地址以 0x 开头:{}", addr.starts_with("0x"));

    println!("[步骤13] 中文与宽度:按“字符个数”补空格");
    println!(
        "  [{:>6}] [{:>6}]  <- 汉字在终端里占 2 格,所以和英文对不齐",
        "ab", "你好"
    );
}
