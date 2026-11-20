//! # e01 · serde + serde_json 入门：derive、序列化、反序列化、往返
//!
//! 运行：`cargo run -p lab-ext --bin e01_serde_basics`
//!
//! 观察什么：
//! - 同一个 struct 加上 `#[derive(Serialize, Deserialize)]` 后，就能和 JSON 互转；
//! - `to_string` 是紧凑格式，`to_string_pretty` 是缩进格式；
//! - `Option<T>` ↔ `null`，`Vec<T>` ↔ 数组，`HashMap<String, T>` ↔ 对象，
//!   元组 ↔ 数组，newtype 结构体 ↔ 内部值本身；
//! - 反序列化失败时，错误信息会带上行号和列号。
//!
//! 试着改改：
//! 1. 把 `Person` 的 `age: u8` 改成 `age: u32`，再看第 7 步“数值溢出”那条，
//!    观察它从“失败”变成“成功”；
//! 2. 删掉 `#[derive(Deserialize)]` 再编译，观察 E0277
//!    （`the trait bound ... Deserialize<'de> is not satisfied`）；
//! 3. 给 `Person` 加一个 `email: String` 字段但不改 JSON，观察 `missing field `email``；
//! 4. 把 `BTreeMap` 换成 `HashMap`，多跑几次，观察键的顺序是否稳定
//!    （JSON 对象在规范里无序，但 HashMap 每次运行顺序都可能不同）。

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 最普通的结构体：字段名就是 JSON 的键名。
#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Person {
    name: String,
    age: u8,
    // Option<T>：None ↔ null；反序列化时键缺失也会得到 None（这是 Option 的特例）
    nickname: Option<String>,
    // Vec<T> ↔ JSON 数组
    langs: Vec<String>,
    // BTreeMap<String, T> ↔ JSON 对象（BTreeMap 有序，输出稳定，适合做 demo）
    scores: BTreeMap<String, f64>,
}

/// 元组结构体（多字段）↔ JSON 数组。
#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Point(i32, i32);

/// newtype（单字段元组结构体）↔ 直接序列化成内部值，没有额外包装。
/// 这和 Swift 里 `struct UserId { let raw: Int }` 配合 Codable 自动解成裸数字不同：
/// serde 的 newtype 是“透明”的。
#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct UserId(u64);

/// 单元结构体 ↔ null。
#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Marker;

fn step(title: &str) {
    println!("\n── {title} ──");
}

fn main() -> Result<(), serde_json::Error> {
    step("1. 序列化：Rust 值 → JSON 字符串");
    let mut scores = BTreeMap::new();
    scores.insert("rust".to_string(), 9.5);
    scores.insert("swift".to_string(), 8.0);
    let p = Person {
        name: "小明".into(),
        age: 30,
        nickname: None,
        langs: vec!["Swift".into(), "ObjC".into(), "Rust".into()],
        scores,
    };

    // to_string：紧凑，没有多余空白，适合网络传输
    let compact = serde_json::to_string(&p)?;
    println!("紧凑: {compact}");
    // 注意：中文不会被转义成 \uXXXX，serde_json 直接输出 UTF-8

    // to_string_pretty：缩进 2 空格，适合人读、写配置
    let pretty = serde_json::to_string_pretty(&p)?;
    println!("美化:\n{pretty}");

    step("2. 反序列化：JSON 字符串 → Rust 值");
    // 注意类型标注：from_str::<T> 靠 T 的 Deserialize 实现来解析
    let back: Person = serde_json::from_str(&compact)?;
    println!("解析回来: {back:?}");
    println!("往返后与原值相等? {}", back == p);

    step("3. 容器类型的 JSON 形态");
    println!(
        "元组结构体 Point(3, 4) → {}",
        serde_json::to_string(&Point(3, 4))?
    );
    println!(
        "newtype UserId(42)   → {}",
        serde_json::to_string(&UserId(42))?
    );
    println!("单元结构体 Marker    → {}", serde_json::to_string(&Marker)?);
    println!(
        "元组 (1, \"a\", true)  → {}",
        serde_json::to_string(&(1, "a", true))?
    );
    println!(
        "Option<i32> Some(5)  → {}",
        serde_json::to_string(&Some(5))?
    );
    println!(
        "Option<i32> None     → {}",
        serde_json::to_string(&None::<i32>)?
    );
    println!(
        "[u8; 3]              → {}",
        serde_json::to_string(&[1u8, 2, 3])?
    );
    println!(
        "char / bool / f64    → {} {} {}",
        serde_json::to_string(&'x')?,
        serde_json::to_string(&true)?,
        serde_json::to_string(&1.5f64)?
    );

    step("4. 反序列化时可以靠类型推导，不必写 ::<T>");
    let pt: Point = serde_json::from_str("[7, 8]")?;
    let id: UserId = serde_json::from_str("1001")?;
    let list: Vec<u32> = serde_json::from_str("[1, 2, 3]")?;
    println!("{pt:?} {id:?} {list:?}");

    step("5. 从 &[u8]、从 Reader 解析");
    // from_slice：网络收到的 bytes 直接解，不必先转 String
    let from_bytes: Point = serde_json::from_slice(b"[1,2]")?;
    println!("from_slice: {from_bytes:?}");
    // from_reader：任何实现了 std::io::Read 的东西（文件、TcpStream、&[u8]）
    let cursor = std::io::Cursor::new(br#"{"x":1}"#.to_vec());
    let m: BTreeMap<String, i32> = serde_json::from_reader(cursor)?;
    println!("from_reader: {m:?}");

    step("6. 写到 Writer：to_writer / to_vec");
    let mut buf: Vec<u8> = Vec::new();
    serde_json::to_writer(&mut buf, &Point(1, 2))?; // 写进任何 io::Write
    println!(
        "to_writer 写入的字节: {:?} → {}",
        buf,
        String::from_utf8_lossy(&buf)
    );
    let v = serde_json::to_vec(&UserId(9))?; // 直接得到 Vec<u8>
    println!("to_vec: {v:?}");

    step("7. 失败长什么样（错误信息自带行列号）");
    let bad_cases: [(&str, &str); 4] = [
        (
            "类型不对",
            r#"{"name":"A","age":"三十","nickname":null,"langs":[],"scores":{}}"#,
        ),
        (
            "数值溢出 u8",
            r#"{"name":"A","age":300,"nickname":null,"langs":[],"scores":{}}"#,
        ),
        ("缺字段", r#"{"name":"A"}"#),
        ("JSON 本身有语法错", r#"{"name": "A", }"#),
    ];
    for (why, text) in bad_cases {
        match serde_json::from_str::<Person>(text) {
            Ok(_) => println!("[{why}] 居然成功了？"),
            Err(e) => {
                // e.classify() 区分 语法错 / 数据错 / EOF / IO
                println!(
                    "[{why}] {e}  (分类: {:?}, 行{} 列{})",
                    e.classify(),
                    e.line(),
                    e.column()
                );
            }
        }
    }

    step("8. 多余的键默认被忽略（宽容）");
    #[derive(Debug, Deserialize)]
    struct Tiny {
        x: i32,
    }
    // JSON 里有 y，但 Tiny 没有这个字段：默认悄悄丢掉
    let loose: Tiny = serde_json::from_str(r#"{"x": 1, "y": 2}"#)?;
    println!("{loose:?}  (y 被忽略了，x = {})", loose.x);
    // 想要严格模式？看 e02_serde_attrs 里的 deny_unknown_fields

    Ok(())
}
