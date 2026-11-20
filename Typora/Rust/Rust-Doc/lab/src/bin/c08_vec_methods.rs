//! # c08_vec_methods —— Vec 的方法大全:容量、增删改、批量操作
//!
//! 运行:`cargo run -p lab --bin c08_vec_methods`
//!
//! 对应文档:docs/ch08-collections.md 的「Vec 常用方法」一节。
//!
//! ## 观察什么
//! - 容量(capacity)的增长轨迹:每次装满就翻倍(具体起点由标准库实现决定,别写死)。
//! - `remove` 保持顺序但 O(n);`swap_remove` 不保持顺序但 O(1)。
//! - `drain` / `splice` / `split_off` / `retain` / `extract_if` 这些"批量"方法返回什么。
//!
//! ## 试着改改
//! 1. 把 `Vec::with_capacity(10)` 改成 `Vec::new()`,看容量轨迹差别;
//!    再把 `shrink_to_fit` 之前加 `v.reserve(1000)`,看 capacity 的变化。
//! 2. 把 `v.remove(10)` 之类越界下标放进去,会 panic:
//!    `removal index (is 10) should be < len (is N)`。
//! 3. 在 `step_drain` 里 `let d = v.drain(1..3);` 之后、`d` 还活着时读 `v.len()`,
//!    编译器报 **E0502**:drain 持有对 v 的可变借用。
//! 4. 给 `dedup` 的输入换成 `[1, 2, 1, 2]`,体会它**只去掉相邻重复**(不是集合去重)。
// 演示用:这里故意用 vec!/push 等写法来展示 API,所以关掉对应的 clippy 提示
#![allow(clippy::useless_vec)]

fn main() {
    step_capacity();
    step_insert_remove();
    step_truncate_clear();
    step_drain_splice();
    step_retain_dedup();
    step_extend_append();
    step_misc();
}

fn step_capacity() {
    println!("【步骤 1】len 与 capacity");
    let mut v: Vec<i32> = Vec::new();
    println!("  new            : len={} cap={}", v.len(), v.capacity());
    let mut last_cap = v.capacity();
    for i in 0..20 {
        v.push(i);
        if v.capacity() != last_cap {
            // 只在容量变化时打印:能看到"扩容 = 重新分配 + 搬家"发生了几次
            println!(
                "  push 第 {:>2} 个   : len={} cap={} (扩容)",
                i + 1,
                v.len(),
                v.capacity()
            );
            last_cap = v.capacity();
        }
    }

    // 提前知道大小:一次分配到位,避免多次扩容
    let mut w: Vec<i32> = Vec::with_capacity(10);
    println!(
        "  with_capacity(10): len={} cap>=10 ? {}",
        w.len(),
        w.capacity() >= 10
    );
    w.extend(0..3);
    w.reserve(100); // 保证至少还能再放 100 个而不扩容
    println!("  reserve(100) 后  : cap>=103 ? {}", w.capacity() >= 103);
    w.shrink_to_fit(); // 尽量把多余容量还给分配器(是"请求",不保证精确)
    println!("  shrink_to_fit 后 : len={} cap={}", w.len(), w.capacity());
    w.clear();
    println!("  clear 不还容量    : len={} cap={}", w.len(), w.capacity());
}

fn step_insert_remove() {
    println!("【步骤 2】insert / remove / swap_remove / pop");
    let mut v = vec!['a', 'b', 'c', 'd', 'e'];
    v.insert(1, 'X'); // 在下标 1 插入,后面的全部右移:O(n)
    println!("  insert(1,'X')   : {v:?}");
    let removed = v.remove(0); // 删除并返回,后面的全部左移:O(n)
    println!("  remove(0)={removed:?}  : {v:?}");
    let removed = v.swap_remove(0); // 用最后一个元素顶替空位:O(1),但顺序被打乱
    println!("  swap_remove(0)={removed:?}: {v:?}  <- 注意 'e' 跑到了最前面");
    // pop_if (Rust 1.86 起稳定):条件满足才弹出最后一个
    let popped = v.pop_if(|last| *last == 'd');
    println!("  pop_if(==d)     : {popped:?} -> {v:?}");
    let popped = v.pop_if(|last| *last == 'z');
    println!("  pop_if(==z)     : {popped:?} -> {v:?}");
}

fn step_truncate_clear() {
    println!("【步骤 3】truncate / clear / resize");
    let mut v = vec![1, 2, 3, 4, 5, 6];
    v.truncate(4); // 只保留前 4 个;比 len 大则什么也不做
    println!("  truncate(4)      : {v:?}");
    v.resize(6, 0); // 变长就用给定值补齐,变短就截断
    println!("  resize(6, 0)     : {v:?}");
    v.resize_with(8, Default::default);
    println!("  resize_with(8)   : {v:?}");
    v.clear();
    println!("  clear            : {v:?} is_empty={}", v.is_empty());
}

fn step_drain_splice() {
    println!("【步骤 4】drain / split_off / splice / extract_if");
    let mut v: Vec<i32> = (1..=8).collect();
    // drain(range):把区间内的元素"抽走"成为迭代器;迭代器 drop 后 Vec 才恢复可用
    let drained: Vec<i32> = v.drain(2..5).collect();
    println!("  drain(2..5)      : 抽走 {drained:?},剩下 {v:?}");

    // split_off(at):从 at 处一分为二,返回后半截(新 Vec)
    let tail = v.split_off(3);
    println!("  split_off(3)     : 前 {v:?},后 {tail:?}");

    // splice(range, 新迭代器):用新元素替换区间,返回被替换掉的旧元素
    let mut s = vec![1, 2, 3, 4, 5];
    let old: Vec<i32> = s.splice(1..3, [20, 30, 40]).collect();
    println!("  splice(1..3,..)  : 换下 {old:?},结果 {s:?}");

    // extract_if (Rust 1.87 起稳定):按条件"摘走"元素并返回,不满足的留下
    let mut e: Vec<i32> = (1..=10).collect();
    let evens: Vec<i32> = e.extract_if(.., |x| *x % 2 == 0).collect();
    println!("  extract_if(偶数) : 摘走 {evens:?},剩下 {e:?}");
}

fn step_retain_dedup() {
    println!("【步骤 5】retain / dedup");
    let mut v = vec![1, 2, 3, 4, 5, 6, 7, 8];
    v.retain(|x| x % 3 != 0); // 保留"返回 true"的元素
    println!("  retain(非3倍数)  : {v:?}");

    let mut d = vec![1, 1, 2, 2, 2, 3, 1, 1];
    d.dedup(); // 只去掉"相邻"的重复
    println!("  dedup(相邻去重)  : {d:?}  <- 末尾的 1 还在,因为它不与前一个 3 相邻");

    // 想真正去重:先排序再 dedup(或者用 HashSet / BTreeSet)
    let mut u = vec![3, 1, 2, 3, 1, 2, 3];
    u.sort();
    u.dedup();
    println!("  sort+dedup       : {u:?}");

    let mut words = vec!["apple", "avocado", "banana", "blueberry", "cherry"];
    words.dedup_by_key(|w| w.chars().next()); // 按首字母去重相邻
    println!("  dedup_by_key(首字母): {words:?}");
}

fn step_extend_append() {
    println!("【步骤 6】extend / extend_from_slice / append / concat / join");
    let mut a = vec![1, 2];
    a.extend([3, 4]); // 任意 IntoIterator,元素按值移入
    a.extend_from_slice(&[5, 6]); // 切片版,元素要 Clone
    println!("  extend 后        : {a:?}");

    let mut b = vec![7, 8];
    a.append(&mut b); // 把 b 里的元素整体搬进 a,b 变成空
    println!("  append 后        : a={a:?} b={b:?}");

    let nested = vec![vec![1, 2], vec![3], vec![4, 5]];
    println!("  concat           : {:?}", nested.concat());
    println!("  join(&0)         : {:?}", nested.join(&0));

    let words = vec!["a", "b", "c"];
    println!("  字符串 join(\"-\") : {}", words.join("-"));
    println!("  字符串 concat    : {}", words.concat());
}

fn step_misc() {
    println!("【步骤 7】first / last / contains / swap / reverse / rotate / position");
    let mut v = vec![10, 20, 30, 40];
    println!("  first={:?} last={:?}", v.first(), v.last());
    println!(
        "  contains(&30)={} contains(&99)={}",
        v.contains(&30),
        v.contains(&99)
    );
    v.swap(0, 3);
    println!("  swap(0,3)        : {v:?}");
    v.reverse();
    println!("  reverse          : {v:?}");
    if let Some(x) = v.first_mut() {
        *x += 1; // first_mut / last_mut 返回 Option<&mut T>
    }
    println!("  first_mut +1     : {v:?}");
    v.rotate_left(1);
    println!("  rotate_left(1)   : {v:?}");
    let pos = v.iter().position(|&x| x == 30);
    println!("  position(==30)   : {pos:?}");
    println!("  is_empty={} len={}", v.is_empty(), v.len());
}
