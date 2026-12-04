//! # e05 · serde_json::Value：不预先定义结构体的“动态 JSON”
//!
//! 运行：`cargo run -p lab-ext --bin e05_serde_json_value`
//!
//! 观察什么：
//! - `Value` 是一个 enum：Null / Bool / Number / String / Array / Object，相当于 Swift 里的 `Any` /
//!   JavaScript 里的 `JSON.parse` 结果；
//! - `json!` 宏像写 JSON 字面量一样构造 Value，还能插入 Rust 变量；
//! - 索引 `v["a"][0]` 找不到时返回 `Null` 而不是 panic；想区分“没有”和“null”用 `get`；
//! - `pointer("/a/0/b")`（JSON Pointer，RFC 6901）一步取深层值；
//! - `from_value` / `to_value` 在 Value 与强类型之间转换；
//! - `Deserializer::into_iter` 能流式解析“一连串拼在一起的 JSON”（NDJSON / 日志）。
//!
//! 试着改改：
//! 1. 把 `v["users"][5]["name"]` 改成 `v["users"][5]["name"].as_str().unwrap()`，
//!    观察 panic：`called `Option::unwrap()` on a `None` value`；
//! 2. 把第 8 步里的 `json!(f64::NAN)` 换成 `json!(f64::INFINITY)`，观察同样是 `null`；
//!    再试 `serde_json::to_string(&f64::NAN)`，它同样输出 `null`（不会报错）；
//! 3. 修改 NDJSON 其中一行为非法 JSON，观察 StreamDeserializer 在哪一项报错、之后能否继续；
//! 4. 在 `from_value::<User>` 的输入里去掉 `age`，观察错误信息里没有行号（Value 没有位置信息）。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

fn step(title: &str) {
    println!("\n── {title} ──");
}

#[derive(Debug, Serialize, Deserialize)]
struct User {
    name: String,
    age: u8,
}

fn main() -> Result<(), serde_json::Error> {
    step("1. json! 宏构造 Value");
    let city = "上海";
    let n = 3;
    let v = json!({
        "city": city,                     // 直接插入变量（需实现 Serialize）
        "visits": n * 2,                  // 也可以是表达式
        "tags": ["a", "b", null],
        "nested": { "ok": true, "ratio": 0.75 },
        "users": [
            { "name": "Ann", "age": 31 },
            { "name": "Bob", "age": 25 }
        ]
    });
    println!("{v}"); // Display 就是紧凑 JSON
    println!("{v:#}"); // {:#} 是美化格式

    step("2. 索引：找不到不会 panic");
    println!("v[\"city\"]               = {}", v["city"]);
    println!("v[\"users\"][1][\"name\"]    = {}", v["users"][1]["name"]);
    println!(
        "v[\"nope\"]               = {}  ← 缺失的键给 Null",
        v["nope"]
    );
    println!(
        "v[\"users\"][5][\"name\"]   = {}  ← 越界也是 Null",
        v["users"][5]["name"]
    );
    // 想区分“没有这个键”和“值是 null”，用 get
    println!("get(\"nope\")             = {:?}", v.get("nope"));
    println!(
        "get(\"tags\").unwrap()[2]  = {:?}",
        v.get("tags").unwrap()[2]
    );

    step("3. 类型判断与转换：as_xxx / is_xxx");
    println!("city.as_str()   = {:?}", v["city"].as_str());
    println!("visits.as_u64() = {:?}", v["visits"].as_u64());
    println!("visits.as_f64() = {:?}", v["visits"].as_f64());
    println!("ratio.as_f64()  = {:?}", v["nested"]["ratio"].as_f64());
    println!(
        "ratio.as_u64()  = {:?}  ← 小数不能当整数",
        v["nested"]["ratio"].as_u64()
    );
    println!("tags[2].is_null()= {}", v["tags"][2].is_null());
    println!(
        "tags 是数组? {}  长度 {}",
        v["tags"].is_array(),
        v["tags"].as_array().map_or(0, Vec::len)
    );

    step("4. JSON Pointer");
    println!("/users/0/name → {:?}", v.pointer("/users/0/name"));
    println!("/nested/ok    → {:?}", v.pointer("/nested/ok"));
    println!("/users/9/name → {:?}", v.pointer("/users/9/name"));

    step("5. 原地修改：IndexMut / pointer_mut / take");
    let mut m = v.clone();
    m["visits"] = json!(100); // 替换已有键
    m["added"] = json!("新键"); // 对 Object 索引赋值会自动插入
    if let Some(age) = m.pointer_mut("/users/0/age") {
        *age = json!(32);
    }
    // 取走一个值并留下 Null（避免 clone）
    let taken = m["tags"].take();
    println!("take 之后 tags = {}，被取走的是 {taken}", m["tags"]);
    // 遍历 Object
    if let Some(obj) = m.as_object() {
        let keys: Vec<&String> = obj.keys().collect();
        println!("顶层键（BTreeMap 默认按字典序）: {keys:?}");
    }

    step("6. 手动逐个构造：Map / Value::from");
    let mut obj = Map::new();
    obj.insert("a".into(), Value::from(1));
    obj.insert("b".into(), Value::from("x"));
    obj.insert("c".into(), Value::from(vec![1, 2, 3]));
    obj.insert("d".into(), Value::Null);
    println!("{}", Value::Object(obj));

    step("7. Value ↔ 强类型：from_value / to_value");
    let user_json = json!({ "name": "Cat", "age": 7 });
    let u: User = serde_json::from_value(user_json)?;
    println!("from_value → {u:?}");
    let back: Value = serde_json::to_value(&u)?;
    println!("to_value   → {back}");
    match serde_json::from_value::<User>(json!({ "name": "NoAge" })) {
        Ok(_) => println!("居然成功"),
        Err(e) => println!("缺字段 → {e}"),
    }
    // 实战：只取一部分强类型化，其余留着动态
    let users: Vec<User> = serde_json::from_value(v["users"].clone())?;
    println!("只把 users 字段强类型化: {users:?}");

    step("8. Value 的数字：整数/浮点保持各自形态");
    println!("json!(1)     → {}", json!(1));
    println!("json!(1.0)   → {}  ← 浮点保留 .0", json!(1.0));
    println!("json!(1u64<<63) → {}", json!(1u64 << 63));
    println!(
        "f64::NAN     → {}  ← NaN/Infinity 在 JSON 里无法表示，变成 null",
        json!(f64::NAN)
    );
    // 顺带：大整数 / 高精度需要 serde_json 的 arbitrary_precision 特性（本仓库未开启）

    step("9. 流式解析：连续拼在一起的 JSON（NDJSON / 日志）");
    let ndjson = r#"{"id":1,"ok":true}
{"id":2,"ok":false}
{"id":3,"ok":true} {"id":4,"ok":true}
"#;
    // into_iter 返回 StreamDeserializer：每次产出一个完整值；空白、换行任意
    let stream = serde_json::Deserializer::from_str(ndjson).into_iter::<Value>();
    for item in stream {
        let item = item?;
        println!("收到 id={} ok={}", item["id"], item["ok"]);
    }

    step("10. 解析失败时：已经读到的部分能用吗？");
    let broken = r#"{"id":1} {"id":2} {oops}"#;
    for item in serde_json::Deserializer::from_str(broken).into_iter::<Value>() {
        match item {
            Ok(v) => println!("OK  {v}"),
            Err(e) => {
                println!("ERR {e}");
                break; // 出错后流状态不可靠，一般直接停止
            }
        }
    }

    step("11. 输出时保持键顺序？默认不（需要 preserve_order 特性）");
    let unordered = json!({"zebra": 1, "apple": 2, "mango": 3});
    println!("{unordered}  ← 键按字典序，不是插入顺序（本仓库未开启 preserve_order）");

    Ok(())
}
