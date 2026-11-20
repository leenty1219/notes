//! # c08_other_collections —— VecDeque / BinaryHeap / LinkedList / HashSet / BTreeSet / BTreeMap
//!
//! 运行:`cargo run -p lab --bin c08_other_collections`
//!
//! 对应文档:docs/ch08-collections.md 的「其他标准库集合」「怎么选集合」两节。
//!
//! ## 观察什么
//! - `VecDeque` 两端 O(1);`BinaryHeap` 默认是**大顶堆**,要小顶堆用 `Reverse`。
//! - 集合运算:并 / 交 / 差 / 对称差,既有方法形式也有 `&a | &b` 运算符形式。
//! - `BTreeMap::range` 做区间查询;`BTreeSet` 天然有序。
//! - 最后一步用同一批数据对比几种集合的"查找 10000 次"耗时(**数字每台机器不同,只看量级关系**)。
//!
//! ## 试着改改
//! 1. 把 `BinaryHeap<Task>` 的 `Ord` 实现里 `other.priority.cmp(...)` 与 `self...` 互换,看谁先弹出。
//! 2. 对 `BinaryHeap<f64>` 调 push,看 **E0277**(f64 不是 Ord)。
//! 3. 把 `BTreeMap::range(10..20)` 改成 `range(20..10)`,运行时 panic:`range start is greater than range end`。
//! 4. 把 `LinkedList` 的 push_back 次数调到 1_000_000,再和 `VecDeque` 对比耗时。
// 演示用:这里故意用 vec!/push 等写法来展示 API,所以关掉对应的 clippy 提示
#![allow(clippy::useless_vec)]

use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashSet, LinkedList, VecDeque};
use std::time::Instant;

fn main() {
    step_vecdeque();
    step_binary_heap();
    step_custom_heap();
    step_linked_list();
    step_sets();
    step_btree_set();
    step_btree_map();
    step_bench();
}

fn step_vecdeque() {
    println!("【步骤 1】VecDeque:环形缓冲区,两端 O(1)");
    let mut q: VecDeque<i32> = VecDeque::new();
    q.push_back(1);
    q.push_back(2);
    q.push_front(0);
    println!("  push_back,push_front: {q:?}");
    println!(
        "  pop_front={:?} pop_back={:?} 剩下 {q:?}",
        q.pop_front(),
        q.pop_back()
    );

    // 当作队列(FIFO):push_back + pop_front —— BFS 的标准写法
    let mut queue = VecDeque::from([1, 2, 3]);
    while let Some(x) = queue.pop_front() {
        if x < 3 {
            queue.push_back(x + 10); // 边处理边入队
        }
        print!("  处理 {x}");
    }
    println!();

    // 随机访问:支持下标,但内存是"两段",所以不能直接当 &[T]
    let mut d: VecDeque<i32> = (1..=5).collect();
    d.rotate_left(2);
    println!("  rotate_left(2) : {d:?},d[0]={}", d[0]);
    d.make_contiguous().sort(); // 想要切片:先 make_contiguous
    println!("  make_contiguous().sort(): {d:?}");
    let (a, b) = d.as_slices(); // 或者直接看两段
    println!("  as_slices: {a:?} + {b:?}");

    // 固定大小的"最近 N 条"窗口
    let mut recent: VecDeque<&str> = VecDeque::with_capacity(3);
    for line in ["l1", "l2", "l3", "l4", "l5"] {
        if recent.len() == 3 {
            recent.pop_front();
        }
        recent.push_back(line);
    }
    println!("  最近 3 条: {recent:?}");
}

fn step_binary_heap() {
    println!("【步骤 2】BinaryHeap:优先队列(默认大顶堆)");
    let mut heap = BinaryHeap::from([3, 1, 4, 1, 5, 9, 2, 6]);
    println!("  peek = {:?}(最大值,O(1))", heap.peek());
    print!("  依次 pop(降序): ");
    while let Some(x) = heap.pop() {
        print!("{x} ");
    }
    println!();

    // 小顶堆:用 Reverse 包一层,颠倒比较
    let mut min_heap = BinaryHeap::new();
    for x in [3, 1, 4, 1, 5] {
        min_heap.push(Reverse(x));
    }
    let Reverse(smallest) = min_heap.pop().unwrap();
    println!("  小顶堆 pop = {smallest}");

    // into_sorted_vec:升序排好的 Vec(消耗堆)
    let h = BinaryHeap::from([5, 2, 8, 1]);
    println!("  into_sorted_vec = {:?}", h.into_sorted_vec());

    // 元组按字典序比较:(优先级, 名字)
    let mut h2 = BinaryHeap::new();
    h2.push((2, "写文档"));
    h2.push((5, "修 bug"));
    h2.push((1, "喝水"));
    println!("  最高优先级: {:?}", h2.pop());

    // top-k:维护一个大小为 k 的小顶堆
    let data = [7, 2, 9, 4, 6, 1, 8];
    let k = 3;
    let mut top: BinaryHeap<Reverse<i32>> = BinaryHeap::new();
    for x in data {
        top.push(Reverse(x));
        if top.len() > k {
            top.pop(); // 弹出当前最小的
        }
    }
    let mut res: Vec<i32> = top.into_iter().map(|Reverse(x)| x).collect();
    res.sort_unstable_by(|a, b| b.cmp(a));
    println!("  top-{k} of {data:?} = {res:?}");
}

#[derive(Debug, PartialEq, Eq)]
struct Task {
    priority: u32,
    name: &'static str,
}

// BinaryHeap 要求 Ord。先比 priority;priority 相同按名字倒序,使输出可预期
impl Ord for Task {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority
            .cmp(&other.priority)
            .then_with(|| other.name.cmp(self.name))
    }
}
impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other)) // 约定:PartialOrd 直接转调 Ord,保持一致
    }
}

fn step_custom_heap() {
    println!("【步骤 3】自定义 Ord 的任务队列");
    let mut heap = BinaryHeap::new();
    heap.push(Task {
        priority: 1,
        name: "C 低",
    });
    heap.push(Task {
        priority: 3,
        name: "A 高",
    });
    heap.push(Task {
        priority: 3,
        name: "B 高",
    });
    heap.push(Task {
        priority: 2,
        name: "D 中",
    });
    while let Some(t) = heap.pop() {
        println!("  执行 [{}] {}", t.priority, t.name);
    }
}

fn step_linked_list() {
    println!("【步骤 4】LinkedList:标准库有,但几乎不用");
    let mut l: LinkedList<i32> = LinkedList::new();
    l.push_back(2);
    l.push_back(3);
    l.push_front(1);
    println!("  {l:?},len={}", l.len());
    let mut other = LinkedList::from([10, 20]);
    l.append(&mut other); // O(1) 拼接 —— 它唯一真正的优势
    println!("  append 后: {l:?}");
    // 缺点:每个节点单独堆分配、缓存不友好、不支持下标;
    // 想"两端高效"用 VecDeque;想中间插入频繁,通常先重新考虑数据结构。
    // 官方文档原话大意:"几乎总是用 Vec 或 VecDeque 更快"。
}

fn step_sets() {
    println!("【步骤 5】HashSet:不重复的元素集合 + 集合运算");
    let a: HashSet<i32> = [1, 2, 3, 4].into_iter().collect();
    let b: HashSet<i32> = HashSet::from([3, 4, 5, 6]);
    // 方法形式返回迭代器(惰性)
    let sorted = |it: &mut dyn Iterator<Item = &i32>| {
        let mut v: Vec<_> = it.copied().collect();
        v.sort_unstable();
        v
    };
    println!("  并集 union        : {:?}", sorted(&mut a.union(&b)));
    println!(
        "  交集 intersection : {:?}",
        sorted(&mut a.intersection(&b))
    );
    println!(
        "  差集 difference   : {:?}(在 a 不在 b)",
        sorted(&mut a.difference(&b))
    );
    println!(
        "  对称差 symmetric  : {:?}",
        sorted(&mut a.symmetric_difference(&b))
    );
    // 运算符形式返回新的 HashSet(元素会 clone)
    let u = &a | &b;
    let i = &a & &b;
    println!("  运算符 |,& 的大小 : {} {}", u.len(), i.len());
    println!("  is_subset         : {}", HashSet::from([3]).is_subset(&a));
    println!(
        "  is_disjoint       : {}",
        a.is_disjoint(&HashSet::from([9]))
    );
    let mut s = HashSet::new();
    println!(
        "  insert 新元素 -> {},重复 -> {}",
        s.insert("x"),
        s.insert("x")
    );
    println!(
        "  contains/remove   : {} {}",
        s.contains("x"),
        s.remove("x")
    );
    // 去重的最常见用法
    let dup = vec![3, 1, 3, 2, 1];
    let uniq: HashSet<_> = dup.iter().collect();
    println!("  去重后元素个数    : {}", uniq.len());
    // 保持首次出现顺序的去重
    let mut seen = HashSet::new();
    let ordered_uniq: Vec<_> = dup.iter().filter(|x| seen.insert(**x)).collect();
    println!("  保序去重          : {ordered_uniq:?}");
}

fn step_btree_set() {
    println!("【步骤 6】BTreeSet:有序集合");
    let s: BTreeSet<i32> = [5, 1, 9, 3, 7].into_iter().collect();
    println!("  自动有序          : {s:?}");
    println!("  first/last        : {:?} {:?}", s.first(), s.last());
    println!(
        "  range(3..8)       : {:?}",
        s.range(3..8).collect::<Vec<_>>()
    );
    println!(
        "  range(..=5).next_back(): {:?}(<=5 的最大值)",
        s.range(..=5).next_back()
    );
    println!(
        "  range(6..).next() : {:?}(>=6 的最小值)",
        s.range(6..).next()
    );
    let t: BTreeSet<i32> = [3, 4, 5].into();
    println!(
        "  交集              : {:?}",
        s.intersection(&t).collect::<Vec<_>>()
    );
}

fn step_btree_map() {
    println!("【步骤 7】BTreeMap:有序 map,区间查询");
    let mut m = BTreeMap::new();
    for (k, v) in [(5, "e"), (1, "a"), (3, "c"), (9, "i"), (7, "g"), (11, "k")] {
        m.insert(k, v);
    }
    println!("  遍历(升序)       : {m:?}");
    println!(
        "  range(3..9)       : {:?}",
        m.range(3..9).collect::<Vec<_>>()
    );
    println!(
        "  range(..=5)       : {:?}",
        m.range(..=5).collect::<Vec<_>>()
    );
    println!("  最大 <= 8 的键    : {:?}", m.range(..=8).next_back());
    println!("  最小 >= 8 的键    : {:?}", m.range(8..).next());
    println!("  first_key_value   : {:?}", m.first_key_value());
    println!("  pop_last          : {:?}", m.pop_last());
    let upper = m.split_off(&5); // >= 5 的部分被拆出去
    println!("  split_off(&5)     : 低 {m:?} 高 {upper:?}");
    // range_mut:区间内就地修改
    let mut scores: BTreeMap<u32, u32> = (1..=5).map(|i| (i, i * 10)).collect();
    for (_, v) in scores.range_mut(2..=3) {
        *v += 1;
    }
    println!("  range_mut(2..=3)+1: {scores:?}");
    // 典型用途:时间线 / 价格档位 / 日志按时间戳查找
    use std::ops::Bound::{Excluded, Unbounded};
    let after_3 = scores.range((Excluded(3), Unbounded)).next();
    println!("  严格大于 3 的第一个: {after_3:?}");
}

fn step_bench() {
    println!("【步骤 8】粗略对比:在 10_000 个整数里做 10_000 次查找");
    let n = 10_000_u32;
    let vec: Vec<u32> = (0..n).collect();
    let hs: HashSet<u32> = vec.iter().copied().collect();
    let bs: BTreeSet<u32> = vec.iter().copied().collect();

    let probes: Vec<u32> = (0..n)
        .map(|i| i.wrapping_mul(2_654_435_761) % (n * 2))
        .collect();

    let t = Instant::now();
    let c1 = probes.iter().filter(|p| vec.contains(p)).count(); // O(n)
    let d1 = t.elapsed();

    let t = Instant::now();
    let c2 = probes
        .iter()
        .filter(|p| vec.binary_search(p).is_ok())
        .count(); // O(log n)
    let d2 = t.elapsed();

    let t = Instant::now();
    let c3 = probes.iter().filter(|p| hs.contains(p)).count(); // O(1) 平均
    let d3 = t.elapsed();

    let t = Instant::now();
    let c4 = probes.iter().filter(|p| bs.contains(p)).count(); // O(log n)
    let d4 = t.elapsed();

    assert!(c1 == c2 && c2 == c3 && c3 == c4);
    println!("  命中数都是 {c1}");
    println!("  Vec::contains(线性)      : {d1:?}");
    println!("  Vec::binary_search       : {d2:?}");
    println!("  HashSet::contains        : {d3:?}");
    println!("  BTreeSet::contains       : {d4:?}");
    println!(
        "  (debug 构建会放大差距;用 `cargo run --release -p lab --bin c08_other_collections` 再比)"
    );
}
