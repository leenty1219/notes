//! # s16_cmp_ordering：Ordering、derive 比较规则、Reverse、排序 float、BinaryHeap
//!
//! 运行：`cargo run -p lab --bin s16_cmp_ordering`
//! 观察：
//!   - `#[derive(PartialOrd, Ord)]` 对 struct 按**字段声明顺序**字典序比较；对 enum 先比变体声明顺序，再比载荷。
//!   - `Ordering` 的链式方法：`then` / `then_with` / `reverse` / `is_lt`…
//!   - `f64` 只有 `PartialOrd`（NaN 破坏全序），排序用 `total_cmp`；`sort_by(partial_cmp.unwrap())` 遇 NaN 会 panic。
//!   - `Reverse` 把最大堆变最小堆；`BinaryHeap<(Reverse<cost>, node)>` 是 Dijkstra 标准写法。
//!
//! 试着改改：
//! 1. 交换 `Version` 里 `major` 和 `minor` 字段的声明顺序，排序结果会变（derive 看声明顺序，不看名字）。
//! 2. 给 `Version` 去掉 `Eq` 但保留 `Ord`：E0277 the trait bound `Version: Eq` is not satisfied（Ord 要求 Eq + PartialOrd）。
//! 3. 对 `Vec<f64>` 直接 `.sort()`：E0277 `f64: Ord` is not satisfied；改成 `sort_by(f64::total_cmp)`。
//! 4. 把 `total_cmp` 换成 `partial_cmp(..).unwrap()`，把 NaN 放进数据：运行时 panic（unwrap on None）。
//! 5. 把堆里的 `Reverse(..)` 去掉，观察弹出顺序由小到大变成由大到小。

use std::cmp::{self, Ordering, Reverse};
use std::collections::BinaryHeap;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Level {
    Low,            // 变体声明顺序决定大小：Low < Mid < High
    Mid(u8),        // 同一变体内再比载荷
    High { n: i8 }, // 结构体变体也行
}

#[derive(Debug, Eq, PartialEq)]
struct Task {
    pri: u8,
    name: &'static str,
}

// 手写 Ord：先按优先级升序（pri 大 = 更「大」= 先出堆），同优先级名字小的更「大」。
// 注意 PartialOrd 要委托给 Ord（避免两套逻辑）
impl Ord for Task {
    fn cmp(&self, other: &Self) -> Ordering {
        self.pri
            .cmp(&other.pri)
            .then_with(|| other.name.cmp(self.name))
    }
}
impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// 下面演示 NaN != NaN，故意写 `nan == nan`；clippy 的 eq_op 默认是 deny 级，这里有意允许。
#[allow(clippy::eq_op)]
fn main() {
    println!("== 1. Ordering 本身 ==");
    let o = 3.cmp(&5);
    println!(
        "3.cmp(&5) = {:?}; is_lt={} is_le={} is_gt={} is_ge={} is_eq={} is_ne={}",
        o,
        o.is_lt(),
        o.is_le(),
        o.is_gt(),
        o.is_ge(),
        o.is_eq(),
        o.is_ne()
    );
    println!("reverse = {:?}", o.reverse());
    println!(
        "Equal.then(Less) = {:?}   Less.then(Greater) = {:?}",
        Ordering::Equal.then(Ordering::Less),
        Ordering::Less.then(Ordering::Greater)
    );
    println!(
        "\"abc\".cmp(\"abd\") = {:?}；长度不同：\"ab\".cmp(\"abc\") = {:?}",
        "abc".cmp("abd"),
        "ab".cmp("abc")
    );
    println!(
        "Ordering 本身是 i8 枚举：Less={} Equal={} Greater={}",
        Ordering::Less as i8,
        Ordering::Equal as i8,
        Ordering::Greater as i8
    );

    println!("\n== 2. cmp 自由函数：min / max / min_by_key / max_by / clamp ==");
    println!(
        "cmp::min(3, 9) = {}, cmp::max(\"a\", \"b\") = {}",
        cmp::min(3, 9),
        cmp::max("a", "b")
    );
    println!(
        "min_by_key(-5, 3, |x| x.abs()) = {}",
        cmp::min_by_key(-5, 3, |x: &i32| x.abs())
    );
    println!(
        "max_by(1.5, 2.5, total_cmp) = {}",
        cmp::max_by(1.5_f64, 2.5, |a, b| a.total_cmp(b))
    );
    println!(
        "15.clamp(0, 10) = {}, (-3).clamp(0, 10) = {}",
        15.clamp(0, 10),
        (-3).clamp(0, 10)
    );
    println!("相等时：max 返回后者，min 返回前者（对 NaN 以外的类型有意义时可观察）");
    let (a, b) = ((1, 'a'), (1, 'b'));
    println!(
        "  max_by_key 相等取后者: {:?}",
        cmp::max_by_key(a, b, |t| t.0)
    );
    println!(
        "  min_by_key 相等取前者: {:?}",
        cmp::min_by_key(a, b, |t| t.0)
    );

    println!("\n== 3. derive(Ord) 的字段/变体顺序 ==");
    let mut vs = vec![
        Version {
            major: 1,
            minor: 10,
            patch: 0,
        },
        Version {
            major: 1,
            minor: 2,
            patch: 9,
        },
        Version {
            major: 0,
            minor: 99,
            patch: 99,
        },
        Version {
            major: 1,
            minor: 2,
            patch: 10,
        },
    ];
    vs.sort();
    for v in &vs {
        println!("  {}.{}.{}", v.major, v.minor, v.patch);
    }
    println!("max = {:?}", vs.iter().max().unwrap());
    println!(
        "元组也是字典序：(1, \"b\") < (2, \"a\") ? {}",
        (1, "b") < (2, "a")
    );
    let mut lv = vec![
        Level::High { n: -1 },
        Level::Mid(9),
        Level::Low,
        Level::Mid(3),
        Level::High { n: -5 },
    ];
    lv.sort();
    println!("Level 排序 = {:?}", lv);

    println!("\n== 4. 多级排序：sort_by + then_with；sort_by_key + 元组/Reverse ==");
    let mut people = vec![("Ann", 30), ("Bob", 25), ("Cid", 30), ("Dee", 25)];
    people.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0))); // 年龄降序，同龄名字升序
    println!("年龄降序+名字升序 = {:?}", people);
    people.sort_by_key(|&(name, age)| (Reverse(age), name)); // 同样效果，更短
    println!("sort_by_key + Reverse = {:?}", people);
    people.sort_by_key(|p| cmp::Reverse(p.0));
    println!("名字降序 = {:?}", people);
    println!(
        "Reverse 自身比较：Reverse(1) < Reverse(2) ? {}",
        Reverse(1) < Reverse(2)
    ); // false

    println!("\n== 5. 浮点：PartialOrd 与 NaN ==");
    let nan = f64::NAN;
    println!(
        "NaN == NaN? {}；NaN < 1? {}；NaN > 1? {}；partial_cmp = {:?}",
        nan == nan,
        nan < 1.0,
        nan > 1.0,
        nan.partial_cmp(&1.0)
    );
    let mut fs = vec![2.5, -1.0, f64::NAN, 0.0, -0.0, f64::INFINITY, 1.0];
    fs.sort_by(f64::total_cmp); // 全序：-NaN < -inf < … < -0 < +0 < … < inf < +NaN
    println!("total_cmp 排序 = {:?}", fs);
    println!(
        "-0.0 == 0.0 ? {}；total_cmp 区分 = {:?}",
        -0.0 == 0.0,
        (-0.0_f64).total_cmp(&0.0)
    );
    let mut clean = vec![3.2, 1.1, 2.2];
    clean.sort_by(|a, b| b.partial_cmp(a).unwrap()); // 没有 NaN 才安全
    println!("降序（无 NaN）= {:?}", clean);
    println!(
        "f64::max/min 会忽略 NaN：{} / {}",
        f64::NAN.max(1.0),
        1.0_f64.min(f64::NAN)
    );
    let m = [1.5, 0.3, 9.9]
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);
    println!("fold(f64::max) 求最大 = {m}");
    let mx = [1.5, 0.3, 9.9].iter().copied().max_by(f64::total_cmp);
    println!("max_by(total_cmp) = {:?}", mx);

    println!("\n== 6. 手写 Ord 的类型 + BinaryHeap（最大堆）==");
    let mut heap = BinaryHeap::new();
    heap.push(Task {
        pri: 1,
        name: "扫地",
    });
    heap.push(Task {
        pri: 9,
        name: "上线",
    });
    heap.push(Task {
        pri: 9,
        name: "修 bug",
    });
    heap.push(Task {
        pri: 5,
        name: "开会",
    });
    // 最大堆：堆顶是 cmp 意义下最「大」的 → pri 大的先出；同 pri 名字小的先出
    while let Some(t) = heap.pop() {
        print!("{}({}) ", t.name, t.pri);
    }
    println!("<- pri 高者先出；同 pri 时 cmp 里名字反向，字典序小的先出");

    println!("\n== 7. Reverse + BinaryHeap：最小堆 ==");
    let mut mh = BinaryHeap::new();
    for x in [5, 1, 8, 3, 2] {
        mh.push(Reverse(x));
    }
    print!("最小堆弹出顺序: ");
    while let Some(Reverse(x)) = mh.pop() {
        print!("{x} ");
    }
    println!();
    // Dijkstra 常见：(Reverse(距离), 节点)
    let mut dj = BinaryHeap::new();
    dj.push((Reverse(7u32), "C"));
    dj.push((Reverse(2), "A"));
    dj.push((Reverse(2), "B"));
    print!("(Reverse(dist), node) 弹出: ");
    while let Some((Reverse(d), n)) = dj.pop() {
        print!("{n}:{d} ");
    }
    println!("<- 同距离时 node 大者先出（元组继续比第二项）");
    println!("peek 不弹出：{:?}", BinaryHeap::from(vec![3, 9, 4]).peek());
    println!(
        "into_sorted_vec = {:?}",
        BinaryHeap::from(vec![3, 9, 4, 1]).into_sorted_vec()
    );

    println!("\n== 8. 迭代器里的比较 ==");
    println!(
        "[1,2,3].iter().cmp([1,2,4].iter()) = {:?}",
        [1, 2, 3].iter().cmp([1, 2, 4].iter())
    );
    println!("is_sorted = {}", [1, 2, 2, 5].is_sorted());
    println!(
        "partial_cmp(f64 切片) = {:?}",
        [1.0, 2.0].partial_cmp(&[1.0, f64::NAN])
    );
    println!(
        "max_by_key 并列取最后一个：{:?}",
        ["aa", "bb", "c"].iter().max_by_key(|s| s.len())
    );
    println!(
        "min_by_key 并列取第一个：{:?}",
        ["aa", "bb", "c", "d"].iter().min_by_key(|s| s.len())
    );
}
