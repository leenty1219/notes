//! # c05_derives：`#[derive(...)]` 八大金刚各自送你什么
//!
//! 运行：`cargo run -p lab --bin c05_derives`
//!
//! ## 观察什么
//! - Debug / Clone / Copy / PartialEq / Eq / Hash / PartialOrd / Ord / Default 各自对应的「能力」。
//! - 派生的比较是「按字段声明顺序的字典序」；枚举则按「变体声明顺序」。
//! - 含 f64 的类型可以 PartialEq/PartialOrd，但不能 Eq/Ord/Hash（NaN != NaN）。
//! - 相等的值必须有相同的 hash（Hash 与 Eq 要一致），所以两者通常一起 derive。
//!
//! ## 试着改改
//! 1. 去掉 `Version` 的 `Hash` 再放进 `HashSet` → E0277（the trait bound `Version: Hash` is not satisfied）。
//! 2. 给 `Reading`（含 f64）加上 `Eq` → E0277（the trait bound `f64: Eq` is not satisfied）。
//! 3. 去掉 `Version` 的 `PartialEq` 再用 `==` → E0369（binary operation `==` cannot be applied）。
//! 4. 给 `Version` derive 了 `Ord` 却没有 `PartialOrd` → E0277（Ord 的超 trait 没满足）。
//! 5. 把 `Level` 枚举里变体顺序反过来，观察 `Level::High > Level::Low` 的结果变化。

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash::{Hash, Hasher};

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

/// 全家桶：Debug Clone Copy PartialEq Eq Hash PartialOrd Ord Default
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
struct Version {
    major: u32, // 先比 major
    minor: u32, // major 相同再比 minor
    patch: u32,
}

/// 枚举也能 derive；比较时按变体声明顺序：Low < Mid < High
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
enum Level {
    Low,
    #[default] // 枚举的 Default 要用 #[default] 指明是哪个变体
    Mid,
    High,
}

/// 含浮点：只能 PartialEq / PartialOrd
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
struct Reading {
    celsius: f64,
}

/// 含 String：Clone 可以，Copy 不行
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
struct Person {
    name: String,
    tags: Vec<String>,
    level: Level,
}

/// 泛型：derive 会自动给 T 加上同名约束（T: Clone 等）
#[derive(Debug, Clone, PartialEq, Default)]
struct Wrapper<T> {
    inner: T,
}

fn hash_of<T: Hash>(t: &T) -> u64 {
    let mut h = DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

fn main() {
    println!("=== derive 全家桶 ===");

    step(1, "Debug：{:?} 与 {:#?}");
    let v = Version {
        major: 1,
        minor: 2,
        patch: 3,
    };
    println!("  {v:?}");
    println!("  {v:#?}");
    println!(
        "  枚举：{:?}；元组结构体/单元结构体的格式也自动生成",
        Level::High
    );

    step(2, "Clone / Copy");
    let v2 = v; // Copy：v 还能用
    let p = Person {
        name: "甲".into(),
        tags: vec!["a".into()],
        level: Level::High,
    };
    let p2 = p.clone(); // 含 String：只能 clone
    println!("  v = {v:?}, v2 = {v2:?}; p2 == p ? {}", p == p2);

    step(3, "PartialEq / Eq：== 与 !=");
    println!("  Version(1,2,3) == Version(1,2,3) ? {}", v == v2);
    println!(
        "  Version(1,2,3) != Version(1,2,4) ? {}",
        v != Version { patch: 4, ..v }
    );
    let nan1 = f64::NAN;
    let nan2 = f64::NAN;
    println!(
        "  f64 的 NaN：NaN == NaN ? {}（所以 f64 只有 PartialEq，没有 Eq）",
        nan1 == nan2
    );
    let (r1, r2) = (Reading { celsius: nan1 }, Reading { celsius: nan2 });
    println!("  Reading(NaN) == Reading(NaN) ? {}", r1 == r2);

    step(4, "Hash：能当 HashMap 键 / HashSet 元素");
    let mut set = HashSet::new();
    set.insert(Version {
        major: 1,
        minor: 0,
        patch: 0,
    });
    set.insert(Version {
        major: 1,
        minor: 0,
        patch: 0,
    }); // 重复，被去重
    set.insert(Version {
        major: 2,
        minor: 0,
        patch: 0,
    });
    println!("  HashSet 里有 {} 个元素（重复的被去重）", set.len());
    let mut counts: HashMap<Level, u32> = HashMap::new();
    for l in [Level::Low, Level::High, Level::Low] {
        *counts.entry(l).or_insert(0) += 1;
    }
    println!(
        "  Low 出现 {} 次，High 出现 {} 次",
        counts[&Level::Low],
        counts[&Level::High]
    );
    println!("  相等的值哈希相同：{}", hash_of(&v) == hash_of(&v2));
    println!("  （hash 值本身每次运行/每个 Rust 版本都可能不同，不要依赖具体数值）");

    step(5, "PartialOrd / Ord：<, >, sort, max, BTreeSet");
    let a = Version {
        major: 1,
        minor: 9,
        patch: 9,
    };
    let b = Version {
        major: 2,
        minor: 0,
        patch: 0,
    };
    println!("  1.9.9 < 2.0.0 ? {}（先比 major）", a < b);
    println!("  cmp = {:?}", a.cmp(&b));
    let mut vs = [
        b,
        a,
        Version {
            major: 1,
            minor: 10,
            patch: 0,
        },
        Version::default(),
    ];
    vs.sort();
    println!(
        "  sort 之后：{:?}",
        vs.iter()
            .map(|v| format!("{}.{}.{}", v.major, v.minor, v.patch))
            .collect::<Vec<_>>()
    );
    println!("  max = {:?}", vs.iter().max().map(|v| v.major));
    println!(
        "  枚举比较：Low < Mid ? {}，High > Mid ? {}",
        Level::Low < Level::Mid,
        Level::High > Level::Mid
    );
    println!(
        "  Level as i32：{} {} {}（C 风格枚举的判别值默认 0,1,2…）",
        Level::Low as i32,
        Level::Mid as i32,
        Level::High as i32
    );
    let ordered: BTreeSet<Level> = [Level::High, Level::Low, Level::Mid].into_iter().collect();
    println!("  BTreeSet<Level> 自动有序：{ordered:?}");
    println!(
        "  f64 的 partial_cmp：{:?}；和 NaN 比：{:?}",
        Reading { celsius: 1.0 }.partial_cmp(&Reading { celsius: 2.0 }),
        Reading { celsius: 1.0 }.partial_cmp(&Reading { celsius: f64::NAN })
    );

    step(6, "Default：零值/空值构造");
    println!("  Version::default() = {:?}", Version::default());
    println!(
        "  Level::default() = {:?}（#[default] 标记的 Mid）",
        Level::default()
    );
    println!("  Person::default() = {:?}", Person::default());
    let custom = Person {
        name: "乙".into(),
        ..Default::default()
    }; // 与结构体更新语法搭配
    println!("  用 ..Default::default() 只写关心的字段：{custom:?}");

    step(7, "泛型结构体的 derive：T 自动被加上约束");
    let w = Wrapper {
        inner: vec![1, 2, 3],
    };
    let w2 = w.clone();
    println!("  Wrapper<Vec<i32>> clone == 原值？{}", w == w2);
    println!(
        "  Wrapper::<i32>::default() = {:?}",
        Wrapper::<i32>::default()
    );
    println!(
        "  Wrapper<T> 只有在 T: Clone 时才 Clone —— derive 展开成 impl<T: Clone> Clone for Wrapper<T>"
    );

    step(8, "derive 速查");
    println!("  Debug        → {{:?}} {{:#?}} dbg!");
    println!("  Clone        → .clone()        Copy      → 赋值不再 move（需要 Clone）");
    println!("  PartialEq    → == !=           Eq        → 标记「相等是自反的」（HashMap 键需要）");
    println!("  Hash         → 可哈希（需与 Eq 一致）");
    println!("  PartialOrd   → < > <= >= partial_cmp   Ord → cmp / sort / max / BTreeMap 键");
    println!("  Default      → T::default()    枚举要 #[default]");

    println!("\n=== 结束 ===");
}
