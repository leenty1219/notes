//! # e03 · serde 枚举的四种 JSON 表示 + 动态 Value
//!
//! 运行：`cargo run -p lab-ext --bin e03_serde_enums`
//!
//! 观察什么：
//! - 同一个 Rust enum，用不同的 `#[serde(tag/content/untagged)]` 会得到四种不同的 JSON 形状：
//!   外部标签（默认）、内部标签、相邻标签、无标签；
//! - 内部标签 `tag = "type"` 是后端接口最常见的“多态消息”写法；
//! - `untagged` 靠“逐个尝试”匹配，成功的是第一个能解的变体，错误信息很笼统；
//! - `#[serde(other)]` 让未知的标签落入兜底变体，而不是整个解析失败；
//! - 纯字符串枚举（所有变体都是单元变体）最简洁：`"red"`。
//!
//! 试着改改：
//! 1. 把 `InternallyTagged` 上的 `tag = "type"` 删掉，对比外部标签的形状；
//! 2. 在 `Event::Click` 里加一个名为 `r#type` 的字段，观察编译期错误
//!    `variant field name `type` conflicts with internal tag`；
//! 3. 给 `InternallyTagged` 加一个元组变体 `Tuple(i32, i32)`，观察编译期错误
//!    `#[serde(tag = "...")] cannot be used with tuple variants`；
//! 4. 调换 `Untagged` 里 `Int(i64)` 和 `Float(f64)` 的顺序，输入 `1` 得到哪个变体？
//!    给 `Level` 去掉 `#[serde(other)]` 那个变体，输入未知字符串，观察 `unknown variant`。

use serde::{Deserialize, Serialize};

fn step(title: &str) {
    println!("\n── {title} ──");
}

// 同一组数据，四种打标签方式，方便并排对比。

/// 【1】外部标签（默认）：{"Circle":{"radius":1.0}}
#[derive(Debug, Serialize, Deserialize, PartialEq)]
enum ExternallyTagged {
    Unit,              // → "Unit"
    Newtype(i32),      // → {"Newtype":5}
    Tuple(i32, i32),   // → {"Tuple":[1,2]}
    Struct { x: i32 }, // → {"Struct":{"x":1}}
}

/// 【2】内部标签：标签放进对象里 {"type":"Circle","radius":1.0}
/// 限制：不能用于元组变体；newtype 变体里的类型必须序列化成对象/map。
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
enum InternallyTagged {
    Unit,
    Newtype(Inner), // Inner 是 struct，所以可以
    Struct { x: i32 },
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Inner {
    v: i32,
}

/// 【3】相邻标签：{"t":"Struct","c":{"x":1}}，标签和内容并列。
/// 对元组变体也适用，所以通用性最好。
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t", content = "c")]
enum AdjacentlyTagged {
    Unit,
    Tuple(i32, i32),
    Struct { x: i32 },
}

/// 【4】无标签：完全看内容的形状，按声明顺序尝试，第一个成功的赢。
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
enum Untagged {
    Int(i64),
    Float(f64),
    Text(String),
    List(Vec<i64>),
}

// ───────────── 实战：消息协议 ─────────────

/// 常见的“事件”协议：type 字段区分类型，字段 snake_case，变体名 snake_case。
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Event {
    Click {
        x: i32,
        y: i32,
    },
    KeyPress {
        key: String,
    },
    #[serde(rename = "scroll")] // 单个变体也可以单独改名
    Scroll {
        delta: f32,
    },
}

/// 字符串枚举 + 兜底：服务端以后新增了等级，旧客户端也不至于整体解析失败。
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Level {
    Low,
    High,
    #[serde(other)] // 只能放在“单元变体”上，且必须是最后一个
    Unknown,
}

/// 枚举的 u8/整数表示：serde 默认用名字，要数字得手写或用 serde_repr（第三方）。
/// 这里展示如何用 TryFrom + 容器属性 `try_from` / `into` 达成。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(try_from = "u8", into = "u8")]
enum Status {
    Idle = 0,
    Running = 1,
    Done = 2,
}

impl From<Status> for u8 {
    fn from(s: Status) -> u8 {
        s as u8
    }
}

impl TryFrom<u8> for Status {
    type Error = String; // 错误类型只需 Display，serde 会把它变成 custom 错误
    fn try_from(v: u8) -> Result<Self, Self::Error> {
        match v {
            0 => Ok(Status::Idle),
            1 => Ok(Status::Running),
            2 => Ok(Status::Done),
            other => Err(format!("非法状态码 {other}")),
        }
    }
}

fn show<T: Serialize>(label: &str, v: &T) {
    println!("{label:<28} → {}", serde_json::to_string(v).unwrap());
}

fn main() -> Result<(), serde_json::Error> {
    step("1. 外部标签（默认）");
    show("Unit", &ExternallyTagged::Unit);
    show("Newtype(5)", &ExternallyTagged::Newtype(5));
    show("Tuple(1,2)", &ExternallyTagged::Tuple(1, 2));
    show("Struct{x:1}", &ExternallyTagged::Struct { x: 1 });
    let back: ExternallyTagged = serde_json::from_str(r#"{"Tuple":[3,4]}"#)?;
    println!("反序列化 {{\"Tuple\":[3,4]}} → {back:?}");

    step("2. 内部标签 tag = \"type\"");
    show("Unit", &InternallyTagged::Unit);
    show(
        "Newtype(Inner{v:5})",
        &InternallyTagged::Newtype(Inner { v: 5 }),
    );
    show("Struct{x:1}", &InternallyTagged::Struct { x: 1 });
    let back: InternallyTagged = serde_json::from_str(r#"{"type":"Struct","x":9}"#)?;
    println!("反序列化 → {back:?}");
    // 标签可以出现在对象的任何位置吗？可以，serde 会先缓存整个对象再找标签
    let back: InternallyTagged = serde_json::from_str(r#"{"x":9,"type":"Struct"}"#)?;
    println!("标签放后面也行 → {back:?}");

    step("3. 相邻标签 tag + content");
    show("Unit", &AdjacentlyTagged::Unit);
    show("Tuple(1,2)", &AdjacentlyTagged::Tuple(1, 2));
    show("Struct{x:1}", &AdjacentlyTagged::Struct { x: 1 });

    step("4. 无标签 untagged（按声明顺序尝试）");
    for text in ["1", "1.5", "\"hi\"", "[1,2,3]", "true"] {
        match serde_json::from_str::<Untagged>(text) {
            Ok(v) => println!("{text:<8} → {v:?}"),
            // untagged 的错误信息是统一的、不指出具体哪个变体失败：调试痛点
            Err(e) => println!("{text:<8} → 失败: {e}"),
        }
    }

    step("5. 实战：Event 协议");
    let json = r#"[
        {"type":"click","x":10,"y":20},
        {"type":"key_press","key":"Enter"},
        {"type":"scroll","delta":-2.5}
    ]"#;
    let events: Vec<Event> = serde_json::from_str(json)?;
    for e in &events {
        println!("{e:?}");
    }
    match serde_json::from_str::<Event>(r#"{"type":"hover","x":1}"#) {
        Ok(_) => println!("居然成功"),
        Err(e) => println!("未知类型: {e}"),
    }

    step("6. #[serde(other)] 兜底");
    let levels: Vec<Level> = serde_json::from_str(r#"["low","high","critical"]"#)?;
    println!("{levels:?}  (\"critical\" 落进了 Unknown)");

    step("7. 整数表示的枚举 (try_from / into)");
    show("Status::Running", &Status::Running);
    let s: Status = serde_json::from_str("2")?;
    println!("2 → {s:?}");
    match serde_json::from_str::<Status>("9") {
        Ok(_) => println!("居然成功"),
        Err(e) => println!("9 → {e}"),
    }

    Ok(())
}
