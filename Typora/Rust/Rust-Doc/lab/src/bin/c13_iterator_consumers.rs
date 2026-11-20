//! # c13_iterator_consumers：消费者（consuming adapter）大巡礼
//!
//! 运行：`cargo run -p lab --bin c13_iterator_consumers`
//!
//! 消费者 = 会调用 `next()` 把迭代器“用掉”的方法，返回的不再是迭代器。
//!
//! 观察：
//! - 步骤 1：聚合：sum / product / count / min / max / min_by_key / max_by / min_by / last / nth
//! - 步骤 2：搜索：find / find_map / position / rposition / any / all —— 短路（遇到答案就停）
//! - 步骤 3：fold / reduce / try_fold / try_for_each / for_each
//! - 步骤 4：浮点数的 min/max：`f64` 不是 `Ord`，用 `partial_cmp` / `total_cmp`
//! - 步骤 5：partition / unzip / is_sorted / eq / cmp / lt 等比较类
//! - 步骤 6：“用 fold 做分组”以及“最大值取第一个还是最后一个”的细节
//!
//! ## 试着改改
//! 1. 步骤 4：把 `max_by(|a, b| a.total_cmp(b))` 换成 `.max()`：E0277（`f64` 没有实现 `Ord`）。
//! 2. 步骤 1：对空迭代器求 `sum::<i32>()`（得到 0）和 `max()`（得到 None），感受“单位元”与 `Option` 的区别。
//! 3. 步骤 2：在 `any` 的闭包里加 `println!`，观察它在第一个满足条件的元素处就停了。
//! 4. 步骤 3：把 `try_fold` 里的 `checked_add` 换成普通 `+`，用 `u8` 累加到溢出，debug 模式 panic，release 回绕。
//! 5. 步骤 1：写 `let total = v.iter().sum();`（不标类型）：E0283（无法推断求和结果类型）。

fn main() {
    step1_aggregate();
    step2_search();
    step3_fold_family();
    step4_float_minmax();
    step5_partition_compare();
    step6_group_by_fold();
}

fn step1_aggregate() {
    println!("== 步骤 1: 聚合 ==");
    let v = [3, 1, 4, 1, 5, 9, 2, 6];

    // sum / product 需要告诉编译器结果类型：写在变量上，或者 turbofish
    let total: i32 = v.iter().sum();
    let total2 = v.iter().sum::<i32>();
    println!("  sum                  = {total} / turbofish 写法 = {total2}");
    let p = v.iter().take(4).product::<i32>();
    println!("  product(前4个)       = {p}");
    println!(
        "  copied().sum()       = {}",
        v.iter().copied().sum::<i32>()
    );

    // 空迭代器：sum 是 0，product 是 1（加法/乘法的单位元）
    let empty: Vec<i32> = vec![];
    println!(
        "  空：sum = {}, product = {}, max = {:?}, min = {:?}",
        empty.iter().sum::<i32>(),
        empty.iter().product::<i32>(),
        empty.iter().max(),
        empty.iter().min()
    );

    println!(
        "  count(>2 的个数)     = {}（只想要长度请直接 v.len()）",
        v.iter().filter(|&&x| x > 2).count()
    );
    println!(
        "  min / max            = {:?} / {:?}",
        v.iter().min(),
        v.iter().max()
    );

    // 并列最大/最小时：max 返回“最后一个”，min 返回“第一个”（文档明确保证）
    let words = ["bb", "a", "cc", "d"];
    println!(
        "  max_by_key(len)      = {:?}（并列取最后）；min_by_key(len) = {:?}（并列取最先）",
        words.iter().max_by_key(|w| w.len()),
        words.iter().min_by_key(|w| w.len())
    );

    // max_by / min_by：自己给比较函数
    let longest = words.iter().max_by(|a, b| a.len().cmp(&b.len()));
    println!("  max_by(len cmp)      = {longest:?}");
    // Reverse 小技巧：用 max_by_key + Reverse 得到“按某键最小，并列取最后”
    let m = words.iter().max_by_key(|w| std::cmp::Reverse(w.len()));
    println!("  max_by_key(Reverse)  = {m:?}");

    println!(
        "  take_while(<9).last  = {:?}（last 要走完整个迭代器）",
        v.iter().take_while(|&&x| x < 9).last()
    );
    println!(
        "  (10..20).nth(2)      = {:?}（从 0 开始，且会消费前面的元素；切片请用 v.get(2)）",
        (10..20).nth(2)
    );
    let mut it = v.iter();
    println!("  nth(1) 再 nth(1)     = {:?}, {:?}", it.nth(1), it.nth(1));
}

fn step2_search() {
    println!("\n== 步骤 2: 搜索（全部短路）==");
    let v = [1, 3, 5, 6, 7, 8];

    println!(
        "  find(偶数)           = {:?}（返回元素的引用）",
        v.iter().find(|&&x| x % 2 == 0)
    );
    println!(
        "  position(偶数)       = {:?}（返回下标）",
        v.iter().position(|&x| x % 2 == 0)
    );
    println!(
        "  rposition(偶数)      = {:?}（从右往左找，返回原下标；要求 ExactSize + DoubleEnded）",
        v.iter().rposition(|&x| x % 2 == 0)
    );
    println!(
        "  rev().find(偶数)     = {:?}",
        v.iter().rev().find(|&&x| x % 2 == 0)
    );

    // find_map：find + map，闭包返回 Option
    let r = ["a", "b", "42", "c", "7"]
        .iter()
        .find_map(|s| s.parse::<i32>().ok());
    println!("  find_map(parse)      = {r:?}");

    // any / all：看到答案立即停止
    let mut seen = 0;
    let has_even = v.iter().any(|&x| {
        seen += 1;
        x % 2 == 0
    });
    println!("  any(偶数)            = {has_even}，只检查了 {seen} 个元素");
    println!("  all(<10)             = {}", v.iter().all(|&x| x < 10));
    // 空迭代器：any 为 false，all 为 true（“全称命题在空集上为真”）
    let e: [i32; 0] = [];
    println!(
        "  空集 any / all       = {} / {}",
        e.iter().any(|_| true),
        e.iter().all(|_| false)
    );

    // 切片/字符串自带的“包含”判断不要用 iter().any 重写
    println!("  contains(&5)         = {}", v.contains(&5));
}

fn step3_fold_family() {
    println!("\n== 步骤 3: fold 家族 ==");
    // fold：初值 + 累加闭包，最万能的消费者；sum/product/count/max... 都能用它实现
    let s = (1..=5).fold(String::new(), |mut acc, n| {
        if !acc.is_empty() {
            acc.push('-');
        }
        acc.push_str(&n.to_string());
        acc
    });
    println!("  fold 拼字符串        = {s:?}");
    let sum_of_squares = (1..=4).fold(0, |acc, x| acc + x * x);
    println!("  fold 平方和          = {sum_of_squares}");

    // reduce：没有初值，用第一个元素当初值；空迭代器返回 None
    println!(
        "  reduce(max)          = {:?}",
        [3, 8, 2].into_iter().reduce(i32::max)
    );
    println!(
        "  空 reduce            = {:?}",
        Vec::<i32>::new().into_iter().reduce(i32::max)
    );

    // try_fold：可中途失败/提前结束的 fold。闭包返回 Option / Result / ControlFlow
    let r: Option<u8> = [100u8, 100, 100]
        .iter()
        .try_fold(0u8, |acc, &x| acc.checked_add(x));
    println!("  try_fold 溢出时 None  = {r:?}");
    let r: Option<u8> = [100u8, 100]
        .iter()
        .try_fold(0u8, |acc, &x| acc.checked_add(x));
    println!("  try_fold 不溢出       = {r:?}");

    let r: Result<i32, String> = ["1", "2", "x", "4"].iter().try_fold(0, |acc, s| {
        s.parse::<i32>()
            .map(|n| acc + n)
            .map_err(|e| format!("{s:?} 解析失败: {e}"))
    });
    println!("  try_fold + Result     = {r:?}");

    // try_for_each：for_each 的可失败版本
    let r: Result<(), String> = [1, 2, -3, 4].iter().try_for_each(|&x| {
        if x < 0 {
            return Err(format!("遇到负数 {x}，停止"));
        }
        println!("    处理 {x}");
        Ok(())
    });
    println!("  try_for_each          = {r:?}");

    // for_each：对每个元素执行副作用。一般用 for 循环更清晰（能 break/continue/?）
    let mut acc = vec![];
    (1..=3).for_each(|x| acc.push(x * x));
    println!("  for_each 收集         = {acc:?}（更推荐直接 for 循环或 map+collect）");
}

fn step4_float_minmax() {
    println!("\n== 步骤 4: 浮点数没有全序 ==");
    let xs = [2.5_f64, -1.0, 9.75, 3.0];

    // f64 只实现 PartialOrd（因为有 NaN），所以 .max() / .sort() 都不能直接用。
    let max = xs.iter().copied().max_by(|a, b| a.total_cmp(b));
    let min = xs.iter().copied().min_by(|a, b| a.partial_cmp(b).unwrap());
    println!("  max_by(total_cmp)    = {max:?}");
    println!("  min_by(partial_cmp)  = {min:?}（partial_cmp 遇到 NaN 返回 None，unwrap 会 panic）");

    // fold + f64::max：对 NaN 友好（f64::max 会忽略 NaN）
    let m = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    println!("  fold(NEG_INFINITY, f64::max) = {m}");

    let with_nan = [1.0, f64::NAN, 3.0];
    println!(
        "  含 NaN: fold(max) = {}；total_cmp 最大 = {:?}（total_cmp 把正 NaN 排在最大）",
        with_nan.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        with_nan.iter().copied().max_by(|a, b| a.total_cmp(b))
    );

    // 排序同理
    let mut v = vec![3.2_f64, 1.5, -0.5, 2.0];
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("  sort_by(partial_cmp) = {v:?}");
    v.sort_by(|a, b| b.total_cmp(a));
    println!("  sort_by(total_cmp 降序) = {v:?}");
}

fn step5_partition_compare() {
    println!("\n== 步骤 5: partition / 比较 ==");
    let (even, odd): (Vec<i32>, Vec<i32>) = (1..=8).partition(|n| n % 2 == 0);
    println!("  partition            偶 {even:?} / 奇 {odd:?}");

    println!(
        "  is_sorted            {} / {}",
        [1, 2, 2, 5].is_sorted(),
        [3, 1].is_sorted()
    );
    println!(
        "  is_sorted_by_key     {}",
        ["a", "bb", "ccc"].is_sorted_by_key(|s| s.len())
    );

    println!(
        "  eq                   {}",
        [1, 2, 3].iter().eq([1, 2, 3].iter())
    );
    println!(
        "  lt（字典序）          {}",
        [1, 2].iter().lt([1, 3].iter())
    );
    println!(
        "  cmp                  {:?}",
        [1, 2, 3].iter().cmp([1, 2].iter())
    );

    // sum 也能求 Option / Result 的和：遇到第一个 None / Err 就整体变成 None / Err
    let r: Option<i32> = [Some(1), Some(2), Some(3)].into_iter().sum();
    println!("  Option 求和          {r:?}");
    let r: Option<i32> = [Some(1), None, Some(3)].into_iter().sum();
    println!("  含 None              {r:?}");
    let r: Result<i32, String> = vec![Ok(1), Err("boom".to_string()), Ok(3)]
        .into_iter()
        .sum();
    println!("  含 Err               {r:?}");
}

fn step6_group_by_fold() {
    println!("\n== 步骤 6: 用 fold 分组计数（标准库没有 group_by）==");
    use std::collections::BTreeMap;
    let words = [
        "apple",
        "avocado",
        "banana",
        "blueberry",
        "cherry",
        "apricot",
    ];

    let groups: BTreeMap<char, Vec<&str>> = words.iter().fold(BTreeMap::new(), |mut m, w| {
        m.entry(w.chars().next().unwrap()).or_default().push(*w);
        m
    });
    println!("  按首字母分组         {groups:?}");

    let mut counts: BTreeMap<usize, usize> = BTreeMap::new();
    for w in words {
        *counts.entry(w.len()).or_insert(0) += 1; // 这种场景 for 循环往往比 fold 更清晰
    }
    println!("  按长度计数           {counts:?}");
    println!(
        "  第三方 itertools 有 into_group_map / counts / chunk_by，见 lab-ext 的 e13_itertools"
    );
}
