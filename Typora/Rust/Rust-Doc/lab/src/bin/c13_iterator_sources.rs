//! # c13_iterator_sources：迭代器从哪来？（`std::iter` 的各种“源头”）
//!
//! 运行：`cargo run -p lab --bin c13_iterator_sources`
//!
//! 观察：
//! - 步骤 1：集合/字符串/Map 自带的源头：iter / chars / bytes / char_indices / lines / keys / values / drain
//! - 步骤 2：区间 Range 家族：`..` `..=` `(a..b).rev()` `step_by`，以及它们本身就是迭代器（不是集合）
//! - 步骤 3：`std::iter` 里的构造函数：once / empty / repeat / repeat_n / repeat_with / from_fn / successors / zip
//! - 步骤 4：用 from_fn / successors 实现“斐波那契”“3n+1 序列”“读取分块”
//! - 步骤 5：数组与元组：`array::from_fn`、`[T;N]::map`、`IntoIterator for [T;N]`（按值）
//! - 步骤 6：`Option` / `Result` 也是迭代器（0 或 1 个元素）；`iter::zip`；标准输入/输出行迭代（只读内存里的文本）
//!
//! ## 试着改改
//! 1. 步骤 3：把 `successors` 的闭包返回 `None` 的条件去掉：无限序列，配合 `.take(n)` 才能结束；去掉 take 就死循环（Ctrl-C）。
//! 2. 步骤 3：`repeat(String::new())` 要求 `Clone`；把元素换成不能 Clone 的类型：E0277。
//! 3. 步骤 5：`[1,2,3].map(|x| x as f64 / 2.0)` 改成 `.map(|x| x.to_string())`，观察类型变化 `[String; 3]`。
//! 4. 步骤 2：`for i in (0..6).rev().step_by(2)` 与 `(0..6).step_by(2).rev()` 对比（结果不同！）。

use std::collections::{BTreeMap, HashMap};
use std::iter;

fn main() {
    step1_collection_sources();
    step2_ranges();
    step3_std_iter();
    step4_from_fn_successors();
    step5_arrays();
    step6_option_result_and_zip();
}

// 这里故意用 `vec!` 演示 Vec::iter()/drain；clippy 会建议改用数组。
#[allow(clippy::useless_vec)]
fn step1_collection_sources() {
    println!("== 步骤 1: 集合与字符串的源头 ==");
    let v = vec![10, 20, 30];
    println!("  Vec.iter()           {:?}", v.iter().collect::<Vec<_>>());

    let s = "你好, Rust";
    println!("  str.chars()          {:?}", s.chars().collect::<Vec<_>>());
    println!(
        "  str.bytes() 个数     {}（UTF-8 字节数，一个汉字 3 字节）",
        s.len() // 等价于 s.bytes().count()，但 O(1)
    );
    println!(
        "  str.char_indices()   {:?}",
        s.char_indices().take(4).collect::<Vec<_>>()
    );
    println!(
        "  str.split(',')       {:?}",
        s.split(',').collect::<Vec<_>>()
    );
    println!(
        "  str.lines()          {:?}",
        "a\nb\n\nc".lines().collect::<Vec<_>>()
    );

    let mut m = BTreeMap::new();
    m.insert("b", 2);
    m.insert("a", 1);
    println!(
        "  BTreeMap.iter()      {:?}（按 key 排序）",
        m.iter().collect::<Vec<_>>()
    );
    println!(
        "  keys / values        {:?} / {:?}",
        m.keys().collect::<Vec<_>>(),
        m.values().collect::<Vec<_>>()
    );
    for v in m.values_mut() {
        *v *= 100;
    }
    println!("  values_mut 之后       {m:?}");
    println!(
        "  into_keys / into_values {:?}",
        m.clone().into_values().collect::<Vec<_>>()
    );

    // HashMap 的遍历顺序不稳定（每次运行可能不同），要稳定输出需先排序
    let hm: HashMap<_, _> = [("x", 1), ("y", 2)].into_iter().collect();
    let mut pairs: Vec<_> = hm.iter().collect();
    pairs.sort();
    println!("  HashMap 排序后遍历    {pairs:?}");

    // drain：把一个范围从 Vec 里“抽”出来，边迭代边移除
    let mut v2 = vec![1, 2, 3, 4, 5];
    let drained: Vec<_> = v2.drain(1..3).collect();
    println!("  drain(1..3)          取走 {drained:?}，剩下 {v2:?}");
    // Vec::extract_if（1.87 稳定）：按条件边遍历边“摘走”元素，被摘走的作为迭代器产出。
    let mut v3 = vec![1, 2, 3, 4, 5, 6];
    let evens: Vec<_> = v3.extract_if(.., |x| *x % 2 == 0).collect();
    println!("  extract_if(偶数)     摘走 {evens:?}，剩下 {v3:?}");
    v2.retain(|x| *x != 4);
    println!("  retain(!=4)          {v2:?}");
}

// 故意写 5..0（空区间）来演示“倒着写不会倒着数”；clippy 默认直接 deny。
#[allow(clippy::reversed_empty_ranges)]
fn step2_ranges() {
    println!("\n== 步骤 2: Range 就是迭代器 ==");
    println!("  0..5                 {:?}", (0..5).collect::<Vec<_>>());
    println!("  0..=5                {:?}", (0..=5).collect::<Vec<_>>());
    println!(
        "  (0..5).rev()         {:?}",
        (0..5).rev().collect::<Vec<_>>()
    );
    println!(
        "  (0..10).step_by(3)   {:?}",
        (0..10).step_by(3).collect::<Vec<_>>()
    );
    println!(
        "  rev().step_by(2)     {:?}",
        (0..6).rev().step_by(2).collect::<Vec<_>>()
    );
    println!(
        "  step_by(2).rev()     {:?}（不一样！先取 0,2,4 再倒过来）",
        (0..6).step_by(2).rev().collect::<Vec<_>>()
    );
    println!(
        "  'a'..='e'            {:?}（char 也能做 Range）",
        ('a'..='e').collect::<String>()
    );
    println!(
        "  (1..=4).sum / product {} / {}",
        (1..=4).sum::<i32>(),
        (1..=4).product::<i32>()
    );
    println!(
        "  空区间 5..5          {:?}；倒着写 5..0 也是空：{:?}",
        (5..5).collect::<Vec<i32>>(),
        (5..0).collect::<Vec<i32>>()
    );
    println!(
        "  (0..10).len()        {}（Range<整数> 是 ExactSizeIterator）",
        (0..10).len()
    );
    println!(
        "  (0..10).contains(&5) {}（Range 自己的方法，不是迭代）",
        (0..10).contains(&5)
    );
    println!("  想“倒着数”要写 (0..5).rev()，而不是 (5..0)");
}

fn step3_std_iter() {
    println!("\n== 步骤 3: std::iter 构造函数 ==");
    println!(
        "  once(1)               {:?}",
        iter::once(1).collect::<Vec<_>>()
    );
    println!(
        "  empty::<i32>()        {:?}",
        iter::empty::<i32>().collect::<Vec<_>>()
    );
    println!(
        "  repeat(7).map(×2).take(3) {:?}（repeat 无限，必须截断）",
        iter::repeat(7).map(|x| x * 2).take(3).collect::<Vec<_>>()
    );
    println!(
        "  repeat_n(\"ab\", 3)     {:?}（1.82 稳定，等价于 repeat(x).take(n) 但更精确）",
        iter::repeat_n("ab", 3).collect::<Vec<_>>()
    );
    println!(
        "  \"-\".repeat(10)        {}（字符串重复用 str::repeat）",
        "-".repeat(10)
    );

    let mut n = 0;
    let v: Vec<_> = iter::repeat_with(|| {
        n += 1;
        n * n
    })
    .take(4)
    .collect();
    println!("  repeat_with(闭包)     {v:?}（每次调用闭包产生新值，不要求 Clone）");

    let mut cnt = 0;
    let v: Vec<_> = iter::from_fn(|| {
        cnt += 1;
        if cnt <= 3 { Some(cnt) } else { None }
    })
    .collect();
    println!("  from_fn(状态闭包)     {v:?}");

    let v: Vec<_> = iter::successors(Some(1u32), |&x| x.checked_mul(10)).collect();
    println!("  successors(×10, 直到溢出) {v:?}");

    let pairs: Vec<_> = iter::zip([1, 2, 3], ['a', 'b', 'c']).collect();
    println!("  iter::zip(a, b)       {pairs:?}（函数式写法，等价 a.into_iter().zip(b)）");
}

fn step4_from_fn_successors() {
    println!("\n== 步骤 4: from_fn / successors 实战 ==");
    // 斐波那契：状态是 (当前, 下一个)
    let fib: Vec<u64> = iter::successors(Some((0u64, 1u64)), |&(a, b)| Some((b, a + b)))
        .map(|(a, _)| a)
        .take(10)
        .collect();
    println!("  斐波那契前 10 项       {fib:?}");

    // Collatz：3n+1 序列，直到 1
    let collatz: Vec<u64> = iter::successors(Some(6u64), |&n| match n {
        1 => None,
        n if n % 2 == 0 => Some(n / 2),
        n => Some(3 * n + 1),
    })
    .collect();
    println!("  Collatz(6)            {collatz:?}");

    // from_fn：按块读取（这里用内存里的 &[u8] 模拟读文件）
    let data = b"abcdefgh";
    let mut pos = 0;
    let chunks: Vec<&[u8]> = iter::from_fn(|| {
        if pos >= data.len() {
            return None;
        }
        let end = (pos + 3).min(data.len());
        let chunk = &data[pos..end];
        pos = end;
        Some(chunk)
    })
    .collect();
    println!(
        "  from_fn 分块读取       {:?}",
        chunks
            .iter()
            .map(|c| String::from_utf8_lossy(c).into_owned())
            .collect::<Vec<_>>()
    );

    // 日期/链表遍历之类“下一个由上一个决定”的场景，successors 最顺手
    #[derive(Debug)]
    struct Node {
        val: i32,
        next: Option<Box<Node>>,
    }
    let list = Node {
        val: 1,
        next: Some(Box::new(Node {
            val: 2,
            next: Some(Box::new(Node { val: 3, next: None })),
        })),
    };
    let vals: Vec<i32> = iter::successors(Some(&list), |n| n.next.as_deref())
        .map(|n| n.val)
        .collect();
    println!("  successors 遍历链表     {vals:?}");
}

fn step5_arrays() {
    println!("\n== 步骤 5: 数组相关 ==");
    // array::from_fn：按下标生成数组，长度由类型决定
    let squares: [u32; 5] = std::array::from_fn(|i| (i * i) as u32);
    println!("  array::from_fn       {squares:?}");

    // [T; N]::map：数组到数组，不经过 Vec，没有堆分配
    let halves = [1, 2, 3].map(|x| x as f64 / 2.0);
    println!("  [1,2,3].map(/2)      {halves:?}");
    let strs = [1, 2, 3].map(|x| x.to_string());
    println!("  数组 map 成 String   {strs:?}");

    // 数组按值迭代（2021 起）：`for x in [a, b]` 得到的是 T 不是 &T
    let arr = [String::from("甲"), String::from("乙")];
    for s in arr {
        print!("  按值迭代数组: {s} ");
    }
    println!();

    // 数组引用 / 切片 的各种迭代
    let nums = [1, 2, 3, 4];
    println!(
        "  array.iter().rev()   {:?}",
        nums.iter().rev().collect::<Vec<_>>()
    );
    println!("  数组转 Vec           {:?}", nums.to_vec());
    // 元素是元组时可解构
    for (i, (a, b)) in [(1, 'x'), (2, 'y')].iter().enumerate() {
        print!("  [{i}] a={a} b={b}");
    }
    println!();
}

fn step6_option_result_and_zip() {
    println!("\n== 步骤 6: Option / Result 也是迭代器 ==");
    let some = Some(5);
    let none: Option<i32> = None;
    println!(
        "  Some(5).iter()       {:?}",
        some.iter().collect::<Vec<_>>()
    );
    println!(
        "  None.iter()          {:?}",
        none.iter().collect::<Vec<_>>()
    );
    // 因此 chain/flatten/extend 都可以直接接 Option
    let mut v = vec![1, 2];
    v.extend(some);
    v.extend(none);
    println!("  v.extend(Some/None)  {v:?}");
    let ok: Result<i32, String> = Ok(3);
    println!(
        "  Ok(3).into_iter()    {:?}",
        ok.into_iter().collect::<Vec<_>>()
    );

    // 文本按行读取：真实 stdin 用 `std::io::stdin().lines()`；这里为了保持非交互，用内存里的文本。
    let input = "alpha 1\nbeta 2\n\ngamma x\n";
    let parsed: Vec<(String, Option<i32>)> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| l.split_once(' '))
        .map(|(k, v)| (k.to_string(), v.parse().ok()))
        .collect();
    println!("  按行解析 key value   {parsed:?}");
}
