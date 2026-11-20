//! # c13_cacher_memo：把闭包存进结构体 —— 记忆化（memoization）/ 惰性缓存
//!
//! 运行：`cargo run -p lab --bin c13_cacher_memo`
//!
//! 这是老版 Rust 官方书（第一版 ch13）里的经典例题：`Cacher<T>` 保存一个耗时闭包和它的计算结果，
//! 同样的输入第二次调用直接返回缓存。新版书去掉了它，但它仍然是学“结构体里放闭包”的最好例子。
//!
//! 观察：
//! - 步骤 1：`Cacher<F>` 单值缓存，以及它的“bug”：换一个参数仍返回旧结果。
//! - 步骤 2：改进版：用 `HashMap<K, V>` 缓存多个键。
//! - 步骤 3：`OnceCell` / `LazyCell`（标准库 std::cell）实现“只算一次”，不用自己写。
//! - 步骤 4：用闭包包装任意函数的记忆化 `memoize`；递归函数的记忆化用显式传 `&mut HashMap`。
//! - 步骤 5：`Option::get_or_insert_with` / `HashMap::entry().or_insert_with` 都是“惰性缓存”的积木。
//!
//! ## 试着改改
//! 1. 把步骤 1 的 `Cacher::value` 里 `if let Some(v) = self.value` 删掉，永远重新计算，观察“计算中…”出现次数。
//! 2. 把 `Cacher<F, K, V>` 的 `K: Hash + Eq` 去掉：E0599（`HashMap::get` 等方法在 `K` 不满足约束时不可用）。
//! 3. 在步骤 3 里对 `LazyCell` 的初始化闭包加 `move` 并在外面再使用被捕获变量：E0382。
//! 4. 把步骤 4 中 `fib_memo` 的 `memo: &mut HashMap` 改成 `&HashMap`：E0596。

use std::cell::{LazyCell, OnceCell};
use std::collections::HashMap;
use std::hash::Hash;

// ---------------------------------------------------------------------------
// 步骤 1：单值 Cacher（老版官方书）
// ---------------------------------------------------------------------------

/// 保存一个闭包和一份可能的计算结果。
struct Cacher<F: Fn(u64) -> u64> {
    calculation: F,
    value: Option<u64>,
}

impl<F: Fn(u64) -> u64> Cacher<F> {
    fn new(calculation: F) -> Cacher<F> {
        Cacher {
            calculation,
            value: None,
        }
    }

    fn value(&mut self, arg: u64) -> u64 {
        match self.value {
            Some(v) => v, // 命中缓存：不管 arg 是什么都直接返回（这就是它的 bug）
            None => {
                let v = (self.calculation)(arg);
                self.value = Some(v);
                v
            }
        }
    }
}

fn slow_square(x: u64) -> u64 {
    println!("    （计算中… {x} 的平方，假装很慢）");
    x * x
}

fn step1_single_value_cacher() {
    println!("== 步骤 1: 单值 Cacher 与它的 bug ==");
    let mut c = Cacher::new(slow_square);
    println!("  第一次 value(3) = {}", c.value(3));
    println!(
        "  第二次 value(3) = {}（没有“计算中”输出 = 命中缓存）",
        c.value(3)
    );
    println!(
        "  value(4) = {}  <- 错！应该是 16，却返回了旧结果；因为只缓存了一个值",
        c.value(4)
    );
}

// ---------------------------------------------------------------------------
// 步骤 2：HashMap 版
// ---------------------------------------------------------------------------

struct MapCacher<F, K, V>
where
    F: Fn(&K) -> V,
{
    f: F,
    cache: HashMap<K, V>,
    hits: u32,
    misses: u32,
}

impl<F, K, V> MapCacher<F, K, V>
where
    F: Fn(&K) -> V,
    K: Hash + Eq + Clone,
    V: Clone,
{
    fn new(f: F) -> Self {
        MapCacher {
            f,
            cache: HashMap::new(),
            hits: 0,
            misses: 0,
        }
    }

    fn get(&mut self, key: K) -> V {
        if let Some(v) = self.cache.get(&key) {
            self.hits += 1;
            return v.clone();
        }
        self.misses += 1;
        let v = (self.f)(&key);
        self.cache.insert(key, v.clone());
        v
    }
}

fn step2_map_cacher() {
    println!("\n== 步骤 2: HashMap 版 Cacher ==");
    let mut c = MapCacher::new(|s: &String| {
        println!("    （计算中… 统计 {s:?} 的字符数）");
        s.chars().count()
    });
    for word in ["你好", "hello", "你好", "hello", "rust"] {
        println!("  get({word:?}) = {}", c.get(word.to_string()));
    }
    println!("  命中 {} 次，未命中 {} 次", c.hits, c.misses);
}

// ---------------------------------------------------------------------------
// 步骤 3：OnceCell / LazyCell
// ---------------------------------------------------------------------------

fn step3_once_and_lazy_cell() {
    println!("\n== 步骤 3: std::cell::OnceCell / LazyCell ==");

    // OnceCell：只能写入一次的格子，`get_or_init` 第一次传闭包，之后直接返回。
    let cell: OnceCell<u64> = OnceCell::new();
    println!("  初始 get() = {:?}", cell.get());
    let v1 = cell.get_or_init(|| {
        println!("    （OnceCell 初始化闭包执行）");
        42
    });
    let v2 = cell.get_or_init(|| {
        println!("    （不会再执行）");
        99
    });
    println!("  v1 = {v1}, v2 = {v2}");

    // LazyCell：把初始化闭包存在内部，第一次解引用时才执行。
    let lazy = LazyCell::new(|| {
        println!("    （LazyCell 初始化闭包执行）");
        vec![1, 2, 3]
    });
    println!("  创建了 LazyCell，但还没有解引用");
    println!("  第一次使用 len = {}", lazy.len());
    println!("  第二次使用 sum = {}", lazy.iter().sum::<i32>());
    // 线程安全版本是 std::sync::OnceLock / LazyLock，常用来做全局静态量，见 ch16/ch20。
}

// ---------------------------------------------------------------------------
// 步骤 4：通用 memoize & 递归记忆化
// ---------------------------------------------------------------------------

/// 返回一个“带缓存的版本”的闭包。返回类型是 impl FnMut，因为缓存需要可变。
fn memoize<K, V, F>(f: F) -> impl FnMut(K) -> V
where
    K: Hash + Eq + Clone,
    V: Clone,
    F: Fn(K) -> V,
{
    let mut cache: HashMap<K, V> = HashMap::new();
    move |k: K| {
        cache
            .entry(k.clone())
            .or_insert_with(|| f(k)) // 注意：entry 已经持有 k.clone()，这里把原始 k 移进 f
            .clone()
    }
}

/// 递归函数的记忆化：闭包没法直接递归，所以显式把缓存传下去。
fn fib_memo(n: u64, memo: &mut HashMap<u64, u64>, calls: &mut u32) -> u64 {
    *calls += 1;
    if n < 2 {
        return n;
    }
    if let Some(&v) = memo.get(&n) {
        return v;
    }
    let v = fib_memo(n - 1, memo, calls) + fib_memo(n - 2, memo, calls);
    memo.insert(n, v);
    v
}

fn fib_naive(n: u64, calls: &mut u32) -> u64 {
    *calls += 1;
    if n < 2 {
        n
    } else {
        fib_naive(n - 1, calls) + fib_naive(n - 2, calls)
    }
}

fn step4_memoize() {
    println!("\n== 步骤 4: 通用 memoize 与递归记忆化 ==");
    let mut cached_len = memoize(|s: String| {
        println!("    （真正计算 {s:?}）");
        s.len()
    });
    println!("  {}", cached_len("abc".to_string()));
    println!("  {}（缓存）", cached_len("abc".to_string()));
    println!("  {}", cached_len("hello".to_string()));

    let mut naive_calls = 0;
    let r = fib_naive(25, &mut naive_calls);
    let mut memo_calls = 0;
    let r2 = fib_memo(25, &mut HashMap::new(), &mut memo_calls);
    println!("  fib(25) = {r} = {r2}");
    println!("  朴素递归调用 {naive_calls} 次，记忆化只调用 {memo_calls} 次");
}

// ---------------------------------------------------------------------------
// 步骤 5：标准库自带的“惰性缓存”积木
// ---------------------------------------------------------------------------

fn step5_std_building_blocks() {
    println!("\n== 步骤 5: Option::get_or_insert_with / Entry::or_insert_with ==");
    let mut slot: Option<String> = None;
    let s1 = slot.get_or_insert_with(|| {
        println!("    （第一次：生成值）");
        "生成的值".to_string()
    });
    println!("  s1 = {s1}");
    let s2 = slot.get_or_insert_with(|| {
        println!("    （不会打印）");
        "另一个值".to_string()
    });
    println!("  s2 = {s2}");

    let mut word_len: HashMap<&str, usize> = HashMap::new();
    for w in ["aa", "bbb", "aa"] {
        let l = word_len.entry(w).or_insert_with(|| {
            println!("    （为 {w} 计算长度）");
            w.len()
        });
        println!("  {w} -> {l}");
    }
}

fn main() {
    step1_single_value_cacher();
    step2_map_cacher();
    step3_once_and_lazy_cell();
    step4_memoize();
    step5_std_building_blocks();
}
