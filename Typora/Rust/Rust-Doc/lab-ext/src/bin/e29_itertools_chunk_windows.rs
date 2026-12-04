//! # e29 · itertools 分块与滑窗：chunk_by、tuple_windows、unique、minmax
//!
//! 运行：`cargo run -p lab-ext --bin e29_itertools_chunk_windows`
//!
//! 与 e13_itertools / e15_itertools 的区别：这里只讲“分块与滑窗”这一条线，
//! 以及 `chunk_by` 只合并相邻元素的语义。
//!
//! 观察什么：
//! - `chunk_by` 只合并**连续**相同 key 的元素。想全局分组，先排序，或用 `into_group_map_by`；
//! - `tuple_windows` 产生重叠的滑动窗口：n 个元素的三元窗口有 n-2 个；
//! - `unique` 保留每个值第一次出现的位置，后面的重复项丢弃，顺序不变；
//! - `sorted_by_key` 是稳定排序，同 key 保持原顺序；`minmax` 一次遍历同时得到最小和最大；
//! - `join` 直接拼成字符串，不需要中间 Vec。
//!
//! 试着改改：
//! 1. 对 `chunk_by` 的输入先 `.sorted()` 再分组，观察同首字母的元素被合并成一组；
//! 2. 把第 3 步 `triples` 的类型标注从 `(i32, i32, i32)` 改成 `(i32, i32)`，观察窗口变成二元并且数量增多；
//! 3. 把 `unique()` 换成 `dedup()`，对比只去相邻重复时的结果；
//! 4. 把第 6 步循环里的 `vec![7]` 删掉，`OneElement` 分支就不再出现。

use itertools::{Itertools, MinMaxResult};

fn step(title: &str) {
    println!("\n── {title} ──");
}

fn main() {
    let words = [
        "apple",
        "avocado",
        "banana",
        "blueberry",
        "cherry",
        "apricot",
    ];

    step("1. chunk_by：只合并连续相同的 key");
    for (key, group) in &words.iter().chunk_by(|w| w.chars().next().unwrap_or('?')) {
        println!("{key}: {:?}", group.collect_vec());
    }
    println!("↑ 末尾的 apricot 没有并入前面的 a 组，因为中间隔着 banana 等元素");

    step("2. 想要全局分组：先排序，再 chunk_by");
    let sorted: Vec<&str> = words.iter().copied().sorted().collect();
    for (key, group) in &sorted.iter().chunk_by(|w| w.chars().next().unwrap_or('?')) {
        println!("{key}: {:?}", group.collect_vec());
    }

    step("3. tuple_windows：重叠滑窗");
    let v = [1, 4, 9, 16, 25];
    let diffs: Vec<i32> = v.iter().tuple_windows().map(|(a, b)| b - a).collect();
    println!("相邻差: {diffs:?}");
    let triples: Vec<(i32, i32, i32)> = v.iter().copied().tuple_windows().collect();
    println!("三元窗口（{} 个）: {triples:?}", triples.len());
    let rising: Vec<usize> = [12, 15, 14, 18, 17]
        .iter()
        .tuple_windows()
        .positions(|(a, b)| b > a)
        .collect();
    println!("上升对的起点下标: {rising:?}");

    step("4. unique 与 dedup：保留首次出现 vs 只去相邻");
    let data = [3, 1, 3, 2, 1, 2, 2];
    println!("unique: {:?}", data.iter().copied().unique().collect_vec());
    println!("dedup : {:?}", data.iter().copied().dedup().collect_vec());

    step("5. sorted_by_key：稳定排序");
    let people = [("ada", 30), ("bob", 25), ("cy", 30), ("dee", 25)];
    let by_age: Vec<&(&str, i32)> = people.iter().sorted_by_key(|p| p.1).collect();
    println!("按年龄: {by_age:?}");

    step("6. minmax：一次遍历得到最小和最大");
    for input in [vec![5, 1, 9, 3], vec![7], vec![]] {
        match input.iter().minmax() {
            MinMaxResult::MinMax(lo, hi) => println!("min={lo} max={hi}"),
            MinMaxResult::OneElement(x) => println!("只有一个元素: {x}"),
            MinMaxResult::NoElements => println!("空输入"),
        }
    }

    step("7. join：直接拼接成字符串");
    println!("{}", words.iter().take(3).join(" | "));
    println!("{}", data.iter().copied().unique().join(","));
}
