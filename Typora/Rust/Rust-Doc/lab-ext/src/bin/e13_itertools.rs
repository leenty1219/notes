//! # e13_itertools：第三方 `itertools` 0.14 —— 标准库迭代器之外最常用的“工具箱”
//!
//! 运行：`cargo run -p lab-ext --bin e13_itertools`
//!
//! 用法：`use itertools::Itertools;` 之后，所有 `Iterator` 都多出几十个方法（扩展 trait）。
//! 标准库没有、但日常很想要的东西：分组、去重、排序后迭代、笛卡尔积、组合/排列、拼接字符串……
//!
//! 观察：
//! - 步骤 1：字符串与格式化：`join` / `format` / `intersperse`（用 `join` 更常见）/ `collect_vec`
//! - 步骤 2：排序与去重：`sorted` / `sorted_by_key` / `unique` / `dedup` / `dedup_with_count` / `counts`
//! - 步骤 3：分块与窗口：`chunks` / `tuple_windows` / `tuple_combinations`/ `batching`（`Itertools::chunks` 与切片的 `chunks` 不同名同义）
//! - 步骤 4：分组：`chunk_by`（相邻同键分组，0.13 起改名自 `group_by`）/ `into_group_map` / `into_grouping_map` 系列
//! - 步骤 5：组合数学：`cartesian_product` / `multi_cartesian_product` / `combinations` / `permutations` / `powerset` / `iproduct!`
//! - 步骤 6：多路合并：`zip_longest` / `izip!` / `interleave` / `merge` / `kmerge` / `zip_eq`
//! - 步骤 7：查询：`minmax` / `position_max` / `all_equal` / `all_unique` / `exactly_one` / `at_most_one` / `find_position`
//! - 步骤 8：错误处理：`process_results` / `partition_map` / `map_ok` / `flatten_ok` / `try_collect`
//! - 步骤 9：其它：`fold_while` / `coalesce` / `with_position` / `take_while_ref`
//!
//! ## 试着改改
//! 1. 删掉 `use itertools::Itertools;`：E0599（`join` 等方法找不到；提示 trait 没在作用域里）。
//! 2. 步骤 1：`[1, 2, 3].iter().join(",")` 要求元素实现 `Display`；换成 `Vec<i32>` 的迭代器（不实现 Display）会 E0277。
//! 3. 步骤 3：`chunks(2)` 之后尝试在 `for` 里用 `chunk.collect::<Vec<_>>()` 之外的方式持有 chunk 跨循环：借用错误（chunk 与源共享状态）。
//! 4. 步骤 4：把 `chunk_by` 换成不排序的输入，观察“只合并相邻同键”的行为（与 SQL 的 GROUP BY 不同）。
//! 5. 对照 `docs/ch13-closures-iterators.md` 里“标准库 vs itertools”的表格，试着用标准库重写任意 3 个例子，感受代码量差别。

use itertools::{EitherOrBoth, Itertools, Position, iproduct, izip};
use std::collections::HashMap;

fn main() {
    step1_strings();
    step2_sort_unique();
    step3_chunks_windows();
    step4_grouping();
    step5_combinatorics();
    step6_multi_iter();
    step7_queries();
    step8_errors();
    step9_misc();
}

fn step1_strings() {
    println!("== 步骤 1: 字符串与格式化 ==");
    // join：标准库只有 `[String]::join`（要先 collect）；itertools 直接对迭代器用
    let s = (1..=5).join(", ");
    println!("  join              {s:?}");
    let s = ["a", "b", "c"].iter().map(|s| s.to_uppercase()).join("/");
    println!("  map 之后 join      {s:?}");

    // format / format_with：惰性格式化，不分配中间 String，直接用在 println! 里
    let v = [1.5, 2.25, 3.0];
    println!("  format            [{}]", v.iter().format(" | "));
    println!(
        "  format_with       [{}]",
        v.iter()
            .format_with(" | ", |x, f| f(&format_args!("{x:.1}")))
    );

    // intersperse 在 0.14 里仍然是 itertools 的方法（标准库的同名 API 还不稳定）
    // 与标准库里尚 unstable 的同名方法冲突：用完全限定写法避免 `unstable_name_collisions` 警告
    let v: Vec<_> = Itertools::intersperse(["x", "y", "z"].iter().copied(), "-").collect();
    println!("  intersperse       {v:?}");

    // collect_vec：省去 `: Vec<_>` 标注
    let v = (1..4).map(|x| x * x).collect_vec();
    println!("  collect_vec       {v:?}");
}

fn step2_sort_unique() {
    println!("\n== 步骤 2: 排序与去重 ==");
    let data = [3, 1, 4, 1, 5, 9, 2, 6, 5, 3, 5];
    println!(
        "  sorted            {:?}",
        data.iter().sorted().collect_vec()
    );
    println!(
        "  sorted_by_key 降序 {:?}",
        data.iter()
            .sorted_by_key(|&&x| std::cmp::Reverse(x))
            .collect_vec()
    );
    println!(
        "  sorted + dedup    {:?}",
        data.iter().sorted().dedup().collect_vec()
    );
    // unique：保留首次出现，保持原顺序（需要元素 Hash + Eq + Clone）
    println!(
        "  unique            {:?}（保持首次出现的顺序）",
        data.iter().unique().collect_vec()
    );
    println!(
        "  unique_by(%3)     {:?}",
        data.iter().unique_by(|&&x| x % 3).collect_vec()
    );
    // dedup：只去掉“相邻”重复（与 slice::dedup 同理）
    println!(
        "  dedup(相邻)       {:?}",
        [1, 1, 2, 2, 2, 1].iter().dedup().collect_vec()
    );
    println!(
        "  dedup_with_count  {:?}",
        [1, 1, 2, 2, 2, 1].iter().dedup_with_count().collect_vec()
    );

    // counts：返回 HashMap<元素, 次数>，一句话做词频
    let words = "the cat the dog the end".split(' ');
    let counts = words.counts();
    let mut pairs: Vec<_> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("  counts            {pairs:?}");
    // sorted 的变体：`sorted_unstable`、`sorted_by`、`k_smallest`
    println!(
        "  k_smallest(3)     {:?}",
        data.iter().k_smallest(3).collect_vec()
    );
}

fn step3_chunks_windows() {
    println!("\n== 步骤 3: 分块与窗口（适用于任意迭代器，而不仅仅是切片）==");
    // chunks：把任意迭代器按固定大小切成多个“子迭代器”。每个块要立刻消费。
    for chunk in &(1..=7).chunks(3) {
        print!("  chunk: {:?}", chunk.collect_vec());
    }
    println!();

    // tuple_windows：相邻元素打成元组（2~12 元组）。对相邻差分、检测趋势特别方便
    let v = [1, 4, 9, 16, 25];
    let diffs = v.iter().tuple_windows().map(|(a, b)| b - a).collect_vec();
    println!("  tuple_windows 相邻差   {diffs:?}");
    let triples = v.iter().tuple_windows::<(_, _, _)>().collect_vec();
    println!("  三元窗口              {triples:?}");
    let sorted = v.iter().tuple_windows().all(|(a, b)| a <= b);
    println!("  相邻有序？             {sorted}（标准库的 is_sorted 也能做）");

    // tuple_combinations：所有 (i<j) 的无序对
    let pairs = (1..=4).tuple_combinations::<(_, _)>().collect_vec();
    println!("  tuple_combinations    {pairs:?}");

    // batching：自己定义“一次取多少个”的逻辑
    let nums = [1, 2, 3, 4, 5, 6, 7];
    let pair_sums = nums
        .iter()
        .batching(|it| it.next().map(|a| a + it.next().unwrap_or(&0)))
        .collect_vec();
    println!("  batching 两两求和     {pair_sums:?}");
}

#[derive(Debug, Clone, PartialEq)]
struct Sale {
    region: &'static str,
    amount: u32,
}

fn step4_grouping() {
    println!("\n== 步骤 4: 分组 ==");
    // chunk_by：相邻且键相同的元素分成一组（类似 Unix 的 uniq；输入通常需要先排序）
    let sales = [
        Sale {
            region: "华东",
            amount: 10,
        },
        Sale {
            region: "华东",
            amount: 20,
        },
        Sale {
            region: "华北",
            amount: 5,
        },
        Sale {
            region: "华东",
            amount: 7,
        },
    ];
    for (region, group) in &sales.iter().chunk_by(|s| s.region) {
        let total: u32 = group.map(|s| s.amount).sum();
        println!("  chunk_by(相邻)  {region}: {total}");
    }
    println!("  （华东出现了两次，因为中间被华北隔开了；想要真正的 GROUP BY 要先 sorted_by_key）");

    // into_group_map：一步到位的 GROUP BY -> HashMap<K, Vec<V>>
    let m: HashMap<&str, Vec<u32>> = sales.iter().map(|s| (s.region, s.amount)).into_group_map();
    let mut keys: Vec<_> = m.keys().copied().sorted().collect();
    keys.sort();
    for k in keys {
        println!("  into_group_map  {k}: {:?}", m[k]);
    }

    // into_grouping_map：分组 + 聚合（sum / min / max / fold / collect 等）
    let totals = sales
        .iter()
        .map(|s| (s.region, s.amount))
        .into_grouping_map()
        .sum();
    println!(
        "  into_grouping_map().sum()  {:?}",
        totals.into_iter().sorted().collect_vec()
    );
    let maxes = sales
        .iter()
        .map(|s| (s.region, s.amount))
        .into_grouping_map()
        .max();
    println!(
        "  into_grouping_map().max()  {:?}",
        maxes.into_iter().sorted().collect_vec()
    );
}

fn step5_combinatorics() {
    println!("\n== 步骤 5: 组合数学 ==");
    let colors = ["红", "蓝"];
    let sizes = ["S", "M", "L"];
    println!(
        "  cartesian_product   {:?}",
        colors.iter().cartesian_product(sizes.iter()).collect_vec()
    );
    println!(
        "  iproduct!           {:?}",
        iproduct!(0..2, 0..3).collect_vec()
    );

    // multi_cartesian_product：任意个数的迭代器的笛卡尔积（每项是 Vec）
    let sets = [vec![1, 2], vec![10, 20], vec![100]];
    let mp = sets.iter().multi_cartesian_product().collect_vec();
    println!("  multi_cartesian_product {mp:?}");

    println!(
        "  combinations(2)     {:?}",
        (1..=4).combinations(2).collect_vec()
    );
    println!(
        "  permutations(2)     {:?}",
        (1..=3).permutations(2).collect_vec()
    );
    println!(
        "  powerset            {:?}",
        (1..=3).powerset().collect_vec()
    );
    println!("  组合数：C(10,3) = {}", (1..=10).combinations(3).count());
}

fn step6_multi_iter() {
    println!("\n== 步骤 6: 多路合并 ==");
    // zip_longest：以长的为准，缺的用 EitherOrBoth::Left / Right 表示
    let a = [1, 2, 3];
    let b = ["x", "y"];
    for pair in a.iter().zip_longest(b.iter()) {
        match pair {
            EitherOrBoth::Both(n, s) => print!("  Both({n},{s})"),
            EitherOrBoth::Left(n) => print!("  Left({n})"),
            EitherOrBoth::Right(s) => print!("  Right({s})"),
        }
    }
    println!();

    // izip!：任意个数迭代器 zip，结果是平铺的元组（标准库嵌套 zip 会得到 ((a,b),c)）
    let names = ["a", "b"];
    let ages = [30, 40];
    let cities = ["北京", "上海"];
    println!(
        "  izip!             {:?}",
        izip!(names, ages, cities).collect_vec()
    );

    println!(
        "  interleave        {:?}",
        [1, 3, 5].iter().interleave([2, 4, 6].iter()).collect_vec()
    );
    // merge：两个“已排序”的迭代器归并成一个有序迭代器
    println!(
        "  merge             {:?}",
        [1, 4, 7].iter().merge([2, 3, 9].iter()).collect_vec()
    );
    // kmerge：k 路归并
    println!(
        "  kmerge            {:?}",
        vec![vec![1, 5], vec![2, 6], vec![0, 9]]
            .into_iter()
            .kmerge()
            .collect_vec()
    );
    // zip_eq：两个迭代器长度不等就 panic（用于断言“应该一样长”）
    println!(
        "  zip_eq            {:?}",
        [1, 2].iter().zip_eq(["a", "b"].iter()).collect_vec()
    );
}

fn step7_queries() {
    println!("\n== 步骤 7: 查询 ==");
    let v = [3, 8, 2, 8, 1];
    println!("  minmax            {:?}", v.iter().minmax());
    println!(
        "  position_max      {:?}（并列取最后）",
        v.iter().position_max()
    );
    println!("  position_min      {:?}", v.iter().position_min());
    println!(
        "  all_equal         {} / {}",
        [1, 1, 1].iter().all_equal(),
        v.iter().all_equal()
    );
    println!(
        "  all_unique        {} / {}",
        [1, 2, 3].iter().all_unique(),
        v.iter().all_unique()
    );
    // exactly_one：恰好一个元素，否则返回 Err（里面带着迭代器，可以查看多出的）
    println!("  exactly_one       {:?}", [42].iter().exactly_one().ok());
    println!(
        "  exactly_one(多了) {}",
        [1, 2].iter().exactly_one().is_err()
    );
    println!(
        "  at_most_one       {:?}",
        Vec::<i32>::new()
            .iter()
            .at_most_one()
            .map(|o| o.copied())
            .ok()
    );
    println!(
        "  find_position     {:?}",
        v.iter().find_position(|&&x| x < 3)
    );
    println!(
        "  sum1 / product1   {:?} / {:?}",
        (1..=4).sum1::<i32>(),
        std::iter::empty::<i32>().product1::<i32>()
    );
}

fn step8_errors() {
    println!("\n== 步骤 8: 与 Result 结合 ==");
    let good = ["1", "2", "3"];
    let bad = ["1", "x", "3"];
    // process_results：把 Iterator<Item = Result<T,E>> 当作 Iterator<Item = T> 处理，遇到 Err 就中止并返回 Err
    let r: Result<i32, _> =
        itertools::process_results(good.iter().map(|s| s.parse::<i32>()), |it| it.sum());
    println!("  process_results (good)  {r:?}");
    let r: Result<i32, _> =
        itertools::process_results(bad.iter().map(|s| s.parse::<i32>()), |it| it.sum());
    println!("  process_results (bad)   {r:?}");

    // partition_map：一次遍历分成两种不同类型的集合
    let (nums, errs): (Vec<i32>, Vec<String>) =
        ["1", "a", "3", "b"]
            .iter()
            .partition_map(|s| match s.parse::<i32>() {
                Ok(n) => itertools::Either::Left(n),
                Err(_) => itertools::Either::Right(s.to_string()),
            });
    println!("  partition_map           数字 {nums:?}，非数字 {errs:?}");

    // map_ok / filter_ok / flatten_ok：对 Iterator<Item=Result<..>> 逐个操作 Ok 里面的值
    let r = ["1", "2", "x"]
        .iter()
        .map(|s| s.parse::<i32>())
        .map_ok(|n| n * 10)
        .collect_vec();
    println!("  map_ok                  {r:?}");
    // try_collect：收集 Result 到集合，遇错返回 Err（标准库 collect::<Result<_,_>>() 的同义写法，类型推断更友好）
    let r: Result<Vec<i32>, _> = ["1", "2"].iter().map(|s| s.parse::<i32>()).try_collect();
    println!("  try_collect             {r:?}");
}

fn step9_misc() {
    println!("\n== 步骤 9: 其它好用的 ==");
    // fold_while：可提前结束的 fold；比 try_fold 更直观，但要写 Continue/Done
    let r = (1..=100).fold_while(0, |acc, x| {
        if acc + x > 20 {
            itertools::FoldWhile::Done(acc)
        } else {
            itertools::FoldWhile::Continue(acc + x)
        }
    });
    println!(
        "  fold_while            {:?}（累加不超过 20）",
        r.into_inner()
    );

    // coalesce：把相邻元素按条件“合并”成一个
    let merged = [1, 2, 3, 10, 11, 20]
        .iter()
        .copied()
        .coalesce(|a, b| if b - a == 1 { Ok(b) } else { Err((a, b)) })
        .collect_vec();
    println!("  coalesce（连续段取尾）  {merged:?}");

    // with_position：告诉你每个元素是第一个/中间/最后一个/唯一一个（拼 JSON、逗号分隔很有用）
    let mut out = String::from("[");
    for (pos, x) in ["a", "b", "c"].iter().with_position() {
        out.push_str(x);
        if matches!(pos, Position::First | Position::Middle) {
            out.push_str(", ");
        }
    }
    out.push(']');
    println!("  with_position         {out}");

    // take_while_ref：不吞掉第一个不满足条件的元素（对比标准库 take_while）
    let mut it = 1..10;
    let head = it.take_while_ref(|&x| x < 4).collect_vec();
    let rest = it.collect_vec();
    println!("  take_while_ref        {head:?} | {rest:?}（4 没有丢）");

    println!("  注意：itertools 0.14 里没有 `.step()`（编译器会报 E0599），请用标准库的 step_by");
}
