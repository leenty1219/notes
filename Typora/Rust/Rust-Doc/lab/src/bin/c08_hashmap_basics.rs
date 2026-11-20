//! # c08_hashmap_basics —— HashMap<K, V> 入门:创建、访问、所有权、更新、遍历顺序、哈希函数
//!
//! 运行:`cargo run -p lab --bin c08_hashmap_basics`(多运行几次,看遍历顺序是否变化)
//!
//! 对应官方:ch08-03 Storing Keys with Associated Values in Hash Maps。
//! 对应文档:docs/ch08-collections.md 的「HashMap」一节。
//!
//! ## 观察什么
//! - 同样内容的两个 HashMap,遍历顺序可能不同(每个 map 的 `RandomState` 种子不同)。
//! - `insert` 对已存在的 key 返回 `Some(旧值)`;`entry().or_insert()` 不覆盖。
//! - 插入 `String` 键值后,原变量被 move;插入引用则要求被引用者活得更久。
//! - 换成自定义 Hasher(FNV)后,顺序在不同运行之间是**确定**的。
//!
//! ## 试着改改
//! 1. 在 `step_ownership` 里 `map.insert(key, value);` 之后再用 `key`,看 **E0382**。
//! 2. 取消 `step_ownership` 里"引用做值"的注释,让被引用的 String 先 drop,看 **E0597**。
//! 3. 把 `HashMap<&str, i32>` 的 `map["missing"]` 取不存在的键,运行时 panic(HashMap 的 Index 没有 get 的宽容)。
//! 4. 给 `f64` 做键:`HashMap<f64, i32>`,编译器报 **E0599**(`insert` 方法存在,但 trait 约束 `f64: Eq` / `f64: Hash` 不满足;f64 没实现它们,因为 NaN != NaN)。

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

fn main() {
    step_create();
    step_access();
    step_ownership();
    step_update();
    step_iterate_order();
    step_more_methods();
    step_hasher();
}

fn step_create() {
    println!("【步骤 1】创建");
    // 1. new + insert(类型由后续 insert 推断)
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    println!("  new+insert        : len={}", scores.len());

    // 2. From<[(K, V); N]>(Rust 1.56+),最简洁的字面量写法
    let m2 = HashMap::from([("a", 1), ("b", 2), ("c", 3)]);
    println!("  HashMap::from     : len={}", m2.len());

    // 3. 两个 Vec zip 后 collect —— 书里的写法
    let teams = vec![String::from("Blue"), String::from("Yellow")];
    let initial = vec![10, 50];
    let m3: HashMap<_, _> = teams.into_iter().zip(initial).collect();
    println!("  zip+collect       : {}", sorted_debug(&m3));

    // 4. 从任意 (K,V) 迭代器 collect;重复 key 时后者覆盖前者
    let m4: HashMap<char, usize> = "hello".chars().enumerate().map(|(i, c)| (c, i)).collect();
    println!(
        "  重复 key 后者覆盖  : {}  <- 'l' 对应最后一次出现的下标 3",
        sorted_debug(&m4)
    );

    // 5. with_capacity:预知大小时避免多次 rehash
    let m5: HashMap<i32, i32> = HashMap::with_capacity(100);
    println!(
        "  with_capacity(100): len={} cap>=100? {}",
        m5.len(),
        m5.capacity() >= 100
    );
}

fn step_access() {
    println!("【步骤 2】访问");
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    // get 返回 Option<&V>:参数是 &Q,String 键可以直接用 &str 查(Borrow trait)
    let blue = scores.get("Blue");
    println!("  get(\"Blue\")        = {blue:?}");
    let blue_score: i32 = scores.get("Blue").copied().unwrap_or(0); // copied():&i32 -> i32
    println!("  copied().unwrap_or  = {blue_score}");
    println!("  get(\"Red\")         = {:?}", scores.get("Red"));
    println!(
        "  get(\"Red\").unwrap_or(&0) = {}",
        scores.get("Red").unwrap_or(&0)
    );
    println!("  contains_key(\"Blue\") = {}", scores.contains_key("Blue"));
    println!(
        "  scores[\"Blue\"]      = {}(索引语法,键不存在会 panic)",
        scores["Blue"]
    );
    println!(
        "  get_key_value        = {:?}",
        scores.get_key_value("Yellow")
    );

    // get_mut:拿到可变引用就地改
    if let Some(v) = scores.get_mut("Blue") {
        *v += 5;
    }
    println!("  get_mut 之后         : {}", sorted_debug(&scores));
}

fn step_ownership() {
    println!("【步骤 3】所有权:Copy 类型被拷贝,String 被 move 进 map");
    let field_name = String::from("Favorite color");
    let field_value = String::from("Blue");
    let mut map = HashMap::new();
    map.insert(field_name, field_value);
    // println!("{field_name}"); // E0382:field_name 已经 move 进 map
    println!("  map = {map:?}");

    let n = 5; // i32 是 Copy:插入的是拷贝,n 仍可用
    let mut m2 = HashMap::new();
    m2.insert(n, n * 2);
    println!("  n 仍可用: {n},m2={m2:?}");

    // 想保留原值:插入 clone,或者插入引用(此时引用必须比 map 活得久)
    let owned = String::from("owned");
    let mut m3: HashMap<&str, &String> = HashMap::new();
    m3.insert("key", &owned);
    println!("  插入引用: {m3:?}");
    // 若在 m3 之后才 drop(owned) 以外的作用域结束 => 借用检查器保证 owned 活得比 m3 久
    //
    // let m4: HashMap<&str, &String>;
    // {
    //     let short = String::from("short");
    //     let mut tmp = HashMap::new();
    //     tmp.insert("k", &short);
    //     m4 = tmp;
    // } // E0597: `short` does not live long enough
}

fn step_update() {
    println!("【步骤 4】更新:覆盖 / 不存在才插入 / 基于旧值更新");
    let mut scores = HashMap::new();

    // 覆盖:insert 返回旧值 Option<V>
    println!("  insert(Blue,10)   -> {:?}", scores.insert("Blue", 10));
    println!(
        "  insert(Blue,25)   -> {:?}  <- 返回被覆盖的旧值",
        scores.insert("Blue", 25)
    );

    // 不存在才插入:entry API
    scores.entry("Yellow").or_insert(50);
    scores.entry("Blue").or_insert(50); // Blue 已存在,不覆盖
    println!("  or_insert 之后    : {}", sorted_debug(&scores));

    // or_insert 返回 &mut V,可以直接改:经典的"数单词"
    let text = "hello world wonderful world";
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0); // &mut i32
        *count += 1; // 解引用后修改
    }
    println!("  数单词            : {}", sorted_debug(&map));

    // or_insert_with:默认值构造较贵时用闭包,仅在缺失时才执行
    let mut cache: HashMap<u32, String> = HashMap::new();
    let v = cache.entry(7).or_insert_with(|| {
        println!("    (闭包执行了:缺失才会走到这里)");
        "seven".to_string()
    });
    v.push('!');
    cache
        .entry(7)
        .or_insert_with(|| unreachable!("已存在,不会调用"));
    println!("  or_insert_with    : {cache:?}");

    // and_modify + or_insert:存在就改,不存在就插
    let mut hits: HashMap<&str, u32> = HashMap::new();
    for page in ["home", "about", "home", "home"] {
        hits.entry(page).and_modify(|n| *n += 1).or_insert(1);
    }
    println!("  and_modify+or_insert: {}", sorted_debug(&hits));
}

fn step_iterate_order() {
    println!("【步骤 5】遍历顺序是随机的(这是设计,不是 bug)");
    let a: HashMap<i32, &str> = HashMap::from([(1, "a"), (2, "b"), (3, "c"), (4, "d"), (5, "e")]);
    let b: HashMap<i32, &str> = HashMap::from([(1, "a"), (2, "b"), (3, "c"), (4, "d"), (5, "e")]);
    // 内容完全一样,但两个 map 各自拥有不同的随机种子
    let order_a: Vec<_> = a.keys().collect();
    let order_b: Vec<_> = b.keys().collect();
    println!("  map a 的键顺序: {order_a:?}");
    println!("  map b 的键顺序: {order_b:?}  (与 a 可能不同;每次运行也不同)");
    println!("  a == b ? {}(相等性与顺序无关)", a == b);

    // 需要确定的顺序时:先收集再排序,或者直接用 BTreeMap
    let mut keys: Vec<_> = a.keys().copied().collect();
    keys.sort_unstable();
    println!("  排序后的键   : {keys:?}");
    let mut pairs: Vec<_> = a.iter().collect();
    pairs.sort_by_key(|(k, _)| **k);
    println!("  排序后的键值 : {pairs:?}");
}

fn step_more_methods() {
    println!("【步骤 6】更多方法");
    let mut m: HashMap<&str, i32> = HashMap::from([("a", 1), ("b", 2), ("c", 3), ("d", 4)]);
    println!("  remove(\"a\")        = {:?}", m.remove("a"));
    println!("  remove(\"zzz\")      = {:?}", m.remove("zzz"));
    println!("  remove_entry(\"b\")  = {:?}", m.remove_entry("b"));
    m.retain(|_, v| *v > 3); // 保留满足条件的键值对;注意 v 是 &mut V
    println!("  retain(v>3)        : {m:?}");
    m.extend([("x", 10), ("y", 20)]);
    println!("  extend 之后 len    : {}", m.len());
    let mut vals: Vec<_> = m.values().copied().collect();
    vals.sort_unstable();
    println!("  values 排序        : {vals:?}");
    for v in m.values_mut() {
        *v *= 2;
    }
    println!("  values_mut ×2      : {}", sorted_debug(&m));
    let mut keys: Vec<_> = m.clone().into_keys().collect();
    keys.sort_unstable();
    println!("  into_keys          : {keys:?}");
    let drained: Vec<_> = m.drain().collect(); // 清空并交出所有键值对
    println!(
        "  drain 数量={} 之后 is_empty={}",
        drained.len(),
        m.is_empty()
    );

    // Option 上的 get_or_insert_with 与 HashMap 无关,HashMap 对应的是 entry().or_insert_with()
    let mut slot: Option<Vec<i32>> = None;
    slot.get_or_insert_with(Vec::new).push(1);
    slot.get_or_insert_with(Vec::new).push(2);
    println!("  Option::get_or_insert_with: {slot:?}");
}

/// FNV-1a:极简的非加密哈希,速度快但**不抗 HashDoS**。仅用于演示"可替换 Hasher"。
#[derive(Default)]
struct Fnv(u64);

impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        if self.0 == 0 {
            self.0 = 0xcbf29ce484222325;
        }
        for b in bytes {
            self.0 ^= u64::from(*b);
            self.0 = self.0.wrapping_mul(0x100000001b3);
        }
    }
}

fn step_hasher() {
    println!("【步骤 7】哈希函数:默认 SipHash-1-3 + 随机种子,可以替换");
    // 默认的 RandomState 用 SipHash-1-3:抗碰撞攻击(HashDoS),但比 FNV/FxHash 慢一些。
    // 换 Hasher 的方法:HashMap<K, V, S> 的第三个类型参数 S: BuildHasher
    type FnvMap<K, V> = HashMap<K, V, BuildHasherDefault<Fnv>>;
    let mut m: FnvMap<&str, i32> = FnvMap::default(); // 注意:要用 default(),而不是 new()
    for (i, w) in ["one", "two", "three", "four", "five"]
        .into_iter()
        .enumerate()
    {
        m.insert(w, i as i32);
    }
    // 种子固定 => 顺序在不同运行之间一致(但仍是"未指定"的实现细节,不要依赖)
    println!(
        "  FNV map 顺序(每次运行相同): {:?}",
        m.keys().collect::<Vec<_>>()
    );
    println!(
        "  社区常用的快哈希 crate:rustc-hash(FxHash)、ahash、fnv;若数据来自不可信输入,请留在默认的 SipHash"
    );
}

/// 为了让输出稳定:把 map 按 key 排序后用 Debug 格式打印
fn sorted_debug<K: std::fmt::Debug + Ord, V: std::fmt::Debug>(m: &HashMap<K, V>) -> String {
    let mut v: Vec<_> = m.iter().collect();
    v.sort_by(|a, b| a.0.cmp(b.0));
    format!("{v:?}")
}
