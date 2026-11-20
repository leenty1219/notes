//! # c15_once_lazy：一次性初始化：`OnceCell` / `LazyCell` / `OnceLock` / `LazyLock`
//!
//! 运行：`cargo run -p lab --bin c15_once_lazy`
//!
//! ## 观察什么
//! - 四个类型是 2×2：「单线程 / 线程安全」×「手动 `get_or_init` / 自动首次访问时初始化」。
//!   | | 手动 | 自动（带初始化闭包） |
//!   |---|---|---|
//!   | 单线程 `std::cell` | `OnceCell<T>` | `LazyCell<T>` |
//!   | 线程安全 `std::sync` | `OnceLock<T>` | `LazyLock<T>` |
//! - 初始化只发生一次：第二次 `get_or_init` 的闭包根本不会执行。
//! - `OnceCell::set` 第二次返回 `Err(value)`，值还给你。
//! - `static` 全局变量 + `LazyLock`：取代老牌的 `lazy_static!` / `once_cell::sync::Lazy`。
//! - 缓存字段：结构体里用 `OnceCell` 存「第一次用到时才算」的结果，方法仍然是 `&self`。
//! - 多线程同时 `get_or_init`，只有一个闭包会执行，其他线程等待并拿到同一个结果。
//!
//! ## 试着改改
//! 1. 把 `static CONFIG: LazyLock<..>` 改成 `static CONFIG: LazyCell<..>` → 编译错误 E0277（`LazyCell` 不是 `Sync`，不能放进 `static`）。
//! 2. 在 `OnceCell` 上先 `set(1)` 再 `set(2)`，看 `Err(2)`。
//! 3. 在 `get_or_init` 的闭包里再调用同一个 `OnceCell` 的 `get_or_init`（重入）→ 运行时 panic（reentrant init），可以用 `catch_unwind` 观察。
//! 4. 把步骤 5 里 `OnceLock` 换成 `OnceCell` 并在 `thread::scope` 里共享 → E0277（`OnceCell` 不是 `Sync`）。

use std::cell::{Cell, LazyCell, OnceCell};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::thread;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

/// 全局只读配置：第一次被访问时才会执行闭包。
static CONFIG: LazyLock<HashMap<&'static str, u32>> = LazyLock::new(|| {
    println!("      （初始化 CONFIG：只会出现一次）");
    HashMap::from([("timeout", 30), ("retries", 3)])
});

/// 全局可变状态：LazyLock<Mutex<..>>
static REGISTRY: LazyLock<Mutex<Vec<String>>> = LazyLock::new(|| Mutex::new(Vec::new()));

/// OnceLock 做「运行时决定一次」的全局值，比如命令行参数解析后的配置。
static APP_NAME: OnceLock<String> = OnceLock::new();

/// 统计初始化闭包实际执行了几次
static INIT_COUNT: AtomicUsize = AtomicUsize::new(0);

/// 结构体里的惰性缓存字段：方法只要 &self。
struct Report {
    rows: Vec<u32>,
    total_cache: OnceCell<u32>, // 第一次需要时计算
    computed: Cell<u32>,        // 统计计算了几次
}

impl Report {
    fn new(rows: Vec<u32>) -> Report {
        Report {
            rows,
            total_cache: OnceCell::new(),
            computed: Cell::new(0),
        }
    }

    fn total(&self) -> u32 {
        *self.total_cache.get_or_init(|| {
            self.computed.set(self.computed.get() + 1);
            println!("      （正在计算总和……）");
            self.rows.iter().sum()
        })
    }
}

fn main() {
    step(1, "OnceCell：手动、单线程");
    let cell: OnceCell<String> = OnceCell::new();
    println!("    初始 get() = {:?}", cell.get());
    let v = cell.get_or_init(|| {
        println!("      （闭包执行了）");
        "第一次".to_string()
    });
    println!("    get_or_init 返回 {v:?}");
    let v2 = cell.get_or_init(|| {
        println!("      （这行永远不会打印）");
        "第二次".to_string()
    });
    println!("    再次 get_or_init 返回 {v2:?}（闭包没执行）");
    println!(
        "    set(\"x\") = {:?}（已经有值了，值被还回来）",
        cell.set("x".to_string())
    );
    let empty: OnceCell<i32> = OnceCell::new();
    println!(
        "    新 cell 上 set(1) = {:?}，再 set(2) = {:?}",
        empty.set(1),
        empty.set(2)
    );
    let mut owned = cell;
    println!(
        "    take() = {:?}（拿走后可以重新初始化），之后 get() = {:?}",
        owned.take(),
        owned.get()
    );

    step(2, "LazyCell：自动、单线程（第一次解引用时初始化）");
    let lazy: LazyCell<Vec<u32>> = LazyCell::new(|| {
        println!("      （LazyCell 初始化）");
        (1..=5).collect()
    });
    println!("    还没碰它，什么也没发生");
    println!("    第一次使用 len = {}", lazy.len());
    println!("    第二次使用 sum = {}", lazy.iter().sum::<u32>());

    step(3, "结构体里的惰性缓存字段");
    let r = Report::new(vec![10, 20, 30]);
    println!("    total = {}", r.total());
    println!("    total = {}", r.total());
    println!("    总共计算了 {} 次", r.computed.get());

    step(4, "static + LazyLock：全局只读配置（取代 lazy_static!）");
    println!("    main 刚进来，CONFIG 还没初始化");
    println!("    timeout = {}", CONFIG["timeout"]);
    println!("    retries = {}", CONFIG["retries"]);
    REGISTRY.lock().unwrap().push("module-a".into());
    REGISTRY.lock().unwrap().push("module-b".into());
    println!("    REGISTRY = {:?}", REGISTRY.lock().unwrap());

    step(5, "OnceLock：线程安全；多线程同时初始化，只有一个闭包执行");
    let shared: OnceLock<u64> = OnceLock::new();
    let mut seen = thread::scope(|s| {
        let handles: Vec<_> = (0..4)
            .map(|i| {
                let shared = &shared;
                s.spawn(move || {
                    // 哪个线程先抢到初始化权，由调度决定；但闭包只会执行一次
                    *shared.get_or_init(|| {
                        INIT_COUNT.fetch_add(1, Ordering::SeqCst);
                        100 + i // 值取决于哪个线程赢了
                    })
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect::<Vec<u64>>()
    });
    seen.dedup(); // 所有线程拿到的是同一个值
    println!(
        "    初始化闭包执行次数 = {}",
        INIT_COUNT.load(Ordering::SeqCst)
    );
    println!(
        "    所有线程观察到的值只有一种（去重后长度 = {}）",
        seen.len()
    );

    step(6, "OnceLock 做进程级全局（只能设置一次）");
    println!("    设置前 get = {:?}", APP_NAME.get());
    println!(
        "    第一次 set = {:?}",
        APP_NAME.set("demo-app".to_string())
    );
    println!(
        "    第二次 set = {:?}（Err，把值还回来）",
        APP_NAME.set("other".to_string())
    );
    println!("    get = {:?}", APP_NAME.get());

    step(7, "怎么选");
    println!("    - 只在单线程，值要等到第一次用才算，且闭包写死    → LazyCell");
    println!("    - 只在单线程，初始化时机/参数要自己控制           → OnceCell");
    println!("    - static 全局，初始化逻辑固定                     → LazyLock");
    println!("    - static 全局，初始化值要等运行时才知道            → OnceLock");
    println!(
        "    - 老项目里的 lazy_static! / once_cell::sync::Lazy → 新代码改用 LazyLock（Rust 1.80+）"
    );

    println!("\n全部完成");
}
