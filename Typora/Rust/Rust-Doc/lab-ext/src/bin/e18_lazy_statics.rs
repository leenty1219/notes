//! # e18 · 延迟初始化：LazyLock / OnceLock / LazyCell / OnceCell（以及 once_cell 的对照）
//!
//! 运行：`cargo run -p lab-ext --bin e18_lazy_statics`
//!
//! 背景：Rust 的 `static` 初始值必须是编译期常量（const 表达式），不能在里面调用 `HashMap::new()` 之类的
//! 非 const 函数，更不能读环境变量、读文件。解决办法是“第一次用到时再初始化”：
//!
//! | 需求                             | 标准库 (Rust 1.80+ / 1.70+)         | 旧时代的第三方           |
//! |----------------------------------|--------------------------------------|---------------------------|
//! | 全局、线程安全、初始化器写在声明处 | `std::sync::LazyLock`               | `lazy_static!` / `once_cell::sync::Lazy` |
//! | 全局、线程安全、初始化值运行时才知道 | `std::sync::OnceLock`               | `once_cell::sync::OnceCell` |
//! | 单线程、局部（不能放 static）      | `std::cell::LazyCell`               | `once_cell::unsync::Lazy` |
//! | 单线程、值运行时才知道             | `std::cell::OnceCell`               | `once_cell::unsync::OnceCell` |
//!
//! **新代码请直接用标准库**。once_cell 的这些类型已经合并进了标准库；本仓库仍保留 `once_cell` 依赖，
//! 仅为了第 6 步做“迁移对照”，并保证老项目里的写法你也能读懂。
//!
//! 观察什么：
//! - `LazyLock` 的初始化器只运行一次，即使多个线程同时第一次访问；
//! - `OnceLock::set` 第二次调用会返回 `Err(旧值外面包着新值)`，不会覆盖；
//! - `get_or_init` 是 OnceLock 的“初始化器放在访问点”的写法；
//! - 如果初始化器 panic，`LazyLock` 会“毒化”：之后每次访问都会再次 panic。
//!
//! 试着改改：
//! 1. 把第 2 步的 `thread::scope` 里线程数从 8 改成 1000，观察 INIT_COUNT 仍然是 1；
//! 2. 把 `CONFIG` 的初始化器里加上 `panic!("boom")`，用 `catch_unwind` 访问两次，观察两次都 panic；
//! 3. 把 `static GREETING: OnceLock<String>` 的 `set` 调用顺序反过来，观察哪个值赢；
//! 4. 把 `LazyCell` 放进 `static`，观察 E0277（`LazyCell` 不是 `Sync`）。

use std::cell::{LazyCell, OnceCell};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, OnceLock};
use std::thread;

fn step(title: &str) {
    println!("\n── {title} ──");
}

/// 记录初始化器运行了几次
static INIT_COUNT: AtomicUsize = AtomicUsize::new(0);

/// 1. LazyLock：初始化器写在声明处，最常见。
static CONFIG: LazyLock<HashMap<&'static str, u32>> = LazyLock::new(|| {
    INIT_COUNT.fetch_add(1, Ordering::SeqCst);
    println!("    （CONFIG 初始化器运行了）");
    HashMap::from([("retries", 3), ("timeout_ms", 1500)])
});

/// 正则、模板、查找表……凡是“构造贵、全局只需一份”的都适合。
static PRIMES: LazyLock<Vec<u32>> = LazyLock::new(|| {
    println!("    （PRIMES 初始化器运行了）");
    (2..50).filter(|n| (2..*n).all(|d| n % d != 0)).collect()
});

/// 2. OnceLock：值要等运行时才知道（比如命令行参数、配置文件），一次性设置。
static GREETING: OnceLock<String> = OnceLock::new();

fn greeting() -> &'static str {
    // 访问点初始化：谁先到谁初始化，之后的 get_or_init 直接返回已有值。
    GREETING.get_or_init(|| "你好（默认值）".to_string())
}

fn main() {
    step("1. LazyLock：第一次访问才初始化");
    println!(
        "  程序刚开始，INIT_COUNT = {}",
        INIT_COUNT.load(Ordering::SeqCst)
    );
    println!("  第一次访问 retries = {}", CONFIG["retries"]); // 这里触发初始化
    println!("  第二次访问 timeout = {}", CONFIG["timeout_ms"]); // 不会再初始化
    println!("  INIT_COUNT = {}", INIT_COUNT.load(Ordering::SeqCst));
    println!("  是否已初始化: {}", LazyLock::get(&CONFIG).is_some()); // LazyLock::get 自 Rust 1.94 起稳定（官方文档标注）

    step("2. 多线程同时第一次访问：初始化器仍只运行一次");
    thread::scope(|s| {
        for i in 0..8 {
            s.spawn(move || {
                let n = PRIMES.len();
                if i == 0 {
                    println!("    线程 0 看到 {n} 个素数");
                }
            });
        }
    });
    println!("  PRIMES 前 5 个: {:?}", &PRIMES[..5]);

    step("3. OnceLock：set 只能成功一次");
    println!("  第一次 set: {:?}", GREETING.set("hello".to_string()));
    println!(
        "  第二次 set: {:?}   ← Err 里带着没存进去的新值",
        GREETING.set("world".to_string())
    );
    println!("  get() = {:?}", GREETING.get());
    println!(
        "  greeting() = {}  ← 已经设置过，默认值不会运行",
        greeting()
    );

    step("4. OnceLock::get_or_init：访问点初始化（并发安全）");
    static LATE: OnceLock<u64> = OnceLock::new();
    let handles: Vec<_> = (0..4)
        .map(|i| {
            thread::spawn(move || {
                // 四个线程谁先到谁的闭包生效，其他线程的闭包不会运行
                *LATE.get_or_init(|| 100 + i as u64)
            })
        })
        .collect();
    let vals: Vec<u64> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!(
        "  4 个线程读到的值全部一致? {}（值是 100..=103 中最先到达的那个线程的）",
        vals.windows(2).all(|w| w[0] == w[1])
    );

    step("5. 单线程版：LazyCell / OnceCell（不能放 static，因为不是 Sync）");
    let lazy = LazyCell::new(|| {
        println!("    （LazyCell 初始化器运行了）");
        vec![1, 2, 3]
    });
    println!("  创建了 LazyCell，还没访问");
    println!("  len = {}", lazy.len()); // 触发
    println!("  len = {}", lazy.len()); // 不再触发
    let cell: OnceCell<String> = OnceCell::new();
    println!("  OnceCell 初始 get = {:?}", cell.get());
    println!("  get_or_init → {}", cell.get_or_init(|| "first".into()));
    println!("  再次 set → {:?}", cell.set("second".into()));

    step("6. once_cell 对照（只为读老代码；新代码不要再引入 once_cell）");
    // 用法几乎一一对应，只是路径不同：
    //   once_cell::sync::Lazy      ≈ std::sync::LazyLock
    //   once_cell::sync::OnceCell  ≈ std::sync::OnceLock
    //   once_cell::unsync::Lazy    ≈ std::cell::LazyCell
    //   once_cell::unsync::OnceCell≈ std::cell::OnceCell
    static LEGACY: once_cell::sync::Lazy<String> =
        once_cell::sync::Lazy::new(|| "来自 once_cell::sync::Lazy".to_string());
    println!("  {}", *LEGACY);
    println!(
        "  迁移只需改 use 路径与类型名；差异：once_cell 的 OnceCell::set 返回 Result<(), T>，"
    );
    println!(
        "  标准库的 OnceLock::set 返回 Result<(), T> 也一样；但 get_mut / take 等 API 命名略有差异。"
    );

    step("7. 初始化器 panic：LazyLock 会被毒化");
    static BAD: LazyLock<u32> = LazyLock::new(|| panic!("初始化失败"));
    // 为了不让 panic 信息刷屏，临时静默默认的 panic hook
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let first = std::panic::catch_unwind(|| *BAD).is_err();
    let second = std::panic::catch_unwind(|| *BAD).is_err();
    std::panic::set_hook(hook);
    println!("  第一次访问 panic? {first}   第二次访问仍 panic? {second}");
    println!("  → 初始化可能失败的资源，别放 LazyLock；改用 OnceLock + 手动处理 Result");

    step("8. 实战模式：可失败的一次性初始化（OnceLock + Result）");
    static DB_URL: OnceLock<String> = OnceLock::new();
    fn db_url() -> Result<&'static str, String> {
        if let Some(v) = DB_URL.get() {
            return Ok(v);
        }
        // 先尝试读取，失败就返回错误，不污染 OnceLock
        let url = std::env::var("RL_DEMO_DB_URL").map_err(|e| format!("环境变量缺失: {e}"))?;
        Ok(DB_URL.get_or_init(|| url))
    }
    println!("  未设置环境变量: {:?}", db_url());
    // SAFETY: 本程序此刻只有主线程在运行（前面的线程都已 join / scope 结束）。
    unsafe { std::env::set_var("RL_DEMO_DB_URL", "postgres://localhost/demo") };
    println!("  设置后:         {:?}", db_url());
    unsafe { std::env::remove_var("RL_DEMO_DB_URL") };
    println!("  再删环境变量:   {:?}  ← 已缓存，不再读环境", db_url());
}
