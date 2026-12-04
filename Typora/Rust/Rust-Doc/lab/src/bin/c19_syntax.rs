//! # c19_syntax：模式语法全家福
//!
//! 运行：`cargo run -p lab --bin c19_syntax`
//!
//! 观察：字面量、命名变量（遮蔽！）、`|`、范围 `..=`、解构 struct/enum/tuple/嵌套/引用、
//! 忽略（`_` `_x` `..`）、match guard、`@` 绑定，每个小节一段输出。
//!
//! 试着改改：
//! 1. 把 `match x { Some(50) ... Some(y) ... }` 里的 `Some(y)` 改成你外面已有的变量名，体会"命名变量遮蔽"。
//! 2. 把 `1..=5` 改成 `1..5`（排除式范围）：在 1.97 上 match 里的 `a..b` 也是稳定的，试试能否通过并观察穷尽性检查。
//! 3. 删掉 `Point3 { x, .. }` 里的 `..`：E0027（模式没有列出所有字段）。
//! 4. 在 `_x` 与 `_` 之间切换，观察 `String` 的所有权是否被移走（E0382 / 不报错）。

struct Point {
    x: i32,
    y: i32,
}
struct Point3 {
    x: i32,
    y: i32,
    z: i32,
}
enum Color {
    Rgb(i32, i32, i32),
    Hsv(i32, i32, i32),
}
enum Message {
    ChangeColor(Color),
    Hello { id: i32 },
}

fn main() {
    println!("== 1. 字面量 ==");
    let x = 1;
    match x {
        1 => println!("  一"),
        2 => println!("  二"),
        _ => println!("  很多"),
    }

    println!("== 2. 命名变量与遮蔽 ==");
    let x = Some(5);
    let y = 10;
    match x {
        Some(50) => println!("  50"),
        Some(y) => println!("  匹配 Some(y)，内层 y = {y}（新变量，遮蔽了外层的 10）"),
        _ => println!("  其它"),
    }
    println!("  外层 y 仍是 {y}");

    println!("== 3. 多个模式 | ==");
    for n in [1, 2, 3] {
        match n {
            1 | 2 => println!("  {n}: 一或二"),
            _ => println!("  {n}: 其它"),
        }
    }

    println!("== 4. 范围 ..= （整数和 char）==");
    for n in [3, 9] {
        match n {
            1..=5 => println!("  {n}: 1 到 5"),
            _ => println!("  {n}: 其它"),
        }
    }
    for c in ['a', 'k', 'Z', '中'] {
        match c {
            'a'..='j' => println!("  {c}: 前半小写"),
            'k'..='z' => println!("  {c}: 后半小写"),
            'A'..='Z' => println!("  {c}: 大写"),
            _ => println!("  {c}: 其它"),
        }
    }
    // 半开范围（1.80+ 稳定）：x..  ..=x  a..b
    for n in [0, 5, 100] {
        match n {
            ..0 => println!("  {n}: 负数"),
            0..10 => println!("  {n}: 0..10"),
            10.. => println!("  {n}: >=10"),
        }
    }

    println!("== 5. 解构 struct ==");
    let p = Point { x: 0, y: 7 };
    let Point { x: a, y: b } = p; // 改名
    println!("  a={a} b={b}");
    let Point { x, y } = Point { x: 1, y: 2 }; // 简写
    println!("  x={x} y={y}");
    match (Point { x: 0, y: 7 }) {
        Point { x, y: 0 } => println!("  在 x 轴上 {x}"),
        Point { x: 0, y } => println!("  在 y 轴上 {y}"),
        Point { x, y } => println!("  都不在 {x},{y}"),
    }

    println!("== 6. 解构 enum（嵌套）==");
    let msgs = [
        Message::ChangeColor(Color::Rgb(0, 160, 255)),
        Message::ChangeColor(Color::Hsv(210, 100, 50)),
        Message::Hello { id: 3 },
    ];
    for m in msgs {
        match m {
            Message::ChangeColor(Color::Rgb(r, g, b)) => println!("  RGB {r},{g},{b}"),
            Message::ChangeColor(Color::Hsv(h, s, v)) => println!("  HSV {h},{s},{v}"),
            Message::Hello { id } => println!("  hello {id}"),
        }
    }

    println!("== 7. 结构体和元组混合解构 ==");
    let ((feet, inches), Point { x, y }) = ((3, 10), Point { x: 3, y: -10 });
    println!("  {feet}'{inches}\"  ({x},{y})");

    println!("== 8. 忽略 ==");
    let (first, _, third) = (1, 2, 3);
    println!("  first={first} third={third}");
    let _unused = String::from("x"); // 下划线开头：绑定了但不警告
    let s = Some(String::from("hello"));
    #[allow(clippy::redundant_pattern_matching)] // 故意：演示 `_` 不绑定，所以不会移动
    if let Some(_) = s {
        println!("  `_` 不绑定，所以 s 没被移动");
    }
    println!("  s 还能用: {s:?}");
    let p3 = Point3 { x: 1, y: 2, z: 3 };
    let Point3 { x, .. } = p3; // .. 忽略剩余字段
    println!("  只要 x={x} (y={}, z={} 仍在 p3 里)", p3.y, p3.z);
    let nums = (2, 4, 8, 16, 32);
    let (first, .., last) = nums;
    println!("  first={first} last={last}");

    println!("== 9. match guard ==");
    let num = Some(4);
    match num {
        Some(n) if n % 2 == 0 => println!("  {n} 是偶数"),
        Some(n) => println!("  {n} 是奇数"),
        None => (),
    }
    let (x, y) = (4, false);
    match x {
        // guard 作用于整个 `|` 组合: (4 | 5 | 6) if y
        #[allow(clippy::manual_range_patterns)] // 故意写 |，演示 guard 作用于整个组合
        4 | 5 | 6 if y => println!("  yes"),
        _ => println!("  no（guard 对 4|5|6 整体生效）"),
    }

    println!("== 10. @ 绑定 ==");
    for id in [5, 12, 99] {
        match id {
            v @ 3..=7 => println!("  id {v} 在 3..=7"),
            10..=12 => println!("  id 在 10..=12 (但拿不到值)"),
            other => println!("  id {other}"),
        }
    }
    // @ 与解构结合
    let msg = Message::Hello { id: 5 };
    if let Message::Hello { id: id_var @ 3..=7 } = msg {
        println!("  Hello id 在范围内: {id_var}");
    }

    println!("== 11. 解构引用 ==");
    let pairs = [(1, 2), (3, 4)];
    let sum: i32 = pairs.iter().map(|&(a, b)| a + b).sum(); // &(a,b) 对 &(i32,i32) 解引用
    println!("  sum = {sum}");
}
