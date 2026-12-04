//! s06 HashSet / BTreeSet / VecDeque / BinaryHeap / LinkedList: 集合运算, 双端队列, 优先队列
//!
//! 运行: `cargo run -p lab --bin s06_collections_sets_deque_heap`
//!
//! 观察输出:
//! - 集合运算 union / intersection / difference / symmetric_difference 以及运算符 `&a | &b`、`&a - &b` 等;
//! - VecDeque 作为环形缓冲区: push/pop 两端 O(1), `as_slices` 能看到内部"断成两段", `make_contiguous` 把它理顺;
//! - BinaryHeap 默认**最大堆**, 用 `Reverse` 变最小堆, 自定义 `Ord` 实现按优先级出队, `peek_mut` 原地改堆顶;
//! - Dijkstra 风格的 (cost, node) 最小堆; LinkedList 为什么几乎没人用。
//!
//! 试着改改:
//! 1. 把 `Task` 的 `impl Ord` 里的 `self.priority.cmp(&other.priority)` 换成 `other.priority.cmp(&self.priority)`,
//!    观察 BinaryHeap 的出队顺序反过来(最小优先)。
//! 2. 去掉 `Task` 的 `impl PartialOrd`, 得到 `E0277`: can't compare `Task` with `Task`
//!    (`Ord` 要求先有 `Eq + PartialOrd`)。
//! 3. 在 `main` 开头加 `let mut h: BinaryHeap<f64> = BinaryHeap::new(); h.push(1.0);`,
//!    得到 `E0599`: the method `push` exists for struct `BinaryHeap<f64>`, but its trait bounds were not satisfied
//!    (`f64: Ord` 不成立; 可以包一层实现了 Ord 的 newtype, 或用 `ordered-float` 之类的 crate)。
//! 4. 在 `section_deque` 开头加 `let e: VecDeque<i32> = VecDeque::new(); println!("{}", e[0]);`, 运行时 panic: `Out of bounds access`;
//!    对比 `e.get(0)` 返回 `None`。
//! 5. 把 HashSet 的迭代结果直接打印(不排序), 多运行几次观察顺序变化(本程序故意先排序)。

use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeSet, BinaryHeap, HashSet, LinkedList, VecDeque};

fn sorted<T: Ord + Clone>(s: &HashSet<T>) -> Vec<T> {
    let mut v: Vec<T> = s.iter().cloned().collect();
    v.sort();
    v
}

fn section_sets() {
    println!("== 1. HashSet / BTreeSet ==");
    let a: HashSet<i32> = HashSet::from([1, 2, 3, 4]);
    let b: HashSet<i32> = [3, 4, 5].into_iter().collect();
    let to_sorted = |it: &mut dyn Iterator<Item = &i32>| {
        let mut v: Vec<i32> = it.copied().collect();
        v.sort();
        v
    };
    println!("union               = {:?}", to_sorted(&mut a.union(&b)));
    println!(
        "intersection        = {:?}",
        to_sorted(&mut a.intersection(&b))
    );
    println!(
        "difference(a-b)     = {:?}",
        to_sorted(&mut a.difference(&b))
    );
    println!(
        "symmetric_difference= {:?}",
        to_sorted(&mut a.symmetric_difference(&b))
    );
    println!("运算符 &a | &b      = {:?}", sorted(&(&a | &b)));
    println!("运算符 &a & &b      = {:?}", sorted(&(&a & &b)));
    println!("运算符 &a - &b      = {:?}", sorted(&(&a - &b)));
    println!("运算符 &a ^ &b      = {:?}", sorted(&(&a ^ &b)));
    let small: HashSet<i32> = HashSet::from([3, 4]);
    let far: HashSet<i32> = HashSet::from([9]);
    println!(
        "is_subset={} is_superset={} is_disjoint={}",
        small.is_subset(&a),
        a.is_superset(&small),
        a.is_disjoint(&far)
    );
    let mut s = HashSet::new();
    println!("insert 新={} 重复={}", s.insert("x"), s.insert("x")); // 返回是否是新元素
    println!(
        "contains={} remove={} remove 再删={}",
        s.contains("x"),
        s.remove("x"),
        s.remove("x")
    );
    println!(
        "replace / take / get: {:?} {:?}",
        s.replace("y"),
        s.take("y")
    );
    let mut dedup = HashSet::new();
    let uniq: Vec<i32> = [3, 1, 3, 2, 1]
        .into_iter()
        .filter(|x| dedup.insert(*x))
        .collect(); // 保序去重
    println!("filter(insert) 保序去重 = {uniq:?}");
    let mut h: HashSet<i32> = (1..=6).collect();
    h.retain(|x| x % 2 == 0);
    let mut ex: Vec<i32> = h.extract_if(|x| *x > 2).collect(); // 1.88+
    ex.sort();
    println!("retain 后 {:?}, extract_if(>2) 取出 {ex:?}", sorted(&h));

    let bs: BTreeSet<i32> = [5, 1, 9, 3, 7].into_iter().collect();
    println!("BTreeSet 有序: {bs:?}");
    println!("first={:?} last={:?}", bs.first(), bs.last());
    println!("range(3..8)={:?}", bs.range(3..8).collect::<Vec<_>>());
    println!(
        "range(..5).next_back()={:?}  range(5..).next()={:?}",
        bs.range(..5).next_back(),
        bs.range(5..).next()
    );
    let mut bs2 = bs.clone();
    println!(
        "pop_first={:?} pop_last={:?} 剩 {bs2:?}",
        bs2.pop_first(),
        bs2.pop_last()
    );
    let other: BTreeSet<i32> = BTreeSet::from([3, 4, 5]);
    println!(
        "交集 {:?} 并集 {:?}",
        bs.intersection(&other).collect::<Vec<_>>(),
        bs.union(&other).collect::<Vec<_>>()
    );
    println!("{:?}", &bs - &other);
}

fn section_deque() {
    println!("\n== 2. VecDeque(环形缓冲区) ==");
    let mut dq: VecDeque<i32> = VecDeque::new();
    dq.push_back(2);
    dq.push_back(3);
    dq.push_front(1);
    dq.push_front(0);
    println!("{dq:?} front={:?} back={:?}", dq.front(), dq.back());
    println!(
        "pop_front={:?} pop_back={:?} 剩 {dq:?}",
        dq.pop_front(),
        dq.pop_back()
    );
    println!("dq[0]={} get(5)={:?}", dq[0], dq.get(5));
    dq.extend([10, 20, 30]);
    println!("extend: {dq:?} contains(&20)={}", dq.contains(&20));
    dq.rotate_left(2);
    println!("rotate_left(2): {dq:?}");
    dq.rotate_right(1);
    println!("rotate_right(1): {dq:?}");
    dq.swap(0, 1);
    dq.insert(1, 99);
    println!("swap + insert(1,99): {dq:?}; remove(1)={:?}", dq.remove(1));
    dq.retain(|x| *x != 10);
    println!("retain(!=10): {dq:?}");
    let drained: Vec<i32> = dq.drain(1..3).collect();
    println!("drain(1..3)={drained:?} 剩 {dq:?}");
    // 制造"回绕": 容量固定, 先 push_back 填满, 再 pop_front 腾出头部, 再 push_back 就绕到底层缓冲区开头
    let mut ring: VecDeque<i32> = VecDeque::with_capacity(4);
    ring.extend([1, 2, 3, 4]);
    ring.pop_front();
    ring.pop_front();
    ring.push_back(5);
    ring.push_back(6);
    println!(
        "as_slices(回绕后) = {:?} (底层可能分成两段)",
        ring.as_slices()
    );
    ring.make_contiguous().sort(); // 理顺成一段后就能当切片用
    println!(
        "make_contiguous().sort() 之后: {:?} as_slices={:?}",
        ring,
        ring.as_slices()
    );
    let v: Vec<i32> = ring.into_iter().collect();
    println!(
        "转 Vec: {v:?}; Vec 转 VecDeque: {:?}",
        VecDeque::from(v.clone())
    );
    let mut win: VecDeque<i32> = VecDeque::with_capacity(3);
    for x in 1..=6 {
        if win.len() == 3 {
            win.pop_front(); // 固定大小滑动窗口
        }
        win.push_back(x);
    }
    println!("滑动窗口(最近 3 个): {win:?}");
    println!(
        "range(1..)={:?} iter().rev()={:?}",
        win.range(1..).collect::<Vec<_>>(),
        win.iter().rev().collect::<Vec<_>>()
    );
    println!("binary_search(有序时)={:?}", win.binary_search(&5));
    println!(
        "pop_front_if(>3)={:?} pop_back_if(>100)={:?}",
        win.pop_front_if(|x| *x > 3),
        win.pop_back_if(|x| *x > 100)
    );
}

#[derive(Debug, PartialEq, Eq)]
struct Task {
    priority: u32,
    name: &'static str,
}

impl Ord for Task {
    fn cmp(&self, other: &Self) -> Ordering {
        // 先比优先级; 优先级相同时按名字倒序, 让同级任务出队顺序确定
        self.priority
            .cmp(&other.priority)
            .then_with(|| other.name.cmp(self.name))
    }
}

impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn section_heap() {
    println!("\n== 3. BinaryHeap ==");
    let mut h = BinaryHeap::new();
    for x in [3, 1, 4, 1, 5, 9, 2, 6] {
        h.push(x);
    }
    println!("peek(最大)={:?} len={}", h.peek(), h.len());
    let mut out = vec![];
    while let Some(x) = h.pop() {
        out.push(x);
    }
    println!("不断 pop 得到降序: {out:?}");
    let mut min_heap = BinaryHeap::new();
    for x in [3, 1, 4, 1, 5] {
        min_heap.push(Reverse(x)); // Reverse 包装颠倒比较 => 最小堆
    }
    println!("最小堆 pop: {:?}", min_heap.pop().map(|Reverse(x)| x));
    println!(
        "into_sorted_vec(升序): {:?}",
        BinaryHeap::from([3, 1, 2]).into_sorted_vec()
    );
    println!(
        "into_vec(任意顺序, 仅用于遍历): len={}",
        BinaryHeap::from([3, 1, 2]).into_vec().len()
    );
    let mut tasks = BinaryHeap::from([
        Task {
            priority: 2,
            name: "写文档",
        },
        Task {
            priority: 9,
            name: "修线上 bug",
        },
        Task {
            priority: 2,
            name: "喝水",
        },
        Task {
            priority: 5,
            name: "开会",
        },
    ]);
    while let Some(t) = tasks.pop() {
        print!("[{} {}] ", t.priority, t.name);
    }
    println!();
    let mut top = BinaryHeap::from([5, 8, 2]);
    if let Some(mut m) = top.peek_mut() {
        *m = 1; // 修改堆顶; 离开作用域时自动重新下沉
    }
    println!("peek_mut 改堆顶为 1 后 peek = {:?}", top.peek());
    println!(
        "PeekMut::pop 弹出: {:?}",
        top.peek_mut()
            .map(std::collections::binary_heap::PeekMut::pop)
    );
    let mut a = BinaryHeap::from([1, 2]);
    let mut b = BinaryHeap::from([10, 20]);
    a.append(&mut b);
    println!(
        "append 后 len={} b.len={} 最大 {:?}",
        a.len(),
        b.len(),
        a.peek()
    );
    a.retain(|x| x % 2 == 0);
    println!("retain 偶数 -> sorted {:?}", a.into_sorted_vec());
    // top-k: 维持大小为 k 的最小堆
    let k = 3;
    let mut topk: BinaryHeap<Reverse<i32>> = BinaryHeap::with_capacity(k + 1);
    for x in [5, 1, 9, 3, 7, 8, 2] {
        topk.push(Reverse(x));
        if topk.len() > k {
            topk.pop(); // 弹掉当前最小的
        }
    }
    let mut res: Vec<i32> = topk.into_iter().map(|Reverse(x)| x).collect();
    res.sort_unstable_by(|a, b| b.cmp(a));
    println!("top-3 = {res:?}");
    // Dijkstra 骨架: (距离, 节点) + Reverse
    let edges: [(usize, usize, u32); 5] = [(0, 1, 4), (0, 2, 1), (2, 1, 2), (1, 3, 1), (2, 3, 5)];
    let mut dist = [u32::MAX; 4];
    dist[0] = 0;
    let mut pq = BinaryHeap::from([Reverse((0u32, 0usize))]);
    while let Some(Reverse((d, u))) = pq.pop() {
        if d > dist[u] {
            continue;
        }
        for &(_, to, w) in edges.iter().filter(|e| e.0 == u) {
            let nd = d + w;
            if nd < dist[to] {
                dist[to] = nd;
                pq.push(Reverse((nd, to)));
            }
        }
    }
    println!("Dijkstra 最短距离 = {dist:?}");
}

fn section_list() {
    println!("\n== 4. LinkedList(几乎不用) ==");
    let mut l: LinkedList<i32> = LinkedList::new();
    l.push_back(2);
    l.push_back(3);
    l.push_front(1);
    println!(
        "{l:?} front={:?} back={:?} len={}",
        l.front(),
        l.back(),
        l.len()
    );
    let mut tail = l.split_off(1); // 从下标 1 处断开
    println!("split_off(1): {l:?} | {tail:?}");
    l.append(&mut tail); // O(1) 拼接
    println!("append: {l:?}, tail={tail:?}");
    println!(
        "contains(&2)={} 迭代={:?}",
        l.contains(&2),
        l.iter().collect::<Vec<_>>()
    );
    println!(
        "没有按下标访问 l[i]; 中间插入/删除需要先 O(n) 找到位置, 这与 Vec 一样慢且缓存更差 -> 绝大多数场景选 Vec/VecDeque"
    );
}

fn main() {
    section_sets();
    section_deque();
    section_heap();
    section_list();
}
