//! # e04 · 手写 Serialize / Deserialize：Visitor 模式
//!
//! 运行：`cargo run -p lab-ext --bin e04_serde_custom`
//!
//! 观察什么：
//! - derive 解决 90% 的问题；剩下 10%（特殊格式、兼容旧数据）要手写 trait；
//! - `Serialize` 很简单：调 serializer 的一个方法即可；
//! - `Deserialize` 要写一个 `Visitor`：serde 把“数据长什么样”交给你的 visitor 决定，
//!   所以同一个类型可以同时接受字符串、数字、对象等多种形态；
//! - 手写类型的错误用 `de::Error::custom` / `invalid_value` 报告，位置信息由 serde_json 补上；
//! - 小技巧：用 `#[serde(from = "...", into = "...")]` 往往比手写 Visitor 更省事。
//!
//! 试着改改：
//! 1. 把 `Rgb` 的 `visit_str` 里的长度检查删掉，输入 `"#fff"`，观察 panic 或错误；
//! 2. 给 `Rgb` 的 Visitor 加一个 `visit_u32`，让 `16711680` 也能解成 `Rgb(255,0,0)`，
//!    同时把 `deserialize_str` 改成 `deserialize_any`（否则 serde_json 只会按字符串解）；
//! 3. 把 `Humanized` 的 `deserialize` 里的 `deserialize_any` 改成 `deserialize_str`，
//!    再喂入数字 `90`，观察 `invalid type: integer`；
//! 4. 去掉 `expecting` 里的描述，观察错误信息里 `expected ...` 变成什么。

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

fn step(title: &str) {
    println!("\n── {title} ──");
}

// ───────────── 1. 颜色：序列化成 "#rrggbb" 字符串 ─────────────

#[derive(Debug, Clone, Copy, PartialEq)]
struct Rgb(u8, u8, u8);

impl Serialize for Rgb {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // 最简单的一类：算出结果，调用对应的 serialize_xxx
        serializer.serialize_str(&format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2))
    }
}

/// Visitor：一个“接收各种形态数据”的回调集合。
/// 我们只实现关心的 visit_str；没实现的（visit_u64 等）默认返回 invalid_type 错误。
struct RgbVisitor;

impl<'de> Visitor<'de> for RgbVisitor {
    type Value = Rgb;

    // 错误信息里的 "expected ..." 就来自这里
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("形如 #rrggbb 的颜色字符串")
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<Rgb, E> {
        let hex = v
            .strip_prefix('#')
            .ok_or_else(|| E::invalid_value(de::Unexpected::Str(v), &self))?;
        if hex.len() != 6 {
            return Err(E::invalid_length(hex.len(), &"6 个十六进制字符"));
        }
        let p = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map_err(E::custom);
        Ok(Rgb(p(0)?, p(2)?, p(4)?))
    }
}

impl<'de> Deserialize<'de> for Rgb {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // deserialize_str 是“提示”：告诉格式“我期待一个字符串”。
        // 自描述格式（JSON）可以忽略提示，非自描述格式（bincode）必须靠它。
        deserializer.deserialize_str(RgbVisitor)
    }
}

// ───────────── 2. 时长：既接受 90 也接受 "1m30s" ─────────────

/// 配置文件里常见的“宽进严出”：输入可以写数字（秒）或写 "1h2m3s"，输出统一数字。
#[derive(Debug, Clone, Copy, PartialEq)]
struct Humanized(u64);

impl Serialize for Humanized {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u64(self.0)
    }
}

struct HumanizedVisitor;

impl<'de> Visitor<'de> for HumanizedVisitor {
    type Value = Humanized;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("非负整数秒，或类似 \"1h2m3s\" 的字符串")
    }

    // JSON 里的 90 是 u64（非负整数）；有符号的 -5 会走 visit_i64
    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Humanized, E> {
        Ok(Humanized(v))
    }

    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Humanized, E> {
        u64::try_from(v)
            .map(Humanized)
            .map_err(|_| E::invalid_value(de::Unexpected::Signed(v), &"非负数"))
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<Humanized, E> {
        let mut total = 0u64;
        let mut num = String::new();
        for ch in v.chars() {
            if ch.is_ascii_digit() {
                num.push(ch);
                continue;
            }
            let unit = match ch {
                'h' => 3600,
                'm' => 60,
                's' => 1,
                _ => return Err(E::invalid_value(de::Unexpected::Char(ch), &self)),
            };
            let n: u64 = num
                .parse()
                .map_err(|_| E::custom(format!("单位 {ch} 前缺少数字")))?;
            total += n * unit;
            num.clear();
        }
        if !num.is_empty() {
            return Err(E::custom(format!("末尾的数字 {num} 缺少单位")));
        }
        Ok(Humanized(total))
    }
}

impl<'de> Deserialize<'de> for Humanized {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        // deserialize_any：让数据自己说它是什么类型，由 visitor 里对应的 visit_* 接
        d.deserialize_any(HumanizedVisitor)
    }
}

// ───────────── 3. 更省事：from / into / try_from ─────────────

/// 线上格式 "x,y"，内存里是结构体。写一个 String ↔ 结构体 的转换，
/// 再用容器属性把 serde 接上，完全不用碰 Visitor。
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
struct Coord {
    x: i32,
    y: i32,
}

impl From<Coord> for String {
    fn from(c: Coord) -> String {
        format!("{},{}", c.x, c.y)
    }
}

impl TryFrom<String> for Coord {
    type Error = String;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        let (a, b) = s.split_once(',').ok_or("缺少逗号")?;
        Ok(Coord {
            x: a.trim().parse().map_err(|e| format!("x 无效: {e}"))?,
            y: b.trim().parse().map_err(|e| format!("y 无效: {e}"))?,
        })
    }
}

// ───────────── 4. 把它们放进一个普通 derive 的结构体 ─────────────

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Job {
    color: Rgb,
    timeout: Humanized,
    origin: Coord,
}

// ───────────── 5. 手写“序列化成 map/seq/struct”：SerializeStruct ─────────────

/// 展示如何手写 Serialize 的“复合形态”：此处把 `Temperature` 序列化为一个带派生字段的对象，
/// 比如 {"celsius":21.5,"fahrenheit":70.7}，反序列化不需要（派生字段只用于输出）。
struct Temperature {
    celsius: f64,
}

impl Serialize for Temperature {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut st = s.serialize_struct("Temperature", 2)?; // 名字、字段数
        st.serialize_field("celsius", &self.celsius)?;
        let f = ((self.celsius * 9.0 / 5.0 + 32.0) * 10.0).round() / 10.0; // 保留一位小数
        st.serialize_field("fahrenheit", &f)?;
        st.end()
    }
}

fn main() -> Result<(), serde_json::Error> {
    step("1. Rgb：序列化成 #rrggbb");
    let c = Rgb(255, 128, 0);
    let s = serde_json::to_string(&c)?;
    println!("{c:?} → {s}");
    let back: Rgb = serde_json::from_str(&s)?;
    println!("解析回来: {back:?}，相等: {}", back == c);

    step("2. Rgb 的各种坏输入");
    for bad in [r##""ff0000""##, r##""#ff00""##, r##""#gg0000""##, "255"] {
        match serde_json::from_str::<Rgb>(bad) {
            Ok(v) => println!("{bad:<12} → 居然成功 {v:?}"),
            Err(e) => println!("{bad:<12} → {e}"),
        }
    }

    step("3. Humanized：数字和字符串都接受");
    for ok in ["90", r#""1m30s""#, r#""2h""#, r#""1h1m1s""#] {
        let h: Humanized = serde_json::from_str(ok)?;
        println!("{ok:<10} → {} 秒", h.0);
    }
    for bad in ["-5", r#""5x""#, r#""12""#, "1.5", "true"] {
        match serde_json::from_str::<Humanized>(bad) {
            Ok(v) => println!("{bad:<8} → 居然成功 {v:?}"),
            Err(e) => println!("{bad:<8} → {e}"),
        }
    }

    step("4. 容器属性 try_from / into：不写 Visitor 也能自定义格式");
    let c = Coord { x: 3, y: -4 };
    println!("{c:?} → {}", serde_json::to_string(&c)?);
    let back: Coord = serde_json::from_str(r#""10, 20""#)?;
    println!("\"10, 20\" → {back:?}");
    match serde_json::from_str::<Coord>(r#""10;20""#) {
        Ok(v) => println!("居然成功 {v:?}"),
        Err(e) => println!("\"10;20\" → {e}"),
    }

    step("5. 嵌进普通 derive 结构体里照常工作");
    let job: Job = serde_json::from_str(r##"{"color":"#00ff7f","timeout":"1m","origin":"1,2"}"##)?;
    println!("{job:?}");
    println!("{}", serde_json::to_string_pretty(&job)?);

    step("6. 手写 SerializeStruct：带派生字段的输出");
    println!("{}", serde_json::to_string(&Temperature { celsius: 21.5 })?);

    Ok(())
}
