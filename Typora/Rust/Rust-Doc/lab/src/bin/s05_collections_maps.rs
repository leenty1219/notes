//! s05 HashMap 与 BTreeMap: entry API 全家桶, 迭代顺序, range 查询, 自定义键
//!
//! 运行: `cargo run -p lab --bin s05_collections_maps`
//!
//! 观察输出:
//! - entry 的 4 种常用写法: `or_insert` / `or_insert_with` / `or_default` / `and_modify(..).or_insert(..)`, 以及 `match` Entry 的 Occupied/Vacant;
//! - HashMap 的迭代顺序不可依赖(本程序一律先排序再打印); BTreeMap 天然有序;
//! - BTreeMap 的 `range` / `first_key_value` / `pop_first` / `split_off` / `append` / `retain`;
//! - 自定义结构体做键需要 `Hash + Eq`(BTreeMap 则需要 `Ord`); `f64` 不能直接当键。
//!
//! 试着改改:
//! 1. 删掉 `Point` 上的 `#[derive(Hash)]`, 得到 `E0599`: the method `insert` exists for struct `HashMap<Point, ...>`,
//!    but its trait bounds were not satisfied(缺 `Hash`)。
//! 2. 在 `main` 末尾加 `let _m: HashMap<f64, i32> = HashMap::from([(1.0, 1)]);`, 得到 `E0277`:
//!    the trait bound `{float}: Eq` is not satisfied(紧接着还有 `{float}: Hash`)。
//! 3. 在 `section_basic` 里 `m.get("a")` 那行之后加 `let first = m.get("a").unwrap(); m.insert("z".into(), 0); println!("{first}");`,
//!    得到 `E0502`: cannot borrow `m` as mutable because it is also borrowed as immutable。
//! 4. 在 `section_basic` 里加 `let _ = m["missing"];` 并运行: panic: `no entry found for key`(HashMap 的 `[]` 在键不存在时直接 panic; 用 `get` 得到 Option)。
//! 5. 把 BTreeMap 的 `m.range(3..7)` 改成 `m.range(7..3)`, 运行时 panic: `range start is greater than range end in BTreeMap`。

use std::collections::btree_map::Entry as BEntry;
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap};
use std::ops::Bound::{Excluded, Included, Unbounded};

#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

fn sorted<K: Ord + Clone, V: Clone>(m: &HashMap<K, V>) -> Vec<(K, V)> {
    let mut v: Vec<(K, V)> = m.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

fn section_basic() {
    println!("== 1. HashMap 基础 ==");
    let mut m: HashMap<String, i32> = HashMap::new();
    println!("insert 新键 -> {:?}", m.insert("a".to_string(), 1)); // 返回旧值
    println!("insert 旧键 -> {:?}", m.insert("a".to_string(), 10));
    m.insert("b".into(), 2);
    println!(
        "get(\"a\")={:?} get(\"zz\")={:?} contains_key={}",
        m.get("a"),
        m.get("zz"),
        m.contains_key("b")
    );
    println!("get_key_value = {:?}", m.get_key_value("b"));
    if let Some(v) = m.get_mut("b") {
        *v += 100;
    }
    println!("get_mut 后 {:?}", sorted(&m));
    println!(
        "remove(\"b\") = {:?}, remove(\"b\") 再删 = {:?}",
        m.remove("b"),
        m.remove("b")
    );
    m.insert("c".into(), 3);
    println!("remove_entry(\"c\") = {:?}", m.remove_entry("c"));
    println!("len={} is_empty={}", m.len(), m.is_empty());
    let from_arr = HashMap::from([("x", 1), ("y", 2)]);
    let from_iter: HashMap<&str, usize> =
        ["aa", "b", "cccc"].iter().map(|s| (*s, s.len())).collect();
    println!(
        "from([..])={:?} collect={:?}",
        sorted(&from_arr),
        sorted(&from_iter)
    );
    println!("map[\"a\"] 的索引写法 = {} (键不存在会 panic)", m["a"]);
    let mut keys: Vec<_> = from_iter.keys().copied().collect();
    keys.sort_unstable();
    let mut vals: Vec<_> = from_iter.values().copied().collect();
    vals.sort_unstable();
    println!("keys={keys:?} values={vals:?}");
}

fn section_entry() {
    println!("\n== 2. entry API ==");
    let mut m: HashMap<&str, i32> = HashMap::new();
    *m.entry("a").or_insert(0) += 1; // 经典: 计数
    *m.entry("a").or_insert(0) += 1;
    m.entry("b").or_insert_with(|| 40 + 2); // 值构造昂贵时用闭包(仅 Vacant 才调用)
    println!("or_insert / or_insert_with: {:?}", sorted(&m));
    m.entry("a").and_modify(|v| *v *= 10).or_insert(1); // 有则改, 无则插
    m.entry("z").and_modify(|v| *v *= 10).or_insert(1);
    println!("and_modify.or_insert : {:?}", sorted(&m));
    let mut groups: HashMap<usize, Vec<&str>> = HashMap::new();
    for w in ["hi", "yo", "hey", "sup", "hello"] {
        groups.entry(w.len()).or_default().push(w); // or_default: 值类型实现 Default 即可
    }
    println!("or_default 分组: {:?}", sorted(&groups));
    let mut word_count: HashMap<char, usize> = HashMap::new();
    for c in "mississippi".chars() {
        *word_count.entry(c).or_default() += 1;
    }
    println!("字符计数: {:?}", sorted(&word_count));
    println!("entry.key() = {:?}", m.entry("a").key());
    match m.entry("q") {
        Entry::Occupied(o) => println!("已存在 {} = {}", o.key(), o.get()),
        Entry::Vacant(v) => {
            println!("空位 {}; 现在插入", v.key());
            v.insert(7);
        }
    }
    match m.entry("q") {
        Entry::Occupied(mut o) => {
            *o.get_mut() += 1;
            println!("Occupied 改值 -> {}", o.get());
            let old = o.insert(100); // 返回旧值
            println!("insert 旧值 {old}");
            let (k, v) = o.remove_entry(); // 删除并取回
            println!("remove_entry -> ({k}, {v})");
        }
        Entry::Vacant(_) => unreachable!(),
    }
    let e = m.entry("e").insert_entry(5); // 1.83+: 无论存在与否都写入, 返回 OccupiedEntry
    println!("insert_entry -> {}={}", e.key(), e.get());
    println!("最终 {:?}", sorted(&m));
}

fn section_bulk() {
    println!("\n== 3. 批量操作: extend / retain / drain / extract_if / into_* ==");
    let mut m: HashMap<i32, &str> =
        HashMap::from([(1, "one"), (2, "two"), (3, "three"), (4, "four")]);
    m.extend([(5, "five"), (1, "ONE")]); // 同键覆盖
    println!("extend: {:?}", sorted(&m));
    m.retain(|k, _| k % 2 == 1);
    println!("retain(奇数键): {:?}", sorted(&m));
    for (k, v) in m.iter_mut() {
        if *k == 1 {
            *v = "x";
        }
    }
    for v in m.values_mut() {
        *v = "y";
    }
    println!("iter_mut/values_mut: {:?}", sorted(&m));
    let mut ex: Vec<_> = m.extract_if(|k, _| *k >= 3).collect(); // 1.88+
    ex.sort();
    println!("extract_if(k>=3): 取出 {ex:?}, 剩 {:?}", sorted(&m));
    let mut drained: Vec<_> = m.drain().collect();
    drained.sort();
    println!("drain: {drained:?}, 之后 len={}", m.len());
    let n: HashMap<&str, i32> = HashMap::from([("k", 1)]);
    let keys: Vec<&str> = n.clone().into_keys().collect();
    let vals: Vec<i32> = n.into_values().collect();
    println!("into_keys={keys:?} into_values={vals:?}");
    let mut big: HashMap<i32, i32> = HashMap::with_capacity(100);
    println!(
        "with_capacity(100) -> capacity>=100: {}",
        big.capacity() >= 100
    );
    big.insert(1, 1);
    big.shrink_to_fit();
    println!(
        "shrink_to_fit -> capacity 小于 100: {}",
        big.capacity() < 100
    );
    let mut arr = HashMap::from([(1, 10), (2, 20)]);
    if let [Some(a), Some(b)] = arr.get_disjoint_mut([&1, &2]) {
        std::mem::swap(a, b); // 同时拿到两个不同键的 &mut
    }
    println!("get_disjoint_mut + swap: {:?}", sorted(&arr));
}

fn section_keys() {
    println!("\n== 4. 自定义键 / 复合键 / 借用查找 ==");
    let mut grid: HashMap<Point, &str> = HashMap::new();
    grid.insert(Point { x: 0, y: 0 }, "origin");
    grid.insert(Point { x: 1, y: 2 }, "p");
    println!("{:?}", grid.get(&Point { x: 1, y: 2 }));
    let mut t: HashMap<(i32, i32), char> = HashMap::new();
    t.insert((1, 2), 'a'); // 元组天然 Hash + Eq
    println!("元组键 {:?}", t.get(&(1, 2)));
    let owned: HashMap<String, i32> = HashMap::from([("k".to_string(), 1)]);
    println!("String 键可以用 &str 查询(Borrow): {:?}", owned.get("k"));
    let fkey = 2.5f64;
    let mut fm: HashMap<u64, &str> = HashMap::new();
    fm.insert(fkey.to_bits(), "f64 用 to_bits 当键"); // 变通: 把位模式当作键(注意 NaN 与 -0.0 的特殊性)
    println!("{:?}", fm.get(&2.5f64.to_bits()));
}

fn section_btree() {
    println!("\n== 5. BTreeMap: 有序 + range ==");
    let mut m: BTreeMap<i32, &str> = (1..=9).map(|i| (i, "v")).collect();
    println!("迭代天然升序: {:?}", m.keys().collect::<Vec<_>>());
    println!(
        "first_key_value={:?} last_key_value={:?}",
        m.first_key_value(),
        m.last_key_value()
    );
    println!(
        "range(3..7)   = {:?}",
        m.range(3..7).map(|(k, _)| *k).collect::<Vec<_>>()
    );
    println!(
        "range(..=3)   = {:?}",
        m.range(..=3).map(|(k, _)| *k).collect::<Vec<_>>()
    );
    println!(
        "range(8..)    = {:?}",
        m.range(8..).map(|(k, _)| *k).collect::<Vec<_>>()
    );
    println!(
        "Excluded(3)..Included(5) = {:?}",
        m.range((Excluded(3), Included(5)))
            .map(|(k, _)| *k)
            .collect::<Vec<_>>()
    );
    println!(
        "range(..4).next_back() 小于 4 的最大键 = {:?}",
        m.range(..4).next_back().map(|(k, _)| *k)
    );
    println!(
        "range(5..).next() 大于等于 5 的最小键  = {:?}",
        m.range(5..).next().map(|(k, _)| *k)
    );
    println!(
        "range((Excluded(5), Unbounded)).next() 严格大于 5 = {:?}",
        m.range((Excluded(5), Unbounded)).next().map(|(k, _)| *k)
    );
    for (_, v) in m.range_mut(1..=2) {
        *v = "改了";
    }
    println!(
        "range_mut 后前三项: {:?}",
        m.iter().take(3).collect::<Vec<_>>()
    );
    println!("pop_first={:?} pop_last={:?}", m.pop_first(), m.pop_last());
    let right = m.split_off(&5); // 键 >= 5 的部分被切走
    println!(
        "split_off(&5): 左 {:?} 右 {:?}",
        m.keys().collect::<Vec<_>>(),
        right.keys().collect::<Vec<_>>()
    );
    let mut right = right;
    m.append(&mut right); // 合并, right 被清空
    println!(
        "append 后: {:?}, right.len={}",
        m.keys().collect::<Vec<_>>(),
        right.len()
    );
    m.retain(|k, _| k % 2 == 0);
    println!("retain(偶数): {:?}", m.keys().collect::<Vec<_>>());
    let mut ex: Vec<_> = m.extract_if(.., |k, _| *k > 4).map(|(k, _)| k).collect(); // 1.91+
    ex.sort();
    println!(
        "extract_if(>4): {ex:?}, 剩 {:?}",
        m.keys().collect::<Vec<_>>()
    );
    let mut inv: BTreeMap<&str, Vec<i32>> = BTreeMap::new();
    for (i, w) in ["b", "a", "b", "c", "a"].iter().enumerate() {
        inv.entry(*w).or_default().push(i as i32);
    }
    println!("entry 倒排索引(按键有序): {inv:?}");
    match inv.entry("zzz") {
        BEntry::Vacant(v) => {
            v.insert(vec![-1]);
        }
        BEntry::Occupied(_) => {}
    }
    println!(
        "first_entry / last_entry: {:?} {:?}",
        inv.first_entry().map(|e| *e.key()),
        inv.last_entry().map(|e| *e.key())
    );
    let scores: BTreeMap<Point, u8> = BTreeMap::from([
        (Point { x: 2, y: 0 }, 1),
        (Point { x: 1, y: 9 }, 2),
        (Point { x: 1, y: 3 }, 3),
    ]);
    println!(
        "结构体键按字段字典序: {:?}",
        scores.keys().map(|p| (p.x, p.y)).collect::<Vec<_>>()
    );
}

fn section_order() {
    println!("\n== 6. HashMap 迭代顺序不确定 ==");
    let a: HashMap<i32, i32> = (0..8).map(|i| (i, i)).collect();
    let b: HashMap<i32, i32> = (0..8).map(|i| (i, i)).collect();
    println!(
        "两个内容相同的 HashMap, 迭代顺序不保证一致(每个 HashMap 的 RandomState 种子不同), 所以这里不打印顺序"
    );
    println!("但相等性与顺序无关: a == b -> {}", a == b);
    println!(
        "需要稳定输出就先排序: {:?}",
        sorted(&a).iter().map(|p| p.0).collect::<Vec<_>>()
    );
}

fn main() {
    section_basic();
    section_entry();
    section_bulk();
    section_keys();
    section_btree();
    section_order();
}
