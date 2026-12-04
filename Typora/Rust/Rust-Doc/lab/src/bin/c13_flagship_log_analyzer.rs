//! # c13_flagship_log_analyzer：综合演示——用迭代器 + 闭包分析一份内存里的访问日志
//!
//! 运行：`cargo run -p lab --bin c13_flagship_log_analyzer`
//! 测试：`cargo test -p lab --bin c13_flagship_log_analyzer`
//!
//! 数据全部写在程序里（`const LOG: &str`），不读文件不联网。这个程序把本章的东西串在一起：
//!
//! - 步骤 1：`lines().map(parse).collect::<Result<Vec<_>, _>>()` / `partition` 分离成功与失败
//! - 步骤 2：按级别计数（`fold` + `BTreeMap`），以及用闭包参数化“过滤条件”
//! - 步骤 3：Top-N：按次数降序、同次数按名字升序（`sort_by` + `then_with` + `take`）
//! - 步骤 4：延迟统计：平均值 / 最大值 / 百分位（`f64` 要用 `total_cmp`）
//! - 步骤 5：连续错误的“最长连续段”（`chunk_by`）与滑动窗口平均（`windows`）
//! - 步骤 6：按分钟分桶（`BTreeMap::entry` / `fold`）与 `peekable` 手写分组对照
//! - 步骤 7：返回 `impl Iterator` 的“查询接口”：不分配中间 Vec，可组合
//!
//! ## 试着改改
//! 1. 往 `LOG` 里加一行坏数据（比如缺少 `latency=`），观察步骤 1 的“解析失败”列表，再看 `collect::<Result<_,_>>` 版本为什么只报第一个错误。
//! 2. 步骤 3：把 `then_with(|| a.0.cmp(b.0))` 删掉：同次数的顺序取决于 HashMap 的遍历顺序，多运行几次可能不一致（本程序用 BTreeMap 规避；换成 HashMap 试试）。
//! 3. 步骤 4：把 `total_cmp` 换成 `partial_cmp(..).unwrap()`，在数据里加一个 NaN：panic。
//! 4. 步骤 7：把 `slow_requests` 的 `impl Iterator<Item = &'a Entry> + 'a` 改成不带 `'a` 的 `impl Iterator<Item = &Entry>`：
//!    在 Rust 2024 下仍能编译（2024 自动捕获生命周期），可以自己查一下 `use<..>` 的含义。
//! 5. 把 `Level` 枚举新增一个变体 `Fatal`，编译器会在所有 `match` 处报 E0004（非穷尽模式）。

use std::collections::BTreeMap;
use std::str::FromStr;

const LOG: &str = "\
2026-01-05T10:00:03 INFO  alice GET  /home     200 35
2026-01-05T10:00:41 INFO  bob   GET  /home     200 42
2026-01-05T10:01:07 WARN  alice POST /login    401 120
2026-01-05T10:01:09 ERROR alice POST /login    500 980
2026-01-05T10:01:15 ERROR bob   GET  /api/data 500 1500
2026-01-05T10:01:44 ERROR carol GET  /api/data 503 2200
2026-01-05T10:02:02 INFO  carol GET  /home     200 31
2026-01-05T10:02:30 INFO  alice GET  /api/data 200 88
2026-01-05T10:02:59 INFO  bob   GET  /api/data 200 95
2026-01-05T10:03:11 WARN  dave  GET  /missing  404 12
2026-01-05T10:03:20 INFO  alice GET  /home     200 29
2026-01-05T10:03:48 ERROR dave  POST /login    500 1210
2026-01-05T10:03:50 INFO  carol GET  /api/data 200 101
";

/// 日志级别。派生 Ord，顺序就是声明顺序（Info < Warn < Error）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Level {
    Info,
    Warn,
    Error,
}

impl FromStr for Level {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "INFO" => Ok(Level::Info),
            "WARN" => Ok(Level::Warn),
            "ERROR" => Ok(Level::Error),
            other => Err(format!("未知级别 {other:?}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Entry {
    time: String, // 为了不依赖 chrono，时间就留作字符串
    level: Level,
    user: String,
    method: String,
    path: String,
    status: u16,
    latency_ms: u32,
}

impl Entry {
    /// "10:01" 这样的分钟桶 key（取时间字符串的第 11..16 个字节，纯 ASCII 所以安全）
    fn minute(&self) -> &str {
        &self.time[11..16]
    }
}

/// 解析一行。用迭代器逐个取字段：`split_whitespace` 对多个空格也能正确处理。
fn parse_line(line: &str) -> Result<Entry, String> {
    let mut parts = line.split_whitespace();
    // 小闭包：取下一个字段，缺失时给出带字段名的错误
    let mut field = |name: &str| parts.next().ok_or_else(|| format!("缺少字段 {name}"));

    let time = field("time")?.to_string();
    let level = field("level")?.parse()?;
    let user = field("user")?.to_string();
    let method = field("method")?.to_string();
    let path = field("path")?.to_string();
    let status = field("status")?
        .parse()
        .map_err(|e| format!("status 无法解析: {e}"))?;
    let latency_ms = field("latency")?
        .parse()
        .map_err(|e| format!("latency 无法解析: {e}"))?;
    Ok(Entry {
        time,
        level,
        user,
        method,
        path,
        status,
        latency_ms,
    })
}

/// 返回惰性迭代器：每次 next 才解析一行。`+ '_` 表示借用了 `text`。
fn parse_all(text: &str) -> impl Iterator<Item = Result<Entry, String>> + '_ {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(parse_line)
}

/// 查询接口一：只借用 entries，返回惰性迭代器，调用方自己决定 collect / count / take。
fn slow_requests<'a>(
    entries: &'a [Entry],
    threshold_ms: u32,
) -> impl Iterator<Item = &'a Entry> + 'a {
    entries.iter().filter(move |e| e.latency_ms >= threshold_ms)
}

/// 查询接口二：用闭包参数化条件，`impl Fn(&Entry) -> bool`。
fn count_where(entries: &[Entry], pred: impl Fn(&Entry) -> bool) -> usize {
    entries.iter().filter(|e| pred(e)).count()
}

/// 次数统计：按 key 函数分组计数，返回按“次数降序、key 升序”排好的前 n 个。
fn top_n<'a, K>(entries: &'a [Entry], n: usize, key: impl Fn(&'a Entry) -> K) -> Vec<(K, usize)>
where
    K: Ord,
{
    let mut counts: BTreeMap<K, usize> = BTreeMap::new();
    for e in entries {
        *counts.entry(key(e)).or_insert(0) += 1;
    }
    let mut v: Vec<(K, usize)> = counts.into_iter().collect();
    // sort_by 是稳定排序；BTreeMap 已按 key 升序，所以只按次数降序再排一次也行。
    // 这里显式写 then_with，意图更清楚，也不依赖“稳定”这个隐含条件。
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v.truncate(n);
    v
}

/// 百分位（最近邻法）：`p` 取 0.0..=1.0。
fn percentile(sorted: &[u32], p: f64) -> Option<u32> {
    if sorted.is_empty() {
        return None;
    }
    let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted.get(idx).copied()
}

/// 最长的连续“同类”片段：用 chunk_by 按谓词切成连续段，然后取最长的。
fn longest_error_streak(entries: &[Entry]) -> usize {
    entries
        .chunk_by(|a, b| (a.level == Level::Error) == (b.level == Level::Error))
        .filter(|run| run[0].level == Level::Error)
        .map(|run| run.len())
        .max()
        .unwrap_or(0)
}

fn main() {
    println!("== 步骤 1: 解析（成功与失败分开）==");
    // 故意在末尾加一条缺少 latency 字段的坏行
    let bad_log = format!("{LOG}2026-01-05T10:04:00 INFO eve GET /x 200\n");
    let (oks, errs): (Vec<_>, Vec<_>) = parse_all(&bad_log).partition(|r| r.is_ok());
    let entries: Vec<Entry> = oks.into_iter().map(Result::unwrap).collect();
    let errors: Vec<String> = errs.into_iter().map(Result::unwrap_err).collect();
    println!(
        "  成功 {} 行，失败 {} 行 {errors:?}",
        entries.len(),
        errors.len()
    );

    // 对比：一旦有坏行就整体失败（collect::<Result<_,_>>）
    let strict: Result<Vec<Entry>, String> = parse_all(&bad_log).collect();
    println!(
        "  严格模式（遇错即停）: {}",
        match &strict {
            Ok(v) => format!("成功 {} 行", v.len()),
            Err(e) => format!("失败: {e}"),
        }
    );

    println!("\n== 步骤 2: 按级别计数 / 用闭包参数化条件 ==");
    let by_level = entries
        .iter()
        .fold(BTreeMap::new(), |mut m: BTreeMap<Level, usize>, e| {
            *m.entry(e.level).or_default() += 1;
            m
        });
    println!("  各级别数量: {by_level:?}");
    println!(
        "  status >= 500 的请求数: {}",
        count_where(&entries, |e| e.status >= 500)
    );
    let user = "alice";
    println!(
        "  用户 {user} 的请求数（闭包捕获 user）: {}",
        count_where(&entries, |e| e.user == user)
    );

    println!("\n== 步骤 3: Top-N ==");
    println!(
        "  访问最多的 3 个路径: {:?}",
        top_n(&entries, 3, |e| e.path.as_str())
    );
    println!(
        "  请求最多的用户:     {:?}",
        top_n(&entries, 2, |e| e.user.as_str())
    );
    println!(
        "  状态码分布:         {:?}",
        top_n(&entries, 10, |e| e.status)
    );
    let (client_err, server_err): (Vec<_>, Vec<_>) = entries
        .iter()
        .filter(|e| e.status >= 400)
        .partition(|e| e.status < 500);
    println!(
        "  4xx = {} 条，5xx = {} 条",
        client_err.len(),
        server_err.len()
    );

    println!("\n== 步骤 4: 延迟统计 ==");
    let total: u32 = entries.iter().map(|e| e.latency_ms).sum();
    let avg = total as f64 / entries.len() as f64;
    let slowest = entries.iter().max_by_key(|e| e.latency_ms).unwrap();
    println!(
        "  平均延迟 {avg:.1} ms，最慢 {} ms（{} {}）",
        slowest.latency_ms, slowest.method, slowest.path
    );
    let mut lat: Vec<u32> = entries.iter().map(|e| e.latency_ms).collect();
    lat.sort_unstable();
    println!(
        "  p50 = {:?}, p90 = {:?}, p99 = {:?}",
        percentile(&lat, 0.5),
        percentile(&lat, 0.9),
        percentile(&lat, 0.99)
    );
    // 按路径的平均延迟（f64），再用 total_cmp 降序
    let mut by_path: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
    for e in &entries {
        let slot = by_path.entry(&e.path).or_insert((0, 0));
        slot.0 += e.latency_ms;
        slot.1 += 1;
    }
    let mut avgs: Vec<(&str, f64)> = by_path
        .iter()
        .map(|(p, &(sum, n))| (*p, sum as f64 / n as f64))
        .collect();
    avgs.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (p, a) in &avgs {
        println!("    {p:<10} 平均 {a:>7.1} ms");
    }

    println!("\n== 步骤 5: 连续错误 / 滑动窗口 ==");
    println!("  最长连续 ERROR 行数: {}", longest_error_streak(&entries));
    let latencies: Vec<f64> = entries.iter().map(|e| e.latency_ms as f64).collect();
    let moving: Vec<String> = latencies
        .windows(3)
        .map(|w| format!("{:.0}", w.iter().sum::<f64>() / w.len() as f64))
        .collect();
    println!("  3 点滑动平均: {}", moving.join(" "));

    println!("\n== 步骤 6: 按分钟分桶 ==");
    let buckets = entries
        .iter()
        .fold(BTreeMap::<&str, Vec<&Entry>>::new(), |mut m, e| {
            m.entry(e.minute()).or_default().push(e);
            m
        });
    for (minute, es) in &buckets {
        let errs = es.iter().filter(|e| e.level == Level::Error).count();
        println!("  {minute}: {} 条，其中 ERROR {errs} 条", es.len());
    }
    // 另一种写法：日志本来按时间排序，所以可用 peekable 一次扫描完成分组（不需要 map）
    let mut it = entries.iter().peekable();
    let mut groups: Vec<(&str, usize)> = Vec::new();
    while let Some(first) = it.next() {
        let key = first.minute();
        let mut n = 1;
        while it.next_if(|e| e.minute() == key).is_some() {
            n += 1;
        }
        groups.push((key, n));
    }
    println!("  peekable 分组结果: {groups:?}");

    println!("\n== 步骤 7: 返回迭代器的查询接口 ==");
    let slow: Vec<_> = slow_requests(&entries, 1000)
        .map(|e| (e.user.as_str(), e.latency_ms))
        .collect();
    println!("  >= 1000ms 的请求: {slow:?}");
    println!(
        "  只关心有没有: {}",
        slow_requests(&entries, 2000).next().is_some()
    );
    let users: Vec<&str> = {
        let mut u: Vec<&str> = entries.iter().map(|e| e.user.as_str()).collect();
        u.sort_unstable();
        u.dedup();
        u
    };
    println!("  去重后的用户: {users:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries() -> Vec<Entry> {
        parse_all(LOG).collect::<Result<_, _>>().unwrap()
    }

    #[test]
    fn parses_all_sample_lines() {
        assert_eq!(entries().len(), 13);
    }

    #[test]
    fn parse_error_messages() {
        assert!(parse_line("2026-01-05T10:00:00 DEBUG a GET /x 200 1").is_err());
        assert_eq!(
            parse_line("2026-01-05T10:00:00 INFO a GET /x 200").unwrap_err(),
            "缺少字段 latency"
        );
    }

    #[test]
    fn top_paths() {
        let e = entries();
        let top = top_n(&e, 2, |e| e.path.as_str());
        assert_eq!(top[0], ("/api/data", 5)); // 次数最多
        assert_eq!(top[1], ("/home", 4));
    }

    #[test]
    fn streak_and_percentile() {
        let e = entries();
        assert_eq!(longest_error_streak(&e), 3); // 10:01:09、10:01:15、10:01:44
        assert_eq!(percentile(&[1, 2, 3, 4, 5], 0.5), Some(3));
        assert_eq!(percentile(&[], 0.5), None);
    }

    #[test]
    fn slow_filter_is_lazy_and_borrows() {
        let e = entries();
        assert_eq!(slow_requests(&e, 1500).count(), 2);
    }
}
