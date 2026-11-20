//! # e16_rayon：数据并行——把 `iter()` 改成 `par_iter()`
//!
//! 运行：`cargo run -p lab-ext --bin e16_rayon`
//!
//! rayon 是 Rust 社区做"数据并行"的事实标准：你写的还是迭代器链，
//! 它负责把数据切块、分给线程池里的工人、再把结果合并起来（工作窃取调度）。
//! 因为 Rust 的 `Send`/`Sync` 在编译期就卡住了数据竞争，所以
//! "`iter()` → `par_iter()`" 要么编译不过，要么就是安全的。
//!
//! ## 观察什么
//! - [1] 同一个求和：串行 / `thread::scope` 手写分块 / rayon，结果一致，代码量递减。
//! - [2] `par_iter().map().collect()` **保持原顺序**；`for_each` 里的打印顺序则不保证。
//! - [3] `reduce` / `fold + reduce`：并行聚合要求操作满足结合律（并给出单位元）。
//! - [4] `par_sort`、`find_any` 与 `find_first` 的区别。
//! - [5] `rayon::join`：把两个递归分支并行化（并行归并/快排的基本积木）。
//! - [6] 自定义线程池：`ThreadPoolBuilder` + `install`，以及 `current_num_threads`。
//! - [7] `rayon::scope`：和 `std::thread::scope` 类似，但任务交给 rayon 池调度。
//!
//! ## 试着改改
//! 1. 在 [3] 里把 `reduce(|| 0, |a, b| a + b)` 的单位元从 `0` 改成 `1`，
//!    结果会随线程数变化而出错——并行 reduce 的"单位元"会被使用多次。
//! 2. 在 [2] 的 `par_iter().for_each` 里往一个普通的 `Vec` 里 `push`，
//!    会得到 E0596（`Fn` 闭包里不能可变借用）；改成 `Mutex<Vec<_>>` 才能编译，
//!    但这样就把并行变成了排队，不如直接 `map().collect()`。
//! 3. 把 [1] 里的 `data` 换成 `Vec<Rc<u64>>` 再 `par_iter()`，得到 E0599
//!    （`par_iter` 存在，但 `Rc<u64>: Sync` 的约束不满足）：rayon 要求元素可跨线程共享。
//! 4. 把 [6] 的线程数改成 1，观察 `current_num_threads()` 和 [7] 的耗时。

use rayon::prelude::*;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

fn main() {
    // ------------------------------------------------------------------
    println!("=== [1] 三种求和：串行 / thread::scope / rayon ===");
    let data: Vec<u64> = (1..=2_000_000).collect();

    let serial: u64 = data.iter().map(|x| x * x % 7).sum();
    println!("  串行            : {serial}");

    // 手写：自己切块、自己 spawn、自己合并。
    let threads = 4;
    let chunk = data.len().div_ceil(threads);
    let manual: u64 = std::thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(chunk)
            .map(|part| s.spawn(move || part.iter().map(|x| x * x % 7).sum::<u64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    });
    println!("  thread::scope   : {manual}");

    // rayon：只把 iter 换成 par_iter。
    let parallel: u64 = data.par_iter().map(|x| x * x % 7).sum();
    println!("  rayon par_iter  : {parallel}");
    assert_eq!(serial, manual);
    assert_eq!(serial, parallel);
    println!("  ✔ 三者结果一致");

    // ------------------------------------------------------------------
    println!("\n=== [2] collect 保序；for_each 的执行顺序不保证 ===");
    let squares: Vec<u32> = (1..=8u32).into_par_iter().map(|x| x * x).collect();
    println!("  map + collect（顺序与输入一致）: {squares:?}");

    // for_each 的顺序不确定，所以我们只统计，不打印每一项。
    let counter = AtomicUsize::new(0);
    (0..1000).into_par_iter().for_each(|_| {
        counter.fetch_add(1, Ordering::Relaxed);
    });
    println!(
        "  for_each 里用原子计数：{}",
        counter.load(Ordering::Relaxed)
    );

    // 需要收集副作用时：先 Mutex，事后排序，才能得到稳定输出。
    let seen = Mutex::new(Vec::new());
    (0..10)
        .into_par_iter()
        .for_each(|i| seen.lock().unwrap().push(i));
    let mut seen = seen.into_inner().unwrap();
    let len = seen.len();
    seen.sort_unstable();
    println!("  收集到的顺序不定（长度 {len}），排序后 = {seen:?}");

    // ------------------------------------------------------------------
    println!("\n=== [3] 并行聚合：reduce / fold ===");
    // reduce(identity_fn, op)：identity 是函数而不是值，因为每个工作块都要一份新的单位元。
    let sum = (1..=100u64).into_par_iter().reduce(|| 0, |a, b| a + b);
    println!("  1..=100 求和 = {sum}");
    // fold 先在每个块内各自累加，再用 reduce 合并各块——适合"累加器类型 ≠ 元素类型"。
    let words = ["apple", "banana", "cherry", "date", "elderberry", "fig"];
    let total_len = words
        .par_iter()
        .fold(|| 0usize, |acc, w| acc + w.len())
        .reduce(|| 0, |a, b| a + b);
    println!("  所有单词总长度 = {total_len}");
    let longest = words.par_iter().max_by_key(|w| w.len()).expect("非空切片");
    println!("  最长单词 = {longest}");

    // ------------------------------------------------------------------
    println!("\n=== [4] par_sort / find_any / find_first / any / all ===");
    let mut nums: Vec<i64> = (0..200_000).map(|i| (i * 7919) % 100_003).collect();
    nums.par_sort_unstable();
    println!(
        "  par_sort_unstable 后有序？{}",
        nums.windows(2).all(|w| w[0] <= w[1])
    );
    let any_big = nums.par_iter().any(|&x| x > 100_000);
    let all_pos = nums.par_iter().all(|&x| x >= 0);
    println!("  any(>100000) = {any_big}, all(>=0) = {all_pos}");
    // find_first 保证返回"最靠前"的匹配；find_any 返回"任意一个"，更快但不确定。
    let first = nums.par_iter().find_first(|&&x| x > 50_000);
    println!("  find_first(>50000) = {first:?}（确定）");
    let any = nums.par_iter().find_any(|&&x| x > 50_000).is_some();
    println!("  find_any(>50000) 找到了吗？{any}（具体是哪个元素不确定，所以不打印）");

    // ------------------------------------------------------------------
    println!("\n=== [5] rayon::join：并行递归 ===");
    fn fib(n: u32) -> u64 {
        if n < 2 {
            n as u64
        } else {
            fib(n - 1) + fib(n - 2)
        }
    }
    fn par_fib(n: u32) -> u64 {
        // 小规模时别并行：任务切换的开销会大于计算本身。
        if n < 24 {
            return fib(n);
        }
        let (a, b) = rayon::join(|| par_fib(n - 1), || par_fib(n - 2));
        a + b
    }
    let start = Instant::now();
    let s = fib(38);
    let t_serial = start.elapsed();
    let start = Instant::now();
    let p = par_fib(38);
    let t_par = start.elapsed();
    assert_eq!(s, p);
    println!("  fib(38) = {p}（串行与并行一致）");
    println!("  耗时（每次不同）：串行 {t_serial:?}，rayon::join {t_par:?}");

    // ------------------------------------------------------------------
    println!("\n=== [6] 自定义线程池 ===");
    println!("  全局池线程数 = {}", rayon::current_num_threads());
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .thread_name(|i| format!("my-rayon-{i}"))
        .build()
        .expect("创建线程池失败");
    // install：在这个池里执行闭包；闭包里的 par_iter 都用这个池。
    let n = pool.install(|| {
        let n = rayon::current_num_threads();
        let total: u64 = (1..=1000u64).into_par_iter().sum();
        println!("  install 内部：线程数 = {n}，1..=1000 求和 = {total}");
        n
    });
    assert_eq!(n, 2);

    // ------------------------------------------------------------------
    println!("\n=== [7] rayon::scope：可以借用局部变量的并行任务 ===");
    let mut left = vec![0u32; 4];
    let mut right = vec![0u32; 4];
    let start = Instant::now();
    pool.scope(|s| {
        // 两个任务各自可变借用不同的局部变量：编译器确认它们不重叠。
        s.spawn(|_| {
            std::thread::sleep(Duration::from_millis(50));
            left.iter_mut().enumerate().for_each(|(i, x)| *x = i as u32);
        });
        s.spawn(|_| {
            std::thread::sleep(Duration::from_millis(50));
            right
                .iter_mut()
                .enumerate()
                .for_each(|(i, x)| *x = (i * 10) as u32);
        });
    });
    let elapsed = start.elapsed();
    println!("  left = {left:?}, right = {right:?}");
    println!(
        "  两个各睡 50ms 的任务并行完成，总耗时 {} (< 100ms 说明确实并行)",
        if elapsed < Duration::from_millis(100) {
            "小于 100ms"
        } else {
            "不小于 100ms"
        }
    );

    println!("\n全部完成。");
}
