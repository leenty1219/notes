//! # c08_hashmap_entry —— entry API 的常用套路:计数、分组、嵌套、记忆化、Occupied/Vacant
//!
//! 运行:`cargo run -p lab --bin c08_hashmap_entry`
//!
//! 对应文档:docs/ch08-collections.md 的「entry API 套路」一节。
//!
//! ## 观察什么
//! - 为什么 `entry()` 比"先 get 再 insert"更好:只做一次哈希查找,还绕开借用冲突。
//! - `or_default()` 在值类型实现了 `Default` 时最简洁(0 / 空 Vec / 空 String / 空 map)。
//! - `Entry::Occupied` / `Entry::Vacant` 的显式匹配,用于"存在与不存在要走不同逻辑"。
//!
//! ## 试着改改
//! 1. 在 `step_get_then_insert_bad` 里写 `let r = map.get("k").unwrap(); map.insert("z", 0); println!("{r}");`,
//!    看 **E0502**:持有 `get` 返回的引用时不能再可变借用 map。entry API 的好处之一就是不产生这种悬着的引用。
//! 2. 把 `or_default()` 换成 `or_insert(Vec::new())`,体会二者等价;再试 `or_insert(vec![0; 1_000_000])`,
//!    看参数为什么"每次都构造,即使不需要"(应改用 `or_insert_with`)。
//! 3. 在 `step_group_by` 里改成按单词长度分组,再按字母顺序输出。

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};

fn main() {
    step_count_chars();
    step_group_by();
    step_nested();
    step_occupied_vacant();
    step_memo();
    step_inverted_index();
    step_get_then_insert_bad();
}

fn step_count_chars() {
    println!("【步骤 1】计数:entry(k).or_default() += 1");
    let text = "mississippi";
    let mut freq: HashMap<char, usize> = HashMap::new();
    for c in text.chars() {
        *freq.entry(c).or_default() += 1; // 缺失时插入 usize::default() == 0
    }
    let mut pairs: Vec<_> = freq.into_iter().collect();
    // 先按次数降序,次数相同按字符升序,让输出稳定
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    println!("  {text} => {pairs:?}");

    // 同一件事的函数式写法:fold
    let freq2 = text.chars().fold(BTreeMap::new(), |mut m, c| {
        *m.entry(c).or_insert(0) += 1;
        m
    });
    println!("  BTreeMap 版(自动有序): {freq2:?}");
}

fn step_group_by() {
    println!("【步骤 2】分组:entry(k).or_default().push(v)");
    let words = [
        "apple",
        "avocado",
        "banana",
        "blueberry",
        "cherry",
        "apricot",
    ];
    let mut groups: HashMap<char, Vec<&str>> = HashMap::new();
    for w in words {
        groups.entry(w.chars().next().unwrap()).or_default().push(w);
    }
    let mut keys: Vec<_> = groups.keys().copied().collect();
    keys.sort_unstable();
    for k in keys {
        println!("  {k} => {:?}", groups[&k]);
    }

    // 想分组后有序:直接用 BTreeMap
    let mut by_len: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
    for w in words {
        by_len.entry(w.len()).or_default().push(w);
    }
    println!("  按长度分组(BTreeMap): {by_len:?}");
}

fn step_nested() {
    println!("【步骤 3】嵌套 map:班级 -> 学生 -> 分数");
    let records = [
        ("一班", "Ann", 90),
        ("一班", "Bob", 80),
        ("二班", "Cid", 70),
        ("一班", "Ann", 95), // Ann 的第二次成绩,覆盖
    ];
    let mut school: BTreeMap<&str, BTreeMap<&str, i32>> = BTreeMap::new();
    for (class, name, score) in records {
        school.entry(class).or_default().insert(name, score);
    }
    println!("  {school:?}");
    // 取嵌套值:链式 get
    let ann = school.get("一班").and_then(|c| c.get("Ann"));
    println!(
        "  一班/Ann = {ann:?};二班/Ann = {:?}",
        school.get("二班").and_then(|c| c.get("Ann"))
    );
}

fn step_occupied_vacant() {
    println!("【步骤 4】显式匹配 Entry::Occupied / Entry::Vacant");
    let mut stock: HashMap<String, u32> = HashMap::new();
    stock.insert("apple".to_string(), 3);

    for (name, qty) in [("apple", 2), ("pear", 5), ("apple", 10)] {
        match stock.entry(name.to_string()) {
            Entry::Occupied(mut e) => {
                // 已存在:e.get() / e.get_mut() / e.insert(新值)->旧值 / e.remove()
                let total = *e.get() + qty;
                if total > 10 {
                    let removed = e.remove(); // 超量就下架,演示 remove
                    println!("  {name}: 总量 {total} 超过 10,下架(原有 {removed})");
                } else {
                    *e.get_mut() = total;
                    println!("  {name}: 已存在,累加后 {total}");
                }
            }
            Entry::Vacant(e) => {
                // 不存在:e.insert(v) 返回 &mut V;e.key() 可以看键
                println!("  {name}: 新品,key={:?}", e.key());
                e.insert(qty);
            }
        }
    }
    let mut v: Vec<_> = stock.iter().collect();
    v.sort();
    println!("  最终库存: {v:?}");
}

fn step_memo() {
    println!("【步骤 5】记忆化(memoization)");
    // 注意借用:函数递归时不能同时持有 entry 的可变借用,所以先查、后算、再插
    fn fib(n: u64, memo: &mut HashMap<u64, u64>) -> u64 {
        if n <= 1 {
            return n;
        }
        if let Some(&v) = memo.get(&n) {
            return v;
        }
        let r = fib(n - 1, memo) + fib(n - 2, memo);
        memo.insert(n, r);
        r
    }
    let mut memo = HashMap::new();
    println!(
        "  fib(80) = {},缓存了 {} 项",
        fib(80, &mut memo),
        memo.len()
    );
}

fn step_inverted_index() {
    println!("【步骤 6】倒排索引:单词 -> 出现在哪些行(HashSet 去重)");
    let doc = "rust is fast\nrust is safe\nfast and safe";
    let mut index: BTreeMap<&str, HashSet<usize>> = BTreeMap::new();
    for (line_no, line) in doc.lines().enumerate() {
        for w in line.split_whitespace() {
            index.entry(w).or_default().insert(line_no + 1);
        }
    }
    for (w, lines) in &index {
        let mut ls: Vec<_> = lines.iter().collect();
        ls.sort();
        println!("  {w:<5} => 行 {ls:?}");
    }
}

#[allow(clippy::map_entry)] // 故意展示"不推荐"的写法
fn step_get_then_insert_bad() {
    println!("【步骤 7】反面教材:先 get 再 insert(两次哈希)");
    let mut map: HashMap<&str, i32> = HashMap::new();
    // 不推荐:contains_key + insert / get + insert,会做两次(甚至三次)哈希查找
    if !map.contains_key("k") {
        map.insert("k", 1);
    }
    // 推荐:一次查找
    map.entry("k").or_insert(1);
    println!("  结果一样: {map:?};但 entry 只查一次,而且绕开了\"持有引用时不能插入\"的限制");
}
