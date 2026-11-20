//! # c08_hashmap_custom_key —— 自定义类型做 HashMap 的键:Hash + Eq 的契约
//!
//! 运行:`cargo run -p lab --bin c08_hashmap_custom_key`
//!
//! 对应文档:docs/ch08-collections.md 的「自定义键」一节。
//!
//! ## 观察什么
//! - `#[derive(Hash, PartialEq, Eq)]` 就够用的常见情况(结构体、枚举、元组)。
//! - 手写 `Hash` 时必须遵守:`a == b` ⇒ `hash(a) == hash(b)`。违反后 map 会"丢"数据(不是 UB,但找不到)。
//! - `f64` 不是 `Eq`/`Hash`,用 `ordered-float` 之类的 crate,或自己用 `to_bits()` 包一层。
//! - BTreeMap 要的是 `Ord` 而不是 `Hash`。
//!
//! ## 试着改改
//! 1. 删掉 `Point` 上的 `Eq` 派生,看 **E0277**(`Point: Eq` 不满足)。
//! 2. 把 `CaseInsensitive` 的 `hash` 里 `to_lowercase()` 去掉(只改 Hash 不改 Eq),观察"相等的键找不到了"。
//! 3. 给 `Point` 增加一个 `f64` 字段并保留 derive(Hash),看 **E0277**。
//! 4. 把 `BTreeMap<Version, _>` 的 `Version` 里 `derive` 的 `PartialOrd, Ord` 去掉,看 **E0277**。

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{Hash, Hasher};

// ---------- 1. 全部 derive:最常见 ----------
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Dir {
    N,
    E,
    S,
    W,
}

// ---------- 2. 手写 Hash:大小写不敏感的键 ----------
#[derive(Debug, Clone)]
struct CaseInsensitive(String);

impl PartialEq for CaseInsensitive {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}
impl Eq for CaseInsensitive {}

impl Hash for CaseInsensitive {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // 契约:a == b ⇒ hash(a) == hash(b)。
        // Eq 忽略大小写,所以 Hash 必须先归一化,否则 "Rust" 与 "rust" 相等却落进不同的桶
        for b in self.0.bytes() {
            state.write_u8(b.to_ascii_lowercase());
        }
    }
}

// ---------- 3. 故意违反契约的反例 ----------
#[derive(Debug)]
struct Broken(String);
impl PartialEq for Broken {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0) // 忽略大小写
    }
}
impl Eq for Broken {}
impl Hash for Broken {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state); // 但哈希却区分大小写 —— 违反契约
    }
}

// ---------- 4. 浮点数键:包一层,用 bits 做 Eq/Hash ----------
#[derive(Debug, Clone, Copy)]
struct F64Key(f64);
impl PartialEq for F64Key {
    fn eq(&self, other: &Self) -> bool {
        self.0.to_bits() == other.0.to_bits() // NaN 的位模式相同时视为相等;0.0 与 -0.0 视为不同
    }
}
impl Eq for F64Key {}
impl Hash for F64Key {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.to_bits().hash(state);
    }
}

// ---------- 5. BTreeMap 的键要 Ord ----------
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

fn main() {
    step_derive();
    step_hand_written();
    step_contract_violation();
    step_float_key();
    step_btree_key();
    step_borrow_lookup();
}

fn step_derive() {
    println!("【步骤 1】derive(Hash, Eq):结构体、枚举、元组都能当键");
    let mut visited: HashSet<Point> = HashSet::new();
    visited.insert(Point { x: 0, y: 0 });
    visited.insert(Point { x: 1, y: 0 });
    let dup = visited.insert(Point { x: 0, y: 0 }); // 已存在,返回 false
    println!("  重复插入返回 {dup},集合大小 {}", visited.len());

    let mut grid: HashMap<(i32, i32), char> = HashMap::new(); // 元组也行
    grid.insert((0, 0), '#');
    grid.insert((1, 0), '.');
    println!("  元组键 grid[(1,0)] = {:?}", grid[&(1, 0)]);

    let mut moves: HashMap<Dir, Point> = HashMap::new();
    moves.insert(Dir::N, Point { x: 0, y: -1 });
    moves.insert(Dir::E, Point { x: 1, y: 0 });
    println!(
        "  枚举键 moves[E] = {:?},缺 S: {:?}",
        moves[&Dir::E],
        moves.get(&Dir::S)
    );
    let _ = (Dir::S, Dir::W); // 用上全部变体,避免 dead_code 警告
}

fn step_hand_written() {
    println!("【步骤 2】手写 Hash:大小写不敏感键");
    let mut m: HashMap<CaseInsensitive, i32> = HashMap::new();
    m.insert(CaseInsensitive("Rust".into()), 1);
    let old = m.insert(CaseInsensitive("rUST".into()), 2); // 视为同一个键
    println!("  再插 \"rUST\" 返回旧值 {old:?},map 长度 {}", m.len());
    println!(
        "  get(\"RUST\") = {:?}",
        m.get(&CaseInsensitive("RUST".into()))
    );
}

fn step_contract_violation() {
    println!("【步骤 3】违反 Hash/Eq 契约会怎样(不是 UB,但行为乱)");
    let mut m: HashMap<Broken, i32> = HashMap::new();
    m.insert(Broken("Rust".into()), 1);
    m.insert(Broken("rust".into()), 2);
    // eq 说它们相等,但 hash 不同,大概率落在不同桶里,于是 map 里出现了"两个相等的键"
    println!("  map 长度 = {}(正常应为 1)", m.len());
    println!(
        "  get(\"RUST\") = {:?}(正常应为 Some)",
        m.get(&Broken("RUST".into()))
    );
    println!("  结论:手写 Hash 时,凡是 eq 忽略的信息,hash 也必须忽略");
}

fn step_float_key() {
    println!("【步骤 4】f64 做键:包装类型");
    // HashMap<f64, _> 编译不过:f64 没有 Eq(NaN != NaN)也没有 Hash
    let mut m: HashMap<F64Key, &str> = HashMap::new();
    m.insert(F64Key(1.5), "one and half");
    m.insert(F64Key(f64::NAN), "nan");
    println!("  get(1.5) = {:?}", m.get(&F64Key(1.5)));
    println!(
        "  get(NaN) = {:?}  <- 用位模式比较,NaN 能找到自己",
        m.get(&F64Key(f64::NAN))
    );
    println!(
        "  0.0 与 -0.0 相等吗? f64: {},  包装后: {}",
        0.0 == -0.0,
        F64Key(0.0) == F64Key(-0.0)
    );
    println!("  社区方案:ordered-float::OrderedFloat / NotNan");
}

fn step_btree_key() {
    println!("【步骤 5】BTreeMap 的键要实现 Ord(不要 Hash)");
    let mut releases: BTreeMap<Version, &str> = BTreeMap::new();
    let v = |major, minor, patch| Version {
        major,
        minor,
        patch,
    };
    releases.insert(v(1, 10, 0), "late 1.x");
    releases.insert(v(1, 2, 0), "early 1.x");
    releases.insert(v(2, 0, 0), "2.0");
    // derive(Ord) 按字段声明顺序做字典序比较
    for (ver, note) in &releases {
        println!("  {}.{}.{} => {note}", ver.major, ver.minor, ver.patch);
    }
    let latest = releases.last_key_value().map(|(k, _)| k.clone());
    println!("  最大版本 = {latest:?}");
}

fn step_borrow_lookup() {
    println!("【步骤 6】用借用形式查找:Borrow<Q> 的作用");
    // HashMap<String, V>::get 接受 &Q,其中 String: Borrow<Q>:所以可以直接传 &str,不必造 String
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("key".to_string(), 1);
    println!("  m.get(\"key\") = {:?}(没有分配临时 String)", m.get("key"));
    // Vec<u8> 键 -> 用 &[u8] 查;PathBuf 键 -> 用 &Path 查 —— 同一个机制
    let mut p: HashMap<Vec<u8>, i32> = HashMap::new();
    p.insert(vec![1, 2, 3], 9);
    println!("  Vec<u8> 键用 &[u8] 查 = {:?}", p.get(&[1u8, 2, 3][..]));
}
