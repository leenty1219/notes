//! # e26 · serde 进阶：flatten 摊平、default 路径、deny_unknown_fields 严格模式
//!
//! 运行：`cargo run -p lab-ext --bin e26_serde_flatten_default`
//!
//! 与 e02_serde_attrs 的区别：e02 已覆盖 rename / alias / skip 等基础属性，这里只聚焦三件事：
//! flatten 的“摊平”形状、default 的两种写法、deny_unknown_fields 的严格报错。
//!
//! 观察什么：
//! - `#[serde(flatten)]` 把内层结构的字段提升到外层 JSON 对象的同一层，Rust 类型仍然是嵌套的；
//! - `#[serde(default)]` 写在字段上时用 `Default::default()`；`default = "路径"` 时调用指定函数；
//! - 缺失字段时，内层结构自己的 default 规则照常生效，flatten 不会改写它；
//! - `deny_unknown_fields` 让拼错的键直接报错。serde 文档说明它与 flatten 不兼容，
//!   所以严格结构 `Config` 里不放 flatten；
//! - `skip_serializing_if` 让 None 在输出中消失，反序列化时仍接受缺失的键。
//!
//! 试着改改：
//! 1. 去掉 `Meta.version` 上的 `default = "default_version"`，再解析缺 `version` 的 JSON，观察 `missing field `version``；
//! 2. 去掉 `Config` 上的 `deny_unknown_fields`，同样输入里的 `prot` 会被静默忽略，对比报错；
//! 3. 去掉 `Doc.note` 上的 `skip_serializing_if`，观察输出里出现 `"note":null`；
//! 4. 把 `#[serde(flatten)] meta` 改成普通字段 `meta: Meta`，观察 JSON 从摊平变成 `"meta":{...}`。

use serde::{Deserialize, Serialize};

fn step(title: &str) {
    println!("\n── {title} ──");
}

fn default_version() -> u32 {
    1
}

fn default_lang() -> String {
    "zh".to_string()
}

fn default_port() -> u16 {
    8080
}

/// 元信息：通过 flatten 摊进 `Doc` 的顶层。
#[derive(Debug, Serialize, Deserialize)]
struct Meta {
    created_by: String,
    /// 缺失时调用 `default_version()`。
    #[serde(default = "default_version")]
    version: u32,
    /// 缺失时用 `Default::default()`，即空 Vec。
    #[serde(default)]
    tags: Vec<String>,
}

/// 外层文档：`meta` 的字段与 `id`、`title` 处于同一层。
#[derive(Debug, Serialize, Deserialize)]
struct Doc {
    id: u64,
    title: String,
    #[serde(flatten)]
    meta: Meta,
    #[serde(default = "default_lang")]
    lang: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    note: Option<String>,
}

/// 严格模式：任何未声明的键都会报错。不能含 flatten 字段。
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    host: String,
    #[serde(default = "default_port")]
    port: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    token: Option<String>,
}

fn main() -> Result<(), serde_json::Error> {
    step("1. flatten：嵌套结构在 JSON 中摊平");
    let doc: Doc = serde_json::from_str(
        r#"{"id":1,"title":"笔记","created_by":"ada","version":3,"tags":["rust"]}"#,
    )?;
    println!("解析: {doc:?}");
    println!(
        "Rust 侧仍是嵌套的: doc.meta.created_by = {}",
        doc.meta.created_by
    );
    println!("再序列化: {}", serde_json::to_string(&doc)?);

    step("2. default：缺失字段的两种写法");
    let mut doc2: Doc = serde_json::from_str(r#"{"id":2,"title":"空","created_by":"bob"}"#)?;
    println!("version 调用 default_version()，tags 用 Default，lang 用 default_lang(): {doc2:?}");

    step("3. 必填字段缺失 → 报错");
    match serde_json::from_str::<Doc>(r#"{"id":3,"title":"无作者"}"#) {
        Ok(v) => println!("居然成功: {v:?}"),
        Err(e) => println!("错误: {e}"),
    }

    step("4. skip_serializing_if：None 不输出，Some 才输出");
    println!("note 为 None: {}", serde_json::to_string(&doc2)?);
    doc2.note = Some("草稿".to_string());
    println!("note 为 Some: {}", serde_json::to_string(&doc2)?);

    step("5. deny_unknown_fields：拼错的键直接报错");
    let ok: Config = serde_json::from_str(r#"{"host":"localhost"}"#)?;
    println!("只给 host，port 用默认值: {ok:?}");
    println!(
        "序列化(token 为 None 被省略): {}",
        serde_json::to_string(&ok)?
    );
    match serde_json::from_str::<Config>(r#"{"host":"localhost","prot":9000}"#) {
        Ok(v) => println!("居然成功: {v:?}"),
        Err(e) => println!("错误: {e}"),
    }

    Ok(())
}
