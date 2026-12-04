//! # c19_modern_patterns：`matches!`、`let else`、`if let` 链、常量模式、`#[non_exhaustive]`
//!
//! 运行：`cargo run -p lab --bin c19_modern_patterns`
//!
//! 观察：
//! - `matches!(expr, pat if guard)` 返回 bool，省掉一个 match。
//! - `let ... else` 做"早退"：保持主路径不缩进。
//! - `if let ... && cond && let ...` 的 let 链（edition 2024 + Rust 1.88 起稳定）。
//! - 常量/关联常量作模式；`Some(1 | 2)` 嵌套 `|`；`Self::` 变体。
//! - 整数范围的穷尽性：u8 的 0..=255 全覆盖则不需要 `_`。
//! - `#[non_exhaustive]` 的含义（同 crate 内无影响，跨 crate 才强制 `_`）。
//!
//! 试着改改：
//! 1. 把 `match b { 0..=127 => .., 128..=255 => .. }` 的 `128..=255` 改成 `128..=254`：E0004，编译器会指出 `u8::MAX` 未覆盖。
//! 2. 把 let 链里的 `&&` 换成 `||`：错误（let 链只支持 &&）。
//! 3. 把 `const LIMIT` 改成 `static LIMIT`，用在模式里：E0530（静态变量不能用于模式）。

use std::collections::HashMap;

const LIMIT: i32 = 100;

struct Config {
    port: u16,
}
impl Config {
    const DEFAULT_PORT: u16 = 8080;
}

#[derive(Debug)]
enum Cmd {
    Go(u8),
    Stop,
    Say(String),
}
impl Cmd {
    fn name(&self) -> &'static str {
        match self {
            Self::Go(_) => "go", // Self:: 可替代 Cmd::
            Self::Stop => "stop",
            Self::Say(_) => "say",
        }
    }
}

// 生产库里常见：把公共 enum 标成 non_exhaustive，将来加变体不算破坏性变更
#[allow(dead_code)]
#[non_exhaustive]
#[derive(Debug)]
pub enum ErrorKind {
    NotFound,
    PermissionDenied,
}

fn parse_kv(line: &str) -> Option<(&str, i32)> {
    // let else：失败直接 return，主路径不嵌套
    // 注意：clippy 会建议用 `?`；这里为了演示 let else 的形状而保留，下一句才是它真正擅长的场景
    #[allow(clippy::question_mark)]
    let Some((k, v)) = line.split_once('=') else {
        return None;
    };
    let Ok(v) = v.trim().parse::<i32>() else {
        return None;
    };
    Some((k.trim(), v))
}

fn main() {
    println!("== 1. matches! ==");
    let c = Cmd::Go(3);
    println!("  是 Go? {}", matches!(c, Cmd::Go(_)));
    println!("  是 Go 且 >2? {}", matches!(c, Cmd::Go(n) if n > 2));
    let v = [Some(1), None, Some(3)];
    println!(
        "  值大于 1 的 Some 个数: {}",
        v.iter().filter(|x| matches!(x, Some(n) if *n > 1)).count()
    );
    println!("  name = {}", c.name());

    println!("== 2. let else ==");
    for line in ["a = 1", "b=oops", "nonsense"] {
        match parse_kv(line) {
            Some((k, v)) => println!("  {k} => {v}"),
            None => println!("  {line:?} 无效"),
        }
    }

    println!("== 3. if let 链 (edition 2024) ==");
    let mut m = HashMap::new();
    m.insert("age", "42");
    // 同一个 if 里串 let 与布尔条件，不用层层嵌套
    if let Some(s) = m.get("age")
        && let Ok(n) = s.parse::<u32>()
        && n >= 18
    {
        println!("  成年: {n}");
    } else {
        println!("  条件不满足");
    }
    // while 也支持链
    let mut stack = vec![1, 2, 3, 100, 4];
    while let Some(top) = stack.pop()
        && top < LIMIT
    {
        print!("  弹出 {top}");
    }
    println!(" （遇到 >=100 的就停了，剩下 {stack:?}）");

    println!("== 4. 常量模式 ==");
    for n in [100, 5] {
        match n {
            LIMIT => println!("  {n} 正好是上限"),
            _ => println!("  {n} 不是"),
        }
    }
    let cfg = Config { port: 8080 };
    match cfg.port {
        Config::DEFAULT_PORT => println!("  默认端口"),
        p => println!("  自定义端口 {p}"),
    }

    println!("== 5. 嵌套 | ==");
    for o in [Some(1), Some(2), Some(9), None] {
        match o {
            Some(1 | 2) => println!("  {o:?}: 一或二"),
            Some(n) => println!("  Some({n})"),
            None => println!("  None"),
        }
    }

    println!("== 6. 嵌套 Option<Result> ==");
    let items: [Option<Result<i32, String>>; 3] = [Some(Ok(1)), Some(Err("bad".into())), None];
    for it in &items {
        match it {
            Some(Ok(n)) => println!("  值 {n}"),
            Some(Err(e)) => println!("  错误 {e}"),
            None => println!("  无"),
        }
    }
    // 翻转 Option<Result> <-> Result<Option>
    let flipped: Result<Option<i32>, String> = items[0].clone().transpose();
    println!("  transpose: {flipped:?}");

    println!("== 7. 整数穷尽性 ==");
    for b in [0u8, 127, 128, 255] {
        let kind = match b {
            0..=127 => "ASCII",
            128..=255 => "高位", // 全覆盖，不需要 _
        };
        println!("  {b}: {kind}");
    }
    let sign = |n: i32| match n {
        i32::MIN..=-1 => "负",
        0 => "零",
        1..=i32::MAX => "正",
    };
    println!("  {} {} {}", sign(-5), sign(0), sign(7));

    println!("== 8. non_exhaustive ==");
    let e = ErrorKind::NotFound;
    // 同一个 crate 内，non_exhaustive 不强制 `_`；在别的 crate 里则必须写通配分支
    match e {
        ErrorKind::NotFound => println!("  NotFound"),
        ErrorKind::PermissionDenied => println!("  Denied"),
    }

    println!("== 9. 其它 ==");
    let c = Cmd::Say("hi".into());
    if let Cmd::Say(ref text) = c {
        println!("  say {text}");
    }
    println!("  stop? {}", matches!(Cmd::Stop, Cmd::Stop));
}
