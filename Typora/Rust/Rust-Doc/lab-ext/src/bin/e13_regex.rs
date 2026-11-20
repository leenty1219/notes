//! # e13 · regex：匹配、捕获、命名组、替换、RegexSet、字节正则
//!
//! 运行：`cargo run -p lab-ext --bin e13_regex`
//!
//! 观察什么：
//! - `Regex::new` 要编译，较慢，所以**不要在循环里反复 new**，用 `LazyLock`/`OnceLock` 缓存一次；
//! - `is_match`（是否匹配）→ `find`（位置）→ `captures`（分组）按需求逐级升级，越往后越贵；
//! - 命名组 `(?<year>\d{4})` 用 `&caps["year"]` 或 `caps.name("year")` 取值；
//! - `replace_all` 支持 `$1` / `${name}` 引用，也支持传闭包做复杂替换；
//! - regex 保证线性时间，代价是**不支持回溯特性**：反向引用 `\1`、环视 `(?=...)` 会在 `new` 时报错
//!   （需要这些就用 `fancy-regex`）；
//! - 默认 Unicode 感知：`\w` 能匹配中文，`\d` 能匹配全角数字。要只匹配 ASCII 用 `(?-u:\d)` 或 `[0-9]`。
//!
//! 试着改改：
//! 1. 把第 2 步的 `\d{4}` 改成 `\d{5}`，观察 `captures` 返回 `None`；
//! 2. 去掉 `LazyLock` 缓存，在 1000 次循环里每次 `Regex::new`，感受性能差距（可用 `std::time::Instant` 计时）；
//! 3. 把第 7 步的正则改成 `(\w)\1`，观察 `Regex::new` 返回的 `Error::Syntax`；
//! 4. 在第 6 步的模式末尾去掉 `(?m)`，观察 `^`/`$` 只匹配整段文本首尾。

use regex::{Regex, RegexSet, bytes::Regex as BytesRegex};
use std::sync::LazyLock;

fn step(title: &str) {
    println!("\n── {title} ──");
}

/// 全局缓存：第一次使用时才编译，之后复用。`LazyLock` 是 std 1.80 起的标准库设施，
/// 取代了过去常用的 lazy_static!/once_cell::Lazy（见 e18_lazy_statics）。
static DATE_RE: LazyLock<Regex> = LazyLock::new(|| {
    // (?x) 开启“宽松模式”：忽略空白，允许 # 注释，复杂正则更易读
    Regex::new(
        r"(?x)
        (?<year>\d{4})   # 年
        -
        (?<month>\d{2})  # 月
        -
        (?<day>\d{2})    # 日
        ",
    )
    .expect("日期正则应当合法")
});

fn main() {
    step("1. is_match / find / find_iter");
    let re = Regex::new(r"\b[a-z]+@[a-z]+\.com\b").unwrap();
    let text = "联系 ann@example.com 或 bob@test.com，不要联系 BAD@X.COM";
    println!("包含邮箱? {}", re.is_match(text));
    if let Some(m) = re.find(text) {
        // Match 提供字节偏移，注意是字节而不是字符！中文占 3 字节
        println!("第一个: {:?} 位置 {}..{}", m.as_str(), m.start(), m.end());
    }
    let all: Vec<&str> = re.find_iter(text).map(|m| m.as_str()).collect();
    println!("全部: {all:?}");

    step("2. captures：分组与命名组");
    let caps = DATE_RE.captures("发布于 2026-11-17 晚上").unwrap();
    // 索引 0 永远是整体匹配
    println!(
        "整体={} 年={} 月={} 日={}",
        &caps[0], &caps["year"], &caps["month"], &caps["day"]
    );
    // caps.get 返回 Option（可选组可能不存在）；用 [] 索引不存在的组会 panic
    println!(
        "name(\"year\") = {:?}",
        caps.name("year").map(|m| m.as_str())
    );
    println!(
        "get(9)        = {:?}  ← 不存在的组",
        caps.get(9).map(|m| m.as_str())
    );
    // 用整数解析
    let y: u32 = caps["year"].parse().unwrap();
    println!("年份+1 = {}", y + 1);

    step("3. captures_iter：一段文本里的所有日期");
    let log = "start=2026-01-02, end=2026-12-31, bad=2026-1-1";
    for c in DATE_RE.captures_iter(log) {
        println!("  {} / {} / {}", &c["year"], &c["month"], &c["day"]);
    }

    step("4. 位置分组 + 可选组 + 非捕获组");
    // (?:...) 非捕获：只分组不占编号；? 表示可选
    let re = Regex::new(r"(?:v)?(\d+)\.(\d+)(?:\.(\d+))?").unwrap();
    for s in ["v1.2.3", "10.20", "x"] {
        match re.captures(s) {
            Some(c) => println!(
                "{s:<7} → major={} minor={} patch={:?}",
                &c[1],
                &c[2],
                c.get(3).map(|m| m.as_str())
            ),
            None => println!("{s:<7} → 不匹配"),
        }
    }

    step("5. replace / replace_all：$1 ${name} 引用 与 闭包");
    let swap = Regex::new(r"(\w+)@(\w+)").unwrap();
    println!("{}", swap.replace_all("ann@home bob@work", "$2:$1"));
    // 命名引用建议加花括号，避免 $name1 被当成名字 name1
    println!(
        "{}",
        DATE_RE.replace_all("2026-11-17", "${day}/${month}/${year}")
    );
    // 字面量替换（不解释 $）：用 NoExpand
    println!("{}", swap.replace_all("ann@home", regex::NoExpand("$$$")));
    // 闭包：可以做任意计算
    let nums = Regex::new(r"\d+").unwrap();
    let doubled = nums.replace_all("a=1, b=20, c=300", |c: &regex::Captures| {
        let n: u32 = c[0].parse().unwrap();
        (n * 2).to_string()
    });
    println!("{doubled}");
    // replace 只换第一个，replacen 换前 n 个
    println!("{}", nums.replacen("1 2 3 4", 2, "#"));

    step("6. 标志位：(?i) 忽略大小写 / (?m) 多行 / (?s) 点匹配换行");
    let multi = "first line\nsecond line\nthird";
    let starts = Regex::new(r"(?m)^\w+").unwrap();
    let words: Vec<_> = starts.find_iter(multi).map(|m| m.as_str()).collect();
    println!("每行首词: {words:?}");
    println!(
        "忽略大小写: {}",
        Regex::new(r"(?i)RUST").unwrap().is_match("I love rust")
    );
    println!(
        "点不匹配换行: {}",
        Regex::new(r"first.*second").unwrap().is_match(multi)
    );
    println!(
        "(?s) 点匹配换行: {}",
        Regex::new(r"(?s)first.*second").unwrap().is_match(multi)
    );

    step("7. 不支持的特性：反向引用、环视（编译期报错，不是运行时慢）");
    for bad in [r"(\w)\1", r"foo(?=bar)", r"(unclosed"] {
        match Regex::new(bad) {
            Ok(_) => println!("{bad} 居然通过了"),
            Err(e) => {
                // 错误信息是多行的，带 ^^^ 指示，这里取最后一行精简展示
                let last = e.to_string();
                let last = last.lines().last().unwrap_or("").trim().to_string();
                println!("{bad:<12} → {last}");
            }
        }
    }

    step("8. Unicode：\\w \\d 默认识别 Unicode");
    let re = Regex::new(r"^\w+$").unwrap();
    println!("\"你好世界\" 匹配 \\w+ ? {}", re.is_match("你好世界"));
    println!(
        "全角数字 \"１２３\" 匹配 \\d+ ? {}",
        Regex::new(r"^\d+$").unwrap().is_match("１２３")
    );
    println!(
        "ASCII-only (?-u:\\d)+ ? {}",
        Regex::new(r"^(?-u:\d)+$").unwrap().is_match("１２３")
    );
    // 汉字用脚本类
    let han = Regex::new(r"\p{Han}+").unwrap();
    println!(
        "提取汉字: {:?}",
        han.find_iter("abc你好def世界123")
            .map(|m| m.as_str())
            .collect::<Vec<_>>()
    );

    step("9. split / splitn");
    let sep = Regex::new(r"[,;]\s*").unwrap();
    println!("{:?}", sep.split("a, b;c,   d").collect::<Vec<_>>());
    println!("{:?}", sep.splitn("a, b;c, d", 2).collect::<Vec<_>>());

    step("10. RegexSet：一次扫描判断“命中了哪几条规则”");
    let set = RegexSet::new([r"^\d+$", r"^[a-z]+$", r"^\w+@\w+\.\w+$", r"^https?://"]).unwrap();
    for input in ["12345", "hello", "a@b.com", "https://x.y", "???"] {
        let hits: Vec<usize> = set.matches(input).into_iter().collect();
        println!("{input:<14} 命中规则下标 {hits:?}");
    }

    step("11. bytes::Regex：在 &[u8]（可能不是合法 UTF-8）上匹配");
    let bre = BytesRegex::new(r"(?-u)\xFF+").unwrap(); // (?-u) 关闭 Unicode，才能匹配任意字节
    let data: &[u8] = b"abc\xFF\xFF\xFFdef";
    println!("数据里有 0xFF 序列? {}", bre.is_match(data));
    if let Some(m) = bre.find(data) {
        println!("位置 {}..{}", m.start(), m.end());
    }

    step("12. 转义：用户输入当作字面量时必须 regex::escape");
    let user = "1+1=2 (真的?)";
    let pat = regex::escape(user);
    println!("转义后: {pat}");
    println!(
        "匹配: {}",
        Regex::new(&pat).unwrap().is_match("结论：1+1=2 (真的?) 对")
    );

    step("13. 性能提示：只要布尔结果用 is_match；缓存 Regex；Regex 可以跨线程共享");
    let shared = &*DATE_RE;
    std::thread::scope(|s| {
        for i in 0..3 {
            s.spawn(move || {
                // Regex 是 Send + Sync，克隆也很便宜（内部 Arc），无需加锁
                let _ = shared.is_match("2026-11-17");
                let _ = i;
            });
        }
    });
    println!("3 个线程共用同一个 Regex，无需 Mutex");
}
