//! s04 Vec<T> 全方法巡礼: 增删改查 / 容量 / 排序去重 / iter vs into_iter vs drain / retain vs extract_if
//!
//! 运行: `cargo run -p lab --bin s04_vec_slice_array`
//!
//! 观察输出:
//! - capacity 的增长轨迹(0 → 4 → 8 → 16, 具体倍数是实现细节, 但"摊还 O(1)"是保证);
//! - remove(有序, O(n)) vs swap_remove(O(1) 但打乱顺序); drain / split_off / truncate / retain / extract_if 对原 Vec 的不同影响;
//! - sort / sort_unstable / sort_by_key / sort_by_cached_key / dedup 的组合; 浮点排序必须用 `total_cmp` 或 `partial_cmp`;
//! - iter() / iter_mut() / into_iter() / drain(..) 三种遍历后原 Vec 还剩什么。
//!
//! 试着改改:
//! 1. 在 `section_iteration` 里 `for s in v2 { .. }` 之后加一行 `println!("{v2:?}");`, 得到 `E0382`: borrow of moved value: `v2`
//!    (`for s in v2` 等价于 `v2.into_iter()`, 消耗了 v2)。
//! 2. 在 `section_borrowck` 开头把 `let first = v[0];` 改成 `let first = &v[0];`, 并在 `v.push(..)` 后继续使用 `first`,
//!    得到 `E0502`: cannot borrow `v` as mutable because it is also borrowed as immutable
//!    (push 可能触发重新分配, 让 first 悬垂)。
//! 3. 在 `section_sort` 里加 `let mut bad = vec![2.5, 1.0]; bad.sort();`, 得到 `E0277`: the trait bound `{float}: Ord` is not satisfied (类型确定后是 `f64: Ord`)
//!    (浮点只有 PartialOrd; 请用 `sort_by(f64::total_cmp)`)。
//! 4. 在 `section_lookup` 末尾加 `println!("{}", v[10]);`, 运行时 panic: `index out of bounds: the len is 8 but the index is 10`;
//!    对比 `v.get(10)` 返回 `None`。
//! 5. 把 `section_retain_drain` 里 "sort + dedup" 一段的 `d.sort();` 去掉, 观察 dedup 只去掉"相邻"重复, 结果仍含重复项。

// 本演示故意用 vec! 与 drain(..).collect() 展示 Vec 的 API, 真实代码里 clippy 的建议(数组 / mem::take)往往更好。
#![allow(clippy::useless_vec, clippy::drain_collect)]

fn section_create() {
    println!("== 1. 创建 ==");
    let a: Vec<i32> = Vec::new();
    let b = vec![1, 2, 3];
    let c = vec![0u8; 4]; // 重复 n 次(元素需 Clone)
    let d: Vec<i32> = (1..=5).collect();
    let e = Vec::from([1, 2, 3]);
    let f: Vec<char> = "abc".chars().collect();
    let g = Vec::<String>::with_capacity(10);
    let h: Vec<i32> = b.iter().map(|x| x * 10).collect();
    println!("{a:?} {b:?} {c:?} {d:?} {e:?} {f:?} {} {h:?}", g.capacity());
    let rows = vec![vec![0; 3]; 2]; // 二维: 内层 Vec 被 clone
    println!("{rows:?}");
    println!(
        "vec![[]; n] 的坑: vec![Vec::new(); 2] 里每个元素是独立 clone: {:?}",
        vec![Vec::<i32>::new(); 2]
    );
}

fn section_capacity() {
    println!("\n== 2. 容量 ==");
    let mut v: Vec<i32> = Vec::new();
    let mut last = v.capacity();
    print!("capacity 变化: {last}");
    for i in 0..40 {
        v.push(i);
        if v.capacity() != last {
            last = v.capacity();
            print!(" -> {last}(len={})", v.len());
        }
    }
    println!();
    v.truncate(3);
    println!(
        "truncate(3) 后 len={} cap>=40: {}",
        v.len(),
        v.capacity() >= 40
    );
    v.shrink_to_fit();
    println!("shrink_to_fit 后 cap={}", v.capacity());
    v.reserve(100);
    println!("reserve(100) 后 cap>=103: {}", v.capacity() >= 103);
    let mut w = Vec::with_capacity(5);
    w.extend([1, 2, 3]);
    println!("with_capacity(5): len={} cap={}", w.len(), w.capacity());
    w.shrink_to(4);
    println!("shrink_to(4): cap={}", w.capacity());
    let boxed: Box<[i32]> = w.into_boxed_slice(); // 丢掉多余容量, 变成定长堆切片
    println!("into_boxed_slice: {boxed:?} len={}", boxed.len());
    let back: Vec<i32> = boxed.into_vec();
    println!("into_vec: {back:?}");
}

fn section_add_remove() {
    println!("\n== 3. 增删 ==");
    let mut v = vec![10, 20, 30];
    v.push(40);
    v.insert(1, 15); // O(n): 后面的元素整体右移
    println!("push/insert: {v:?}");
    println!("pop = {:?}, 现在 {v:?}", v.pop());
    println!("remove(1) = {}, 现在 {v:?}", v.remove(1)); // O(n), 保持顺序
    let mut w = vec![1, 2, 3, 4, 5];
    println!(
        "swap_remove(1) = {}, 现在 {w:?} (最后一个元素补到空位, 顺序被打乱)",
        w.swap_remove(1)
    );
    w.truncate(2);
    println!("truncate(2): {w:?}");
    w.clear();
    println!("clear: {w:?}");
    let mut x = vec![1, 2, 3];
    x.extend([4, 5]);
    x.extend_from_slice(&[6, 7]);
    x.extend(vec![8].iter()); // &i32 也行(Copy 类型的 Extend<&T>)
    println!("extend*: {x:?}");
    let mut y = vec![100, 200];
    x.append(&mut y); // 把 y 搬空
    println!("append: {x:?}, y={y:?}");
    let tail = x.split_off(7);
    println!("split_off(7): {x:?} | {tail:?}");
    x.extend_from_within(..2);
    println!("extend_from_within(..2): {x:?}");
    let mut z = vec![1, 2];
    z.resize(5, 0);
    println!("resize(5, 0): {z:?}");
    z.resize_with(7, Default::default);
    println!("resize_with: {z:?}");
    z.resize(2, 0);
    println!("缩小 resize(2): {z:?}");
    let mut p = vec![1, 2, 3, 4];
    println!(
        "pop_if(偶数)={:?} pop_if(偶数)={:?} 剩 {p:?}",
        p.pop_if(|x| *x % 2 == 0),
        p.pop_if(|x| *x % 2 == 0)
    );
    let m = p.push_mut(9); // 1.95+: push 并返回 &mut T
    *m += 1;
    println!("push_mut: {p:?}");
}

fn section_lookup() {
    println!("\n== 4. 查找 ==");
    let v = vec![3, 1, 4, 1, 5, 9, 2, 6];
    println!(
        "first={:?} last={:?} get(2)={:?} get(99)={:?}",
        v.first(),
        v.last(),
        v.get(2),
        v.get(99)
    );
    println!("get(1..3)={:?} get(5..99)={:?}", v.get(1..3), v.get(5..99));
    println!(
        "contains(&4)={} starts_with(&[3,1])={}",
        v.contains(&4),
        v.starts_with(&[3, 1])
    );
    println!(
        "iter().position(==1)={:?} rposition={:?}",
        v.iter().position(|&x| x == 1),
        v.iter().rposition(|&x| x == 1)
    );
    println!(
        "iter().max()={:?} min()={:?}",
        v.iter().max(),
        v.iter().min()
    );
    println!("len={} is_empty={}", v.len(), v.is_empty());
    println!(
        "&v[2..5]={:?} &v[..2]={:?} &v[6..]={:?}",
        &v[2..5],
        &v[..2],
        &v[6..]
    );
    if let [first, .., last] = v.as_slice() {
        println!("切片模式: first={first} last={last}");
    }
    if let [a, b, rest @ ..] = &v[..] {
        println!("切片模式: a={a} b={b} rest={rest:?}");
    }
}

fn section_retain_drain() {
    println!("\n== 5. 过滤/抽取: retain vs retain_mut vs extract_if vs drain vs dedup ==");
    let mut v: Vec<i32> = (1..=10).collect();
    v.retain(|x| x % 2 == 0);
    println!("retain(偶数)      : {v:?}");
    let mut v: Vec<i32> = (1..=10).collect();
    v.retain_mut(|x| {
        *x *= 10; // 可以在过滤的同时修改
        *x > 30
    });
    println!("retain_mut(*10,>30): {v:?}");
    let mut v: Vec<i32> = (1..=10).collect();
    let evens: Vec<i32> = v.extract_if(.., |x| *x % 2 == 0).collect(); // 1.87+: 取出满足条件的, 剩下的留在原 Vec
    println!("extract_if(偶数)  : 取出 {evens:?}, 剩 {v:?}");
    let mut v: Vec<i32> = (1..=10).collect();
    let mid: Vec<i32> = v.drain(2..5).collect(); // 按"区间"取出
    println!("drain(2..5)       : 取出 {mid:?}, 剩 {v:?}");
    let all: Vec<i32> = v.drain(..).collect();
    println!(
        "drain(..)         : 取出 {all:?}, v={v:?}, cap 仍保留={}",
        v.capacity() > 0
    );
    let mut d = vec![1, 1, 2, 2, 2, 3, 1, 1];
    d.dedup();
    println!("dedup(只去相邻)   : {d:?}");
    let mut d = vec![3, 1, 3, 2, 1, 2];
    d.sort();
    d.dedup();
    println!("sort + dedup      : {d:?}");
    let mut words = vec!["apple", "avocado", "banana", "blueberry", "cherry"];
    words.dedup_by_key(|w| w.chars().next().unwrap());
    println!("dedup_by_key(首字母): {words:?}");
    let mut s = vec![1, 2, 3, 4, 5];
    let removed: Vec<i32> = s.splice(1..3, [20, 30, 40]).collect(); // 替换区间, 返回被换掉的
    println!("splice(1..3, [20,30,40]): 换下 {removed:?}, 现在 {s:?}");
}

fn section_sort() {
    println!("\n== 6. 排序家族 ==");
    let mut v = vec![5, 3, 8, 1, 9, 2];
    v.sort();
    println!("sort(稳定)            : {v:?}");
    v.sort_by(|a, b| b.cmp(a));
    println!("sort_by(降序)         : {v:?}");
    v.sort_unstable();
    println!("sort_unstable(更快)   : {v:?}");
    v.sort_unstable_by_key(|x| std::cmp::Reverse(*x));
    println!("sort_unstable_by_key(Reverse): {v:?}");
    let mut people = vec![("bob", 25), ("alice", 30), ("carol", 25), ("dave", 30)];
    people.sort_by_key(|p| p.1); // 稳定: 同龄人保持原来的相对顺序
    println!("sort_by_key(年龄) 稳定: {people:?}");
    people.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    println!("先年龄降序, 再名字升序 : {people:?}");
    let mut names = vec!["bb", "a", "ccc", "dd"];
    names.sort_by_cached_key(|s| s.len().to_string()); // key 计算昂贵时只算一次
    println!("sort_by_cached_key    : {names:?}");
    let mut fs = vec![2.5, -1.0, 9.75, 0.0];
    fs.sort_by(|a, b| a.partial_cmp(b).unwrap()); // 有 NaN 会 panic
    println!("f64 partial_cmp       : {fs:?}");
    let mut fs = vec![2.5, f64::NAN, -1.0];
    fs.sort_by(f64::total_cmp); // 全序: NaN 排在最后, 不 panic
    println!("f64 total_cmp(含 NaN)  : {fs:?}");
    println!(
        "is_sorted={} / {}",
        [1, 2, 2, 3].is_sorted(),
        [3, 1].is_sorted()
    );
    v.reverse();
    println!("reverse: {v:?}");
    println!("最大的 3 个(select_nth): {:?}", {
        let mut t = vec![5, 3, 8, 1, 9, 2];
        t.select_nth_unstable_by(2, |a, b| b.cmp(a)); // 第 3 大放到下标 2, 前面都不小于它
        let mut top = t[..3].to_vec();
        top.sort_by(|a, b| b.cmp(a));
        top
    });
    let sorted = [1, 3, 5, 7];
    println!(
        "binary_search(5)={:?} (4)={:?} partition_point(<4)={}",
        sorted.binary_search(&5),
        sorted.binary_search(&4),
        sorted.partition_point(|&x| x < 4)
    );
}

fn section_iteration() {
    println!("\n== 7. 三种遍历: iter / iter_mut / into_iter / drain ==");
    let mut v = vec![1, 2, 3];
    for x in v.iter() {
        print!("&{x} ");
    }
    for x in v.iter_mut() {
        *x *= 10;
    }
    for x in &v {
        print!("&{x} "); // `for x in &v` 等价 v.iter()
    }
    for x in &mut v {
        *x += 1; // `for x in &mut v` 等价 v.iter_mut()
    }
    println!("-> {v:?}");
    for (i, x) in v.iter().enumerate().rev() {
        print!("[{i}]={x} ");
    }
    println!();
    let drained: Vec<i32> = v.drain(..).collect();
    println!("drain 后 v={v:?}(还能用), drained={drained:?}");
    let v2 = vec![String::from("a"), String::from("b")];
    for s in v2 {
        print!("拿到所有权 {s} "); // 消耗 v2
    }
    println!();
    let v3 = vec![1, 2, 3];
    let doubled: Vec<i32> = v3.iter().map(|x| x * 2).collect();
    let total: i32 = v3.iter().sum();
    println!("{doubled:?} {total} v3 仍在: {v3:?}");
    let nested = vec![vec![1, 2], vec![3], vec![]];
    println!(
        "concat={:?} flatten={:?}",
        nested.concat(),
        nested.iter().flatten().collect::<Vec<_>>()
    );
    let nested2: Vec<[i32; 2]> = vec![[1, 2], [3, 4]];
    println!("into_flattened={:?}", nested2.into_flattened());
}

fn section_borrowck() {
    println!("\n== 8. 借用检查与 Vec ==");
    let mut v = vec![1, 2, 3];
    let first = v[0]; // Copy 出来, 不借用
    v.push(first + 10);
    println!("{v:?}");
    let (left, right) = v.split_at_mut(2); // 同时拿两段可变引用
    left[0] += right[0];
    println!("split_at_mut 后: {v:?}");
    v.swap(0, 1);
    println!("swap(0,1): {v:?}");
    if let Ok([a, b]) = v.get_disjoint_mut([0, 3]) {
        std::mem::swap(a, b); // 1.86+: 一次借出多个不重叠下标
    }
    println!("get_disjoint_mut + mem::swap: {v:?}");
    let last = v.last_mut().unwrap();
    *last = 0;
    println!("last_mut: {v:?}");
    let leaked: &'static mut [i32] = v.leak(); // 故意泄漏, 拿到 'static 切片
    leaked[0] = 7;
    println!("leak -> {leaked:?}");
}

fn main() {
    section_create();
    section_capacity();
    section_add_remove();
    section_lookup();
    section_retain_drain();
    section_sort();
    section_iteration();
    section_borrowck();
}
