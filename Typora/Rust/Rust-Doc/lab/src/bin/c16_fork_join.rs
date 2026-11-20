//! # c16_fork_join：分叉-汇合（fork-join）：scope + chunks 做并行计算
//!
//! 运行：`cargo run --release -p lab --bin c16_fork_join`（debug 模式也能跑，只是更慢、加速比不那么准）
//!
//! 对应文档：`docs/ch16-concurrency.md` →「用 scope 做 fork-join 并行」
//!
//! ## 观察什么
//! - 套路：把数据切成块（`chunks`）→ 每块交给一个 scoped 线程 → 各自算出部分结果 → 汇合。
//!   scoped 线程可以直接借用数据切片，不需要 `Arc`，也不需要拷贝。
//! - **负载均衡**：按「静态切块」分给线程，如果每块工作量不均（这里越大的数越难判断素数），最慢的块决定总时间；
//!   用一个原子计数器当「任务游标」，让线程谁闲谁取下一块（动态分配），通常更好。
//! - map-reduce 式的单词统计：每个线程用本地 `HashMap`，最后再合并——避免共享一个 `Mutex<HashMap>` 的争用。
//! - 递归 fork-join：并行归并排序（`split_at_mut` + `scope`），深度限制线程数。这就是 `rayon::join` 的原理。
//! - 耗时每次不同，只看相对大小；结果的**正确性**（并行 == 串行）才是稳定的输出。
//!
//! ## 试着改改
//! 1. 步骤 1：把 `THREADS` 改成 1/2/4/16，观察加速比什么时候不再增长。
//! 2. 步骤 2：把 `BLOCK` 改小（比如 100）或改大（比如 100000），看动态分配的开销与均衡的取舍。
//! 3. 步骤 4：把 `par_sort` 的 `depth` 改成 0（不并行）或 6，对比耗时。
//! 4. 对照 `lab-ext` 里的 `e16_rayon`：同样的事用 `rayon` 一行 `par_iter().sum()` 就够了。

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 朴素的素数判断（故意不优化：越大的数越慢，用来制造不均匀负载）
fn is_prime(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n.is_multiple_of(d) {
            return false;
        }
        d += 1;
    }
    true
}

fn count_primes(range: std::ops::Range<u32>) -> usize {
    range.filter(|&n| is_prime(n)).count()
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// 并行归并排序：depth 控制还能再「分叉」几层（最多 2^depth 个线程同时排序）
fn par_sort(v: &mut [u32], depth: u32) {
    if depth == 0 || v.len() < 4096 {
        v.sort_unstable(); // 小数组/到达深度：串行排序
        return;
    }
    let mid = v.len() / 2;
    {
        let (left, right) = v.split_at_mut(mid); // 两半互不重叠的可变借用
        thread::scope(|s| {
            s.spawn(|| par_sort(left, depth - 1)); // fork：左半交给新线程
            par_sort(right, depth - 1); // 右半在当前线程做（少开一个线程）
        }); // join：scope 结束时两边都排好了
    }
    // 归并：借助临时缓冲
    let mut merged = Vec::with_capacity(v.len());
    let (mut i, mut j) = (0, mid);
    while i < mid && j < v.len() {
        if v[i] <= v[j] {
            merged.push(v[i]);
            i += 1;
        } else {
            merged.push(v[j]);
            j += 1;
        }
    }
    merged.extend_from_slice(&v[i..mid]);
    merged.extend_from_slice(&v[j..]);
    v.copy_from_slice(&merged);
}

fn main() {
    let cores = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    println!("本机可用并行度 = {cores}（数字因机器而异）");

    step(1, "静态切块：把 2..N 平均切成 THREADS 块");
    const N: u32 = 2_000_000;
    let threads = cores.min(8);
    let t = Instant::now();
    let serial = count_primes(2..N);
    let t_serial = t.elapsed();

    let t = Instant::now();
    let chunk = (N - 2).div_ceil(threads as u32);
    let parallel: usize = thread::scope(|s| {
        let handles: Vec<_> = (0..threads as u32)
            .map(|i| {
                let lo = 2 + i * chunk;
                let hi = (lo + chunk).min(N);
                s.spawn(move || count_primes(lo..hi.max(lo)))
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    });
    let t_static = t.elapsed();
    println!(
        "  串行结果 {serial}，并行结果 {parallel}，相等 ? {}",
        serial == parallel
    );
    println!(
        "  耗时：串行 {:.1}ms，静态切块 {threads} 线程 {:.1}ms",
        ms(t_serial),
        ms(t_static)
    );

    step(2, "动态分配：原子游标，谁闲谁取下一小块");
    const BLOCK: u32 = 5_000;
    let next = AtomicUsize::new(0);
    let blocks = ((N - 2).div_ceil(BLOCK)) as usize;
    let t = Instant::now();
    let dynamic: usize = thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut local = 0;
                    loop {
                        let b = next.fetch_add(1, Ordering::Relaxed); // 领一个块号
                        if b >= blocks {
                            break;
                        }
                        let lo = 2 + b as u32 * BLOCK;
                        let hi = (lo + BLOCK).min(N);
                        local += count_primes(lo..hi);
                    }
                    local
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    });
    let t_dyn = t.elapsed();
    println!(
        "  动态分配结果 {dynamic}，与串行相等 ? {}",
        dynamic == serial
    );
    println!(
        "  耗时：动态分配 {:.1}ms（静态切块里最后一块的数最大、最慢，容易拖尾）",
        ms(t_dyn)
    );
    println!(
        "  并行比串行快 ? {}   （release 下更明显；debug 下有时差距也不大）",
        t_dyn < t_serial || t_static < t_serial
    );

    step(3, "map-reduce：并行单词统计（本地 HashMap + 最后合并）");
    let text = "the quick brown fox jumps over the lazy dog the end of the story is the beginning of another story";
    let lines: Vec<String> = (0..2000).map(|i| format!("{text} line{}", i % 3)).collect();
    // 串行基准
    let mut serial_map: HashMap<&str, usize> = HashMap::new();
    for line in &lines {
        for w in line.split_whitespace() {
            *serial_map.entry(w).or_insert(0) += 1;
        }
    }
    // 并行：每个线程处理一段行，产出自己的 HashMap
    let parts: Vec<HashMap<&str, usize>> = thread::scope(|s| {
        let hs: Vec<_> = lines
            .chunks(lines.len().div_ceil(4))
            .map(|chunk| {
                s.spawn(move || {
                    let mut local: HashMap<&str, usize> = HashMap::new();
                    for line in chunk {
                        for w in line.split_whitespace() {
                            *local.entry(w).or_insert(0) += 1; // 本地 map：无锁
                        }
                    }
                    local
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    // reduce：合并
    let mut merged: HashMap<&str, usize> = HashMap::new();
    for part in parts {
        for (w, c) in part {
            *merged.entry(w).or_insert(0) += c;
        }
    }
    println!("  并行 == 串行 ? {}", merged == serial_map);
    let mut top: Vec<_> = merged.iter().collect();
    top.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0))); // 次数降序，同次数按字典序，保证输出稳定
    println!("  出现最多的 3 个词: {:?}", &top[..3]);

    step(4, "递归 fork-join：并行归并排序");
    // 简单的线性同余随机数，保证每次生成同样的数据
    let mut seed: u64 = 12345;
    let data: Vec<u32> = (0..400_000)
        .map(|_| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as u32
        })
        .collect();
    let mut a = data.clone();
    let t = Instant::now();
    a.sort_unstable();
    let t_std = t.elapsed();
    let mut b = data.clone();
    let t = Instant::now();
    par_sort(&mut b, 3); // 最多 2^3 = 8 路并行
    let t_par = t.elapsed();
    println!("  par_sort 结果与标准库排序一致 ? {}", a == b);
    println!(
        "  耗时：sort_unstable {:.1}ms，par_sort(depth=3) {:.1}ms",
        ms(t_std),
        ms(t_par)
    );

    step(5, "并行写入输出：chunks_mut + 对应的输入块");
    let input: Vec<u32> = (1..=20).collect();
    let mut output = vec![0u32; input.len()];
    thread::scope(|s| {
        for (inp, out) in input.chunks(5).zip(output.chunks_mut(5)) {
            s.spawn(move || {
                for (i, o) in inp.iter().zip(out.iter_mut()) {
                    *o = i * i;
                }
            });
        }
    });
    println!("  每个线程算自己那一块的平方: {output:?}");
}
