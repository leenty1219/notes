//! # c13_perf_loops_vs_iters：循环 vs 迭代器的性能对比（零成本抽象）
//!
//! 运行（必须 release，debug 模式下迭代器没被优化，数字没有意义）：
//! `cargo run --release -p lab --bin c13_perf_loops_vs_iters`
//!
//! 做法：同一个任务写成“手写 for 循环”和“迭代器链”两个版本，各跑若干轮，取中位数耗时。
//! 用 `std::time::Instant` 计时，用 `std::hint::black_box` 阻止编译器把整个计算常量折叠掉。
//!
//! 观察：
//! - 在 release 下，各组两个版本的耗时通常处在同一个数量级、往往非常接近；
//!   有些组迭代器更快（省掉下标越界检查），有些组手写更快（迭代器链没被完美向量化时）。
//! - 具体数字取决于 CPU、编译器版本、系统负载，每次运行都不同；本程序不给出“正确的比例”，只给你自己量一次的方法。
//! - 在 debug 模式下运行，迭代器版本常常慢好几倍（没有内联），这是 debug 慢，不是迭代器慢。
//!
//! ## 试着改改
//! 1. 对比 `cargo run -p lab --bin c13_perf_loops_vs_iters`（debug）与 `--release`，体会优化器的作用。
//! 2. 把 `N` 改小（比如 1_000）：计时精度变差、噪声变大；改大（比如 50_000_000）则更稳定但更慢。
//! 3. 删掉 `black_box`：release 下优化器可能把整个循环直接算成常数，耗时接近 0（这正是 black_box 存在的原因）。
//! 4. 把“下标循环”组里的 `data[i]` 改成 `data.get(i).unwrap()` 并观察变化。
//! 5. 想要严肃的基准测试请用第三方 `criterion`（稳定版）或 nightly 的 `#[bench]`，见 docs/x05-debugging-and-performance.md。

use std::hint::black_box;
use std::time::{Duration, Instant};

const N: usize = 5_000_000;
const ROUNDS: usize = 11;

/// 运行 `f` 共 ROUNDS 轮，返回（中位数耗时，最后一轮的结果）。
/// 结果必须被使用（最后返回），这样优化器不敢把计算整个丢掉。
fn bench<R: std::fmt::Debug + PartialEq>(mut f: impl FnMut() -> R) -> (Duration, R) {
    let mut times = Vec::with_capacity(ROUNDS);
    let mut last = f(); // 预热一次（填充缓存、触发页面分配）
    for _ in 0..ROUNDS {
        let start = Instant::now();
        last = black_box(f());
        times.push(start.elapsed());
    }
    times.sort();
    (times[ROUNDS / 2], last)
}

fn report<R: std::fmt::Debug + PartialEq>(
    title: &str,
    a_name: &str,
    a: impl FnMut() -> R,
    b_name: &str,
    b: impl FnMut() -> R,
) {
    let (ta, ra) = bench(a);
    let (tb, rb) = bench(b);
    assert_eq!(ra, rb, "两个版本必须算出同样的结果");
    println!("  {title}");
    println!("    {a_name:<14}: {ta:>10.2?}");
    println!("    {b_name:<14}: {tb:>10.2?}");
    let (fa, fb) = (ta.as_secs_f64(), tb.as_secs_f64());
    if fa > 0.0 && fb > 0.0 {
        println!(
            "    {b_name} / {a_name} ≈ {:.2}（<1 表示后者更快；每次运行都会有波动）",
            fb / fa
        );
    }
    println!("    结果校验: {ra:?}");
}

// 下标循环是故意写的“手写对照组”，clippy 会建议改成迭代器。
#[allow(clippy::needless_range_loop)]
fn main() {
    println!("== 编译模式 ==");
    if cfg!(debug_assertions) {
        println!("  当前是 debug 构建：数字仅供对比“没优化时有多慢”。请用 --release 再跑一遍。");
    } else {
        println!("  当前是 release 构建：这才是有意义的对比。");
    }
    println!("  每组跑 {ROUNDS} 轮取中位数，数据规模 N = {N}");

    // 准备数据：用简单的线性同余发生器，避免引入 rand
    let mut seed = 12345_u64;
    let data: Vec<u32> = (0..N)
        .map(|_| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as u32 % 1000
        })
        .collect();
    let data = black_box(data);

    println!("\n== 1. 求和：下标循环 vs for-in vs 迭代器 sum ==");
    report(
        "sum(u64)",
        "下标 for i",
        || {
            let mut s = 0u64;
            for i in 0..data.len() {
                s += data[i] as u64; // 每次访问都有（可能被消除的）越界检查
            }
            s
        },
        "iter().sum",
        || data.iter().map(|&x| x as u64).sum::<u64>(),
    );
    report(
        "sum(u64)",
        "for x in &v",
        || {
            let mut s = 0u64;
            for &x in &data {
                s += x as u64;
            }
            s
        },
        "iter().sum",
        || data.iter().map(|&x| x as u64).sum::<u64>(),
    );

    println!("\n== 2. 过滤 + 变换 + 求和：手写 if 循环 vs filter/map/sum ==");
    report(
        "偶数平方和",
        "手写循环",
        || {
            let mut s = 0u64;
            for &x in &data {
                if x % 2 == 0 {
                    s += (x as u64) * (x as u64);
                }
            }
            s
        },
        "迭代器链",
        || {
            data.iter()
                .filter(|&&x| x % 2 == 0)
                .map(|&x| (x as u64) * (x as u64))
                .sum::<u64>()
        },
    );

    println!("\n== 3. 点积：zip 的写法 ==");
    let other: Vec<u32> = data.iter().rev().copied().collect();
    let other = black_box(other);
    report(
        "dot product",
        "下标循环",
        || {
            let mut s = 0u64;
            for i in 0..data.len() {
                s += data[i] as u64 * other[i] as u64;
            }
            s
        },
        "zip+map+sum",
        || {
            data.iter()
                .zip(&other)
                .map(|(&a, &b)| a as u64 * b as u64)
                .sum::<u64>()
        },
    );

    println!("\n== 4. 查找：手写 loop+break vs position ==");
    let needle = black_box(1001_u32); // data 里的值都 < 1000，所以会扫完整个数组
    report(
        "找不到的元素",
        "手写循环",
        || {
            let mut found = None;
            for (i, &x) in data.iter().enumerate() {
                if x == needle {
                    found = Some(i);
                    break;
                }
            }
            found
        },
        "position",
        || data.iter().position(|&x| x == needle),
    );

    println!("\n== 5. 字符串：官方 13.4 的 search 对比（for+push vs filter+collect）==");
    let text: String = (0..200_000)
        .map(|i| {
            if i % 7 == 0 {
                "the quick brown fox\n"
            } else {
                "lorem ipsum dolor sit amet\n"
            }
        })
        .collect();
    let text = black_box(text);
    let query = black_box("fox");
    report(
        "统计包含 fox 的行数",
        "for + push",
        || {
            let mut results = Vec::new();
            for line in text.lines() {
                if line.contains(query) {
                    results.push(line);
                }
            }
            results.len()
        },
        "filter+collect",
        || {
            text.lines()
                .filter(|line| line.contains(query))
                .collect::<Vec<_>>()
                .len()
        },
    );

    println!("\n== 说明 ==");
    println!("  - 零成本抽象的意思是：你用迭代器不会比手写更慢（大致上），不是“永远一样快”。");
    println!(
        "  - 影响因素：内联、循环展开、自动向量化（SIMD）、越界检查消除；这些都是优化器的活，所以要 --release。"
    );
    println!(
        "  - 想看汇编验证：`cargo rustc --release -p lab --bin c13_perf_loops_vs_iters -- --emit asm`，或使用 godbolt.org。"
    );
}
