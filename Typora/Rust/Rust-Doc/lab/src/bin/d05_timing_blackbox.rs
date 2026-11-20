//! # d05_timing_blackbox：Instant 微基准、black_box、debug vs release
//!
//! 运行（慢）：`cargo run -p lab --bin d05_timing_blackbox`
//! 运行（快）：`cargo run --release -p lab --bin d05_timing_blackbox`
//! 观察：同一段代码 debug 和 release 的耗时差距（常常 10~100 倍）；
//!       不加 black_box 时，release 下优化器可能把整个计算直接算没（耗时≈0）。
//!
//! 试着改改：
//! 1. 去掉 `black_box(...)`，在 release 下重跑，观察耗时骤降。
//! 2. 把 `N` 改成 `10_000_000`，对比 debug/release 比例。
//! 3. 把 `sum_loop` 里的 `+=` 换成 `wrapping_add`，在 debug 下的耗时变化（省掉了溢出检查）。
//! 4. 把 `Vec::with_capacity(N)` 改成 `Vec::new()`，观察推入阶段的耗时变化。
//!
//! 注意：这是"够用的微基准"。严肃的测量请用 criterion（见 x05 文档）。

use std::collections::{HashMap, LinkedList};
use std::hint::black_box;
use std::time::Instant;

const N: u64 = 2_000_000;

fn time<R>(label: &str, f: impl FnOnce() -> R) -> R {
    let start = Instant::now();
    let r = f();
    println!("  {label:<28} {:>10.2?}", start.elapsed());
    r
}

fn sum_loop(v: &[u64]) -> u64 {
    let mut s = 0u64;
    #[allow(clippy::needless_range_loop)] // 故意写下标循环，和迭代器版本对比
    for i in 0..v.len() {
        s = s.wrapping_add(v[i]); // 带下标：有边界检查（优化器通常能消掉）
    }
    s
}

fn sum_iter(v: &[u64]) -> u64 {
    v.iter().fold(0u64, |a, &b| a.wrapping_add(b))
}

fn main() {
    let profile = if cfg!(debug_assertions) {
        "debug（未优化）"
    } else {
        "release（已优化）"
    };
    println!("当前构建：{profile}\n");

    println!("1. 填充 Vec：with_capacity vs 不预分配");
    time("Vec::new + push", || {
        let mut v = Vec::new();
        for i in 0..N {
            v.push(i);
        }
        black_box(v)
    });
    let v = time("Vec::with_capacity + push", || {
        let mut v = Vec::with_capacity(N as usize);
        for i in 0..N {
            v.push(i);
        }
        v
    });

    println!("2. 求和：下标循环 vs 迭代器（black_box 防止结果被常量折叠）");
    time("for i in 0..len", || black_box(sum_loop(black_box(&v))));
    time("iter().fold", || black_box(sum_iter(black_box(&v))));
    time("iter().sum()", || {
        black_box(black_box(&v).iter().sum::<u64>())
    });

    println!("3. 缓存局部性：Vec vs LinkedList 遍历");
    let list: LinkedList<u64> = v.iter().copied().take(500_000).collect();
    let small: Vec<u64> = v.iter().copied().take(500_000).collect();
    time("Vec 遍历 500k", || {
        black_box(black_box(&small).iter().sum::<u64>())
    });
    time("LinkedList 遍历 500k", || {
        black_box(black_box(&list).iter().sum::<u64>())
    });

    println!("4. 哈希表：预分配容量");
    time("HashMap::new 插入 200k", || {
        let mut m = HashMap::new();
        for i in 0..200_000u64 {
            m.insert(i, i);
        }
        black_box(m)
    });
    time("HashMap::with_capacity 200k", || {
        let mut m = HashMap::with_capacity(200_000);
        for i in 0..200_000u64 {
            m.insert(i, i);
        }
        black_box(m)
    });

    println!("5. 字符串：反复 format! vs 复用 String + push_str");
    time("每次 format! 新建 100k", || {
        let mut n = 0;
        for i in 0..100_000 {
            n += format!("item-{i}").len();
        }
        black_box(n)
    });
    time("复用 buf (write!) 100k", || {
        use std::fmt::Write;
        let mut buf = String::with_capacity(32);
        let mut n = 0;
        for i in 0..100_000 {
            buf.clear();
            write!(buf, "item-{i}").unwrap();
            n += buf.len();
        }
        black_box(n)
    });
}
