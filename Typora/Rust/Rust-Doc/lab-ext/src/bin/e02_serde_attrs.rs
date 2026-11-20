//! # e02 · serde 属性大全：rename / default / skip / flatten / with …
//!
//! 运行：`cargo run -p lab-ext --bin e02_serde_attrs`
//!
//! 观察什么：
//! - Rust 用 snake_case，后端 JSON 用 camelCase，靠 `rename_all` 一行桥接；
//! - 缺字段时 `default` 补默认值；`skip_serializing_if` 让 None 不出现在输出里；
//! - `flatten` 把嵌套结构“摊平”，也能用 `HashMap` 兜住所有未知字段；
//! - `deny_unknown_fields` 把宽容模式变成严格模式；
//! - `serialize_with` / `deserialize_with` / `with` 是局部定制的最小入口。
//!
//! 试着改改：
//! 1. 删掉 `Settings` 上的 `#[serde(default)]`，再解析 `{}`，观察 `missing field `theme``；
//! 2. 在 `Strict` 的 JSON 里多加一个键，观察 `unknown field `...`, expected one of ...`；
//! 3. 给 `Listing` 的 `extra`（flatten 的 map）所在结构加上 `#[serde(deny_unknown_fields)]`，
//!    观察多出来的键不再被 `extra` 兜住，而是直接报 `unknown field`
//!    （官方文档说 flatten 与 deny_unknown_fields 不兼容，别在生产里这样用）；
//! 4. 把 `skip_serializing_if = "Option::is_none"` 删掉，对比输出里多出的 `"note":null`。

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn step(title: &str) {
    println!("\n── {title} ──");
}

// ───────────────────────── 1. rename / rename_all / alias ─────────────────────────

/// `rename_all = "camelCase"`：所有字段统一换名。
/// 可选值：lowercase / UPPERCASE / PascalCase / camelCase / snake_case /
/// SCREAMING_SNAKE_CASE / kebab-case / SCREAMING-KEBAB-CASE。
/// 还能分开写：`rename_all(serialize = "...", deserialize = "...")`。
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApiUser {
    user_id: u64,         // ↔ "userId"
    display_name: String, // ↔ "displayName"
    #[serde(rename = "type")] // Rust 关键字 type 不能当字段名，用 rename 绕开
    kind: String,
    #[serde(alias = "mail", alias = "e_mail")] // 反序列化时接受旧名字；序列化仍用 email
    email: String,
}

// ───────────────────────── 2. default / skip ─────────────────────────

fn default_theme() -> String {
    "light".to_string()
}

/// 容器级 `#[serde(default)]`：缺失的字段用 `Settings::default()` 里对应的值。
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    theme: String,
    font_size: u32,
    // 字段级 default = "路径"：调用该函数产生默认值
    #[serde(default = "default_theme")]
    fallback_theme: String,
    // skip：既不序列化，也不反序列化（反序列化时用 Default::default()）
    #[serde(skip)]
    runtime_cache: Vec<u8>,
    // skip_serializing_if：条件满足时序列化阶段跳过键
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tags: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            font_size: 14,
            fallback_theme: default_theme(),
            runtime_cache: vec![],
            note: None,
            tags: vec![],
        }
    }
}

// ───────────────────────── 3. flatten ─────────────────────────

/// 公共的分页信息，想摊平进各种响应里。
#[derive(Debug, Serialize, Deserialize)]
struct Page {
    page: u32,
    per_page: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct Listing {
    title: String,
    // flatten：Page 的字段直接出现在 Listing 同一层，而不是 "pagination": {...}
    #[serde(flatten)]
    pagination: Page,
    // 再来一个 flatten 的 map：兜住所有没被认领的键（“其余字段”）
    #[serde(flatten)]
    extra: BTreeMap<String, serde_json::Value>,
}

// ───────────────────────── 4. deny_unknown_fields ─────────────────────────

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Strict {
    host: String,
    port: u16,
}

// ───────────────────────── 5. 局部定制：with / serialize_with ─────────────────────────

/// 一个自定义“序列化模块”：把 `Vec<u8>` 当作十六进制字符串。
/// `with = "hex_bytes"` 会去找 `hex_bytes::serialize` 和 `hex_bytes::deserialize`。
mod hex_bytes {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(bytes: &[u8], s: S) -> Result<S::Ok, S::Error> {
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        s.serialize_str(&hex)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        let s = String::deserialize(d)?;
        if s.len() % 2 != 0 {
            return Err(D::Error::custom("十六进制串长度必须是偶数"));
        }
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(D::Error::custom))
            .collect()
    }
}

/// 把秒数序列化成 "90s" 这样的字符串：单字段用 serialize_with 就够了。
fn ser_secs<S: serde::Serializer>(secs: &u64, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&format!("{secs}s"))
}

fn de_secs<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
    let s = String::deserialize(d)?;
    s.strip_suffix('s')
        .ok_or_else(|| serde::de::Error::custom(format!("期望以 s 结尾，得到 {s:?}")))?
        .parse()
        .map_err(serde::de::Error::custom)
}

#[derive(Debug, Serialize, Deserialize)]
struct Packet {
    #[serde(with = "hex_bytes")]
    payload: Vec<u8>,
    #[serde(serialize_with = "ser_secs", deserialize_with = "de_secs")]
    ttl: u64,
}

// ───────────────────────── 6. 泛型字段与 bound / 借用 ─────────────────────────

/// 反序列化时借用输入，零拷贝：字段是 &str 时需要 'a 与输入同寿命。
/// 注意：带转义（如 \n 或 \"）的字符串无法借用，会报错；这时用 Cow<str>。
#[derive(Debug, Deserialize)]
struct Borrowed<'a> {
    name: &'a str,
}

#[derive(Debug, Deserialize)]
struct MaybeBorrowed<'a> {
    // borrow 属性让 Cow 尽量借用，必要时才分配
    #[serde(borrow)]
    name: std::borrow::Cow<'a, str>,
}

fn main() -> Result<(), serde_json::Error> {
    step("1. rename_all / rename / alias");
    let user: ApiUser = serde_json::from_str(
        r#"{"userId": 7, "displayName": "Ada", "type": "admin", "mail": "ada@example.com"}"#,
    )?;
    println!("解析: {user:?}  (注意 mail 被 alias 接住)");
    println!("再序列化: {}", serde_json::to_string(&user)?);

    step("2. default / skip / skip_serializing_if");
    let s: Settings = serde_json::from_str("{}")?;
    println!("空对象 → {s:?}");
    let s2: Settings =
        serde_json::from_str(r#"{"theme":"solarized","tags":["a"],"runtime_cache":[1,2,3]}"#)?;
    println!("部分字段 → {s2:?}  (runtime_cache 被 skip，不会读)");
    println!("序列化(None/空 Vec 被省略): {}", serde_json::to_string(&s)?);
    println!(
        "序列化(有值): {}",
        serde_json::to_string(&Settings {
            note: Some("hi".into()),
            ..s2
        })?
    );

    step("3. flatten：摊平嵌套、兜住其余字段");
    let l: Listing =
        serde_json::from_str(r#"{"title":"书单","page":2,"per_page":20,"total":99,"sort":"asc"}"#)?;
    println!("解析: {l:?}");
    println!("再序列化: {}", serde_json::to_string(&l)?);

    step("4. deny_unknown_fields：严格模式");
    let ok = serde_json::from_str::<Strict>(r#"{"host":"h","port":80}"#)?;
    println!("正常: {ok:?}  (host={}, port={})", ok.host, ok.port);
    match serde_json::from_str::<Strict>(r#"{"host":"h","port":80,"prot":81}"#) {
        Ok(v) => println!("居然成功: {v:?}"),
        Err(e) => println!("多了一个键(拼写错误): {e}"),
    }

    step("5. with / serialize_with：局部定制");
    let pkt = Packet {
        payload: vec![0xde, 0xad, 0xbe, 0xef],
        ttl: 90,
    };
    let text = serde_json::to_string(&pkt)?;
    println!("序列化: {text}");
    let back: Packet = serde_json::from_str(&text)?;
    println!("反序列化: {back:?}");
    match serde_json::from_str::<Packet>(r#"{"payload":"abc","ttl":"1s"}"#) {
        Ok(_) => println!("居然成功"),
        Err(e) => println!("奇数长度十六进制: {e}"),
    }
    match serde_json::from_str::<Packet>(r#"{"payload":"ab","ttl":"1m"}"#) {
        Ok(_) => println!("居然成功"),
        Err(e) => println!("单位不对: {e}"),
    }

    step("6. 借用输入（零拷贝）");
    let input = String::from(r#"{"name":"plain"}"#);
    let b: Borrowed = serde_json::from_str(&input)?; // name 直接指向 input 内部
    println!(
        "借用成功: {b:?}  (name={:?}，input 必须比 b 活得久)",
        b.name
    );
    let escaped = r#"{"name":"a\nb"}"#; // 含转义，必须分配新字符串
    match serde_json::from_str::<Borrowed>(escaped) {
        Ok(v) => println!("居然成功: {v:?}"),
        Err(e) => println!("&str 遇到转义: {e}"),
    }
    let cow: MaybeBorrowed = serde_json::from_str(escaped)?;
    println!(
        "Cow 遇到转义自动分配: {:?} (是 Owned: {})",
        cow.name,
        matches!(cow.name, std::borrow::Cow::Owned(_))
    );

    Ok(())
}
