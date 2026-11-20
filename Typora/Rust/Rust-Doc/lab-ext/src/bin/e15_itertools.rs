//! # e15 · itertools：标准库迭代器之外的“瑞士军刀”
//!
//! 运行：`cargo run -p lab-ext --bin e15_itertools`
//!
//! 观察什么：
//! - `use itertools::Itertools;` 之后，所有迭代器多出一批方法（扩展 trait，同 Swift 的 extension）；
//! - 分组/分块：`chunk_by`（连续分组）、`chunks`、`tuple_windows`、`into_group_map`（按 key 聚合，像 Python 的 defaultdict）；
//! - 组合学：`cartesian_product`、`combinations`、`permutations`、`powerset`、`multi_cartesian_product`；
//! - 去重/排序：`unique`、`dedup`、`sorted`、`sorted_by_key`、`minmax`；
//! - 拼接/交错：`join`、`intersperse`、`interleave`、`merge`、`zip_longest`、`kmerge`；
//! - 判断/统计：`counts`、`all_equal`、`positions`、`fold_while`、`process_results`、`partition_map`。
//!
//! 试着改改：
//! 1. 把 `unique()` 换成 `dedup()`，对比对“不相邻重复”的处理；
//! 2. 把 `combinations(2)` 换成 `permutations(2)`，观察顺序是否算不同；
//! 3. 去掉 `use itertools::Itertools;` 观察 E0599（no method named `join` found）——
//!    扩展 trait 不 import 就看不见方法；
//! 4. 把 `chunk_by` 的输入先 `sorted()` 再分组，观察结果与不排序时的区别。

use itertools::{EitherOrBoth, FoldWhile, Itertools, MinMaxResult};

fn step(title: &str) {
    println!("\n── {title} ──");
}

fn main() {
    step("1. join / format：不用先 collect 成 Vec<String>");
    let nums = [1, 2, 3, 4];
    println!("{}", nums.iter().join(", ")); // 标准库没有 Iterator::join
    println!("[{}]", nums.iter().map(|n| n * n).join(" | "));
    // format 是惰性的、不分配中间 String，适合直接塞进 println!
    println!(
        "{}",
        nums.iter()
            .format_with(" → ", |n, f| f(&format_args!("<{n}>")))
    );

    step("2. 窗口与分块：tuple_windows / chunks / tuples");
    let v = [1, 4, 9, 16, 25];
    let diffs: Vec<i32> = v.iter().tuple_windows().map(|(a, b)| b - a).collect(); // 相邻两两
    println!("相邻差: {diffs:?}");
    let triples: Vec<(i32, i32, i32)> = v.iter().copied().tuple_windows().collect();
    println!("三元窗口: {triples:?}");
    // chunks：把迭代器切块（注意返回的是惰性“块”，要在循环里消费）
    for (i, chunk) in (1..=7).chunks(3).into_iter().enumerate() {
        println!("块{i}: {:?}", chunk.collect::<Vec<_>>());
    }
    // tuples：不重叠地每 2 个一组，余数丢弃
    println!(
        "tuples: {:?}",
        (1..=5).tuples::<(_, _)>().collect::<Vec<_>>()
    );

    step("3. 分组：chunk_by（只合并“连续”相同的键）");
    let words = [
        "apple",
        "avocado",
        "banana",
        "blueberry",
        "cherry",
        "apricot",
    ];
    for (key, group) in &words.iter().chunk_by(|w| w.chars().next().unwrap()) {
        println!("{key}: {:?}", group.collect::<Vec<_>>());
    }
    println!("↑ 注意最后的 apricot 又是一个新的 'a' 组——不是全局分组");
    // 想全局分组：into_group_map（像 Python defaultdict(list)）
    let grouped = words
        .iter()
        .into_group_map_by(|w| w.chars().next().unwrap());
    let mut keys: Vec<_> = grouped.keys().collect();
    keys.sort();
    for k in keys {
        println!("{k} → {:?}", grouped[k]);
    }

    step("4. 去重 / 排序");
    let data = [3, 1, 3, 2, 1, 2, 2];
    println!(
        "unique(全局去重保序)  : {:?}",
        data.iter().unique().collect::<Vec<_>>()
    );
    println!(
        "dedup(只去相邻重复)   : {:?}",
        data.iter().dedup().collect::<Vec<_>>()
    );
    println!(
        "sorted                : {:?}",
        data.iter().sorted().collect::<Vec<_>>()
    );
    println!(
        "sorted+dedup          : {:?}",
        data.iter().sorted().dedup().collect::<Vec<_>>()
    );
    println!(
        "sorted_by_key(取负)   : {:?}",
        data.iter().sorted_by_key(|&&x| -x).collect::<Vec<_>>()
    );
    println!(
        "counts(频次表)        : {:?}",
        data.iter()
            .counts()
            .into_iter()
            .sorted()
            .collect::<Vec<_>>()
    );

    step("5. 组合学");
    println!(
        "cartesian_product: {:?}",
        (1..=2).cartesian_product("ab".chars()).collect::<Vec<_>>()
    );
    println!(
        "combinations(2) of [a,b,c]: {:?}",
        "abc".chars().combinations(2).collect::<Vec<_>>()
    );
    println!(
        "permutations(2) of [a,b,c]: {:?}",
        "abc"
            .chars()
            .permutations(2)
            .map(|p| p.into_iter().collect::<String>())
            .collect::<Vec<_>>()
    );
    println!(
        "powerset of [1,2,3]: {:?}",
        (1..=3).powerset().collect::<Vec<_>>()
    );
    println!(
        "multi_cartesian_product: {:?}",
        vec![vec![0, 1], vec![10, 20], vec![100]]
            .into_iter()
            .multi_cartesian_product()
            .collect::<Vec<_>>()
    );

    step("6. 交错与合并");
    println!(
        "interleave:        {:?}",
        [1, 3, 5]
            .iter()
            .interleave([2, 4, 6, 8].iter())
            .collect::<Vec<_>>()
    );
    // intersperse 在标准库里有一个不稳定的同名方法，直接调用会触发 unstable_name_collisions 警告，
    // 所以用完全限定语法明确指定用 itertools 的版本。
    println!(
        "intersperse:       {:?}",
        Itertools::intersperse(["a", "b", "c"].iter().copied(), "-").collect::<String>()
    );
    println!(
        "merge(两路有序归并): {:?}",
        [1, 4, 7].iter().merge([2, 3, 9].iter()).collect::<Vec<_>>()
    );
    let lists = [vec![1, 5, 9], vec![2, 6], vec![3, 4, 7, 8]];
    println!(
        "kmerge(k 路归并):  {:?}",
        lists.iter().map(|l| l.iter()).kmerge().collect::<Vec<_>>()
    );
    // zip_longest：长度不等时不丢数据
    for item in [1, 2, 3].iter().zip_longest(["a", "b"].iter()) {
        match item {
            EitherOrBoth::Both(n, s) => println!("  两边都有: {n} {s}"),
            EitherOrBoth::Left(n) => println!("  只有左边: {n}"),
            EitherOrBoth::Right(s) => println!("  只有右边: {s}"),
        }
    }

    step("7. 查找与统计：minmax / position / all_equal / find_position");
    match [5, 1, 9, 3].iter().minmax() {
        MinMaxResult::MinMax(lo, hi) => println!("最小 {lo} 最大 {hi}（一次遍历同时得到）"),
        MinMaxResult::OneElement(x) => println!("只有一个: {x}"),
        MinMaxResult::NoElements => println!("空"),
    }
    println!(
        "positions(偶数下标): {:?}",
        [1, 2, 3, 4, 5, 6]
            .iter()
            .positions(|x| x % 2 == 0)
            .collect::<Vec<_>>()
    );
    println!(
        "all_equal [7,7,7]: {}   [7,7,8]: {}",
        [7, 7, 7].iter().all_equal(),
        [7, 7, 8].iter().all_equal()
    );
    println!(
        "find_position: {:?}",
        "hello".chars().find_position(|&c| c == 'l')
    );
    println!(
        "min_set(所有最小值): {:?}",
        [3, 1, 3, 1, 2].iter().min_set()
    );
    println!(
        "sum1/product1(空返回 None): {:?} {:?}",
        Vec::<i32>::new().into_iter().sum1::<i32>(),
        [2, 3].into_iter().product1::<i32>()
    );

    step("8. fold_while：带提前退出的 fold");
    let r = (1..=100).fold_while(0, |acc, x| {
        if acc + x > 20 {
            FoldWhile::Done(acc)
        } else {
            FoldWhile::Continue(acc + x)
        }
    });
    println!("累加不超过 20: {}", r.into_inner());

    step("9. 结果处理：process_results / partition_map / collect_vec");
    let ok: Result<Vec<i32>, _> = ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).collect();
    println!("collect 成 Result: {ok:?}");
    // process_results：把 Iterator<Item=Result<T,E>> 变成 Iterator<Item=T>，遇错即停并返回 Err
    let total: Result<i32, std::num::ParseIntError> =
        itertools::process_results(["10", "20", "x"].iter().map(|s| s.parse::<i32>()), |it| {
            it.sum::<i32>()
        });
    println!("process_results 求和: {total:?}");
    // partition_map：一次遍历拆成两种类型
    let (evens, odds): (Vec<i32>, Vec<String>) = (1..=6).partition_map(|n| {
        if n % 2 == 0 {
            itertools::Either::Left(n)
        } else {
            itertools::Either::Right(format!("odd{n}"))
        }
    });
    println!("evens={evens:?} odds={odds:?}");
    println!(
        "collect_vec 省去类型标注: {:?}",
        (1..4).map(|x| x * 10).collect_vec()
    );

    step("10. 其他常用：dropping / coalesce / batching / repeat_n / sorted_unstable_by");
    println!("dropping(2): {:?}", (1..=5).dropping(2).collect_vec());
    println!(
        "coalesce(合并相邻): {:?}",
        [1, 1, 2, 3, 3, 3]
            .iter()
            .coalesce(|a, b| if a == b { Ok(a) } else { Err((a, b)) })
            .collect_vec()
    );
    println!(
        "batching(每次取前缀和): {:?}",
        (1..=6)
            .batching(|it| it.next().map(|a| a + it.next().unwrap_or(0)))
            .collect_vec()
    );
    println!(
        "repeat_n + chain: {:?}",
        std::iter::repeat_n('x', 3)
            .chain("yz".chars())
            .collect::<String>()
    );
    println!(
        "rev + sorted_unstable_by: {:?}",
        [3, 1, 2]
            .iter()
            .sorted_unstable_by(|a, b| b.cmp(a))
            .collect_vec()
    );
}
