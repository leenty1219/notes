//! # c08_vec_slices —— 切片、排序、二分查找、iter/iter_mut/into_iter、二维 Vec
//!
//! 运行:`cargo run -p lab --bin c08_vec_slices`
//!
//! 对应文档:docs/ch08-collections.md 的「切片与排序」「二维 Vec」两节。
//!
//! ## 观察什么
//! - `iter()` / `iter_mut()` / `into_iter()` 产出的元素类型分别是 `&T` / `&mut T` / `T`。
//! - `sort` 稳定、`sort_unstable` 不稳定(但通常更快、不额外分配内存)。
//! - `f64` 不能直接 `sort()`(没实现 `Ord`),要用 `sort_by(|a, b| a.total_cmp(b))`。
//! - `binary_search` 返回 `Result<usize, usize>`:`Ok(下标)` 找到,`Err(应插入的位置)` 没找到。
//! - 切片模式匹配 `[first, .., last]`、`[head, rest @ ..]`。
//!
//! ## 试着改改
//! 1. 把 `vec![1.5, 0.2, 9.9]` 直接 `.sort()`,看 **E0277**(`f64: Ord` 不满足)。
//! 2. 在 `step_two_d` 里同时 `let a = &mut grid[0]; let b = &mut grid[1];`,
//!    看 **E0499**(同一个 Vec 不能同时两次可变借用),再改用 `split_at_mut` 或 `swap`。
//! 3. 对**没排序**的 Vec 调用 `binary_search`,结果是"未指定"(不会 UB,但答案没意义)。
//! 4. 把 `windows(3)` 改成 `windows(0)`,会 panic:`window size must be non-zero`。
// 演示用:这里故意用 vec!/push 等写法来展示 API,所以关掉对应的 clippy 提示
#![allow(clippy::useless_vec)]

use std::panic::{self, AssertUnwindSafe};

fn main() {
    // 让 panic 只打印一行,方便对照输出
    panic::set_hook(Box::new(|info| {
        println!("   (panic 钩子){}", info.payload_as_str().unwrap_or("?"));
    }));

    step_iter_kinds();
    step_slices();
    step_windows_chunks();
    step_sort();
    step_binary_search();
    step_slice_patterns();
    step_two_d();
}

fn step_iter_kinds() {
    println!("【步骤 1】iter / iter_mut / into_iter 的元素类型");
    let mut v = vec![String::from("a"), String::from("b")];

    // iter():产出 &String,只读,v 之后还能用
    for s in v.iter() {
        let _: &String = s; // 类型标注失败的话会编译报错 —— 这是验证类型的小技巧
        print!(" iter→{s}");
    }
    println!();

    // iter_mut():产出 &mut String,可原地修改
    for s in v.iter_mut() {
        let _: &mut String = s;
        s.push('!');
    }
    println!("  iter_mut 之后: {v:?}");

    // into_iter():产出 String(按值),v 被消耗
    let mut owned = Vec::new();
    for s in v.into_iter() {
        let s: String = s;
        owned.push(s);
    }
    println!("  into_iter 搬出来的: {owned:?}(原来的 v 已经不能用了)");

    // for 循环的三种写法其实是语法糖:
    //   for x in v      == v.into_iter()
    //   for x in &v     == v.iter()
    //   for x in &mut v == v.iter_mut()
    // 对 Copy 类型想要值:v.iter().copied() / .cloned()
    let nums = vec![1, 2, 3];
    let doubled: Vec<i32> = nums.iter().map(|&x| x * 2).collect();
    let total: i32 = nums.iter().copied().sum();
    println!("  map: {doubled:?},copied().sum(): {total}");
}

fn step_slices() {
    println!("【步骤 2】切片 &[T] 与 &mut [T]");
    let v = vec![10, 20, 30, 40, 50];
    let s: &[i32] = &v[1..4]; // 切片 = 指针 + 长度,不拥有数据
    println!("  &v[1..4] = {s:?},len={}", s.len());
    println!(
        "  &v[..2]={:?} &v[3..]={:?} &v[..]={:?}",
        &v[..2],
        &v[3..],
        &v[..]
    );
    println!("  &v[1..=2] = {:?}", &v[1..=2]);

    // 函数参数优先写 &[T] 而不是 &Vec<T>:Vec、数组、切片都能传
    fn sum(xs: &[i32]) -> i32 {
        xs.iter().sum()
    }
    println!(
        "  sum(&v)={} sum(&[1,2,3])={} sum(&v[2..])={}",
        sum(&v),
        sum(&[1, 2, 3]),
        sum(&v[2..])
    );

    let (left, right) = v.split_at(2);
    println!("  split_at(2): {left:?} | {right:?}");
    if let Some((first, rest)) = v.split_first() {
        println!("  split_first: {first} + {rest:?}");
    }
    println!("  starts_with(&[10,20])={}", v.starts_with(&[10, 20]));

    // 范围越界会 panic,get(range) 则返回 None
    println!("  v.get(3..10) = {:?}", v.get(3..10));
    let r = panic::catch_unwind(AssertUnwindSafe(|| v[3..10].len()));
    println!("  &v[3..10]    => is_err={}", r.is_err());

    // split_at_mut:同时拿到同一个 Vec 的两段可变切片(不重叠,所以安全)
    let mut m = vec![1, 2, 3, 4];
    let (a, b) = m.split_at_mut(2);
    a[0] += b[0]; // 1 + 3
    b[1] += a[1]; // 4 + 2
    println!("  split_at_mut 之后: {m:?}");
}

fn step_windows_chunks() {
    println!("【步骤 3】windows / chunks");
    let v = [1, 2, 3, 4, 5, 6, 7];
    // windows(n):长度为 n 的"滑动窗口",相邻窗口重叠
    let w: Vec<&[i32]> = v.windows(3).collect();
    println!("  windows(3): {w:?}");
    let rising = v.windows(2).all(|p| p[0] < p[1]);
    println!("  严格递增吗?{rising}");

    // chunks(n):不重叠地切块,最后一块可能不足 n
    println!("  chunks(3): {:?}", v.chunks(3).collect::<Vec<_>>());
    // chunks_exact(n):只给整块,余数用 remainder() 取
    let ce = v.chunks_exact(3);
    println!("  chunks_exact(3).remainder(): {:?}", ce.remainder());
    println!("  rchunks(3): {:?}", v.rchunks(3).collect::<Vec<_>>());

    // split:按元素分隔
    let parts: Vec<&[i32]> = v.split(|x| x % 3 == 0).collect();
    println!("  split(3 的倍数): {parts:?}");
}

#[derive(Debug, Clone)]
struct Person {
    name: &'static str,
    age: u32,
}

fn step_sort() {
    println!("【步骤 4】sort 家族");
    let mut v = vec![5, 3, 8, 1, 9, 2];
    v.sort();
    println!("  sort                : {v:?}");
    v.sort_by(|a, b| b.cmp(a)); // 降序:交换 a、b
    println!("  sort_by(降序)       : {v:?}");
    v.sort_unstable(); // 不保证相等元素的相对顺序,但通常更快
    println!("  sort_unstable       : {v:?}");
    v.sort_by_key(|x| std::cmp::Reverse(*x)); // Reverse 包装 = 降序
    println!("  sort_by_key(Reverse): {v:?}");

    // 浮点数没有全序(NaN),要显式选比较方式
    let mut f = vec![1.5, -0.2, 9.9, f64::NAN, 3.3];
    f.sort_by(|a, b| a.total_cmp(b)); // IEEE 754 全序:NaN 排最后
    println!("  f64 total_cmp       : {f:?}");

    // 结构体:先按年龄,再按名字(元组比较 = 字典序)
    let mut people = vec![
        Person {
            name: "Cathy",
            age: 30,
        },
        Person {
            name: "Bob",
            age: 25,
        },
        Person {
            name: "Alice",
            age: 30,
        },
    ];
    people.sort_by_key(|p| (p.age, p.name));
    println!(
        "  按 (age, name)      : {:?}",
        people.iter().map(|p| p.name).collect::<Vec<_>>()
    );
    // key 计算很贵时用 sort_by_cached_key(每个元素只算一次 key)
    people.sort_by_cached_key(|p| p.name.to_lowercase());
    println!(
        "  sort_by_cached_key  : {:?}",
        people.iter().map(|p| p.name).collect::<Vec<_>>()
    );

    // 稳定性:sort 保持"相等元素"的原有相对顺序
    let mut pairs = vec![(1, 'b'), (0, 'z'), (1, 'a'), (0, 'y')];
    pairs.sort_by_key(|p| p.0);
    println!("  稳定排序            : {pairs:?}  <- 同为 1 的 (1,'b') 仍在 (1,'a') 前面");

    println!("  is_sorted()         : {}", [1, 2, 2, 3].is_sorted());
}

fn step_binary_search() {
    println!("【步骤 5】binary_search(前提:已排序)");
    let v = [1, 3, 5, 7, 9, 11];
    println!("  找 7  : {:?}", v.binary_search(&7));
    println!(
        "  找 4  : {:?}  <- Err(2) 表示插到下标 2 能保持有序",
        v.binary_search(&4)
    );
    println!("  找 100: {:?}", v.binary_search(&100));

    // 利用 Err 的下标做"有序插入"
    let mut sorted = vec![1, 3, 5, 9];
    let pos = sorted.binary_search(&7).unwrap_or_else(|p| p);
    sorted.insert(pos, 7);
    println!("  有序插入 7: {sorted:?}");

    // binary_search_by_key / partition_point
    let people = [("a", 10), ("b", 20), ("c", 30)];
    println!(
        "  by_key(&20): {:?}",
        people.binary_search_by_key(&20, |&(_, n)| n)
    );
    println!(
        "  partition_point(<25): {}",
        people.partition_point(|&(_, n)| n < 25)
    );
}

fn step_slice_patterns() {
    println!("【步骤 6】切片的模式匹配");
    fn describe(s: &[i32]) -> String {
        match s {
            [] => "空".to_string(),
            [x] => format!("只有一个 {x}"),
            [first, .., last] if first == last => format!("首尾相同 {first}"),
            [first, rest @ ..] => format!("首 {first},余下 {} 个", rest.len()),
        }
    }
    for s in [&[][..], &[7], &[1, 2, 1], &[1, 2, 3, 4]] {
        println!("  {s:?} => {}", describe(s));
    }

    // 递归求和:经典的 [head, tail @ ..] 写法
    fn sum(s: &[i32]) -> i32 {
        match s {
            [] => 0,
            [h, t @ ..] => h + sum(t),
        }
    }
    println!("  递归 sum([1,2,3,4]) = {}", sum(&[1, 2, 3, 4]));

    // let-else / if let 配合切片
    let args = vec!["prog", "--name", "rust"];
    if let [_, flag, value] = args.as_slice() {
        println!("  解析参数: {flag} = {value}");
    }
}

fn step_two_d() {
    println!("【步骤 7】二维 Vec 与坑");
    // vec![行; n] 会把"行"克隆 n 次 —— 每行是独立的 Vec,不会共享
    let mut grid = vec![vec![0; 4]; 3];
    grid[1][2] = 7;
    println!("  3x4 网格: {grid:?}");

    // 坑 1:行是独立的堆分配,不是连续内存;大网格(图像/矩阵)更常用一维 Vec + 下标换算
    let (rows, cols) = (3, 4);
    let mut flat = vec![0; rows * cols];
    let (row, col) = (1, 2);
    flat[row * cols + col] = 7;
    println!("  一维存储: {flat:?}(下标 = row*cols + col)");

    // 坑 2:不能同时可变借用两行。用 swap / split_at_mut / 先 clone 再写
    grid.swap(0, 1); // 交换整行,不需要两个借用
    println!("  swap 两行后: {grid:?}");
    let (top, bottom) = grid.split_at_mut(1);
    top[0][0] = bottom[0][0] + 100; // 同时可变访问第 0 行和第 1 行
    println!("  split_at_mut 后: {grid:?}");

    // 坑 3:每行长度可以不同("锯齿数组"),按 grid[r][c] 取值前要自己保证不越界
    let jagged = vec![vec![1], vec![1, 2], vec![1, 2, 3]];
    let safe = jagged.get(1).and_then(|row| row.get(2));
    println!("  jagged.get(1).get(2) = {safe:?}");

    // 遍历:行、列、同时拿下标
    for (r, row) in grid.iter().enumerate() {
        for (c, v) in row.iter().enumerate() {
            if *v != 0 {
                println!("  非零 ({r},{c}) = {v}");
            }
        }
    }

    // 转置:一行 collect 嵌套迭代器
    let m = [[1, 2, 3], [4, 5, 6]];
    let t: Vec<Vec<i32>> = (0..3)
        .map(|c| m.iter().map(|row| row[c]).collect())
        .collect();
    println!("  转置: {t:?}");
}
