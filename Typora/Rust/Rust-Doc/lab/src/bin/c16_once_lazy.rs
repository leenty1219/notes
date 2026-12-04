//! # c16_once_lazy：Once / OnceLock / LazyLock（线程安全的「只初始化一次」）
//!
//! 运行：`cargo run -p lab --bin c16_once_lazy`
//!
//! 对应文档：`docs/ch16-concurrency.md` →「Once / OnceLock / LazyLock」
//!
//! ## 观察什么
//! - `Once`：只管「某段代码只运行一次」，不存值。`call_once` 之后别的线程会等它完成。
//! - `OnceLock<T>`：能存一个值的「一次性格子」。`get_or_init(|| ...)` 多线程同时调用，闭包只运行一次，大家拿到同一个引用。
//! - `LazyLock<T>`：`OnceLock` + 初始化闭包，**第一次解引用时**才初始化。放进 `static` 就是全局惰性单例。
//!   它取代了第三方的 `lazy_static!` 和 `once_cell::sync::Lazy`（自 Rust 1.80 起在标准库里稳定）。
//! - 单线程版本：`std::cell::OnceCell` / `LazyCell`（不是 Sync，不用原子操作，更便宜）。
//! - 初始化时 panic：`Once` 会「中毒」，`OnceLock` 则保持未初始化可以重试（步骤 6）。
//!
//! ## 试着改改
//! 1. 步骤 3：把 `LazyLock` 里的初始化闭包改成会 panic，看第二次访问是否也 panic（LazyLock 会中毒）。
//! 2. 步骤 2：把第二次 `CONFIG.set(..)` 挪到第一次之前（或去掉第一次），看 `set` 在「已初始化」时如何返回 `Err(值)`。
//! 3. 步骤 3：把 `static TABLE: LazyLock<HashMap<..>>` 换成 `static TABLE: HashMap<..> = HashMap::new()` 再 insert → 编译错误（static 里不能运行这种非 const 初始化）。
//! 4. 步骤 4：给 `OnceCell` 在另一个线程里 `get_or_init` → 编译错误 E0277（`OnceCell` 不是 Sync）。

use std::cell::{LazyCell, OnceCell};
use std::collections::HashMap;
use std::panic;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, Once, OnceLock};
use std::thread;
use std::time::Duration;

fn step(n: u32, title: &str) {
    println!("\n── [{n}] {title} ──");
}

#[derive(Debug)]
struct Config {
    name: &'static str,
    workers: usize,
}

static INIT: Once = Once::new();
static CONFIG: OnceLock<Config> = OnceLock::new();

/// 全局惰性查表：第一次解引用时才构造；之后所有线程共享同一张表（只读）
static TABLE: LazyLock<HashMap<&'static str, u32>> = LazyLock::new(|| {
    println!("  [LazyLock] 正在构建 TABLE（这行只会出现一次）");
    thread::sleep(Duration::from_millis(30)); // 假装构建很慢
    HashMap::from([("one", 1), ("two", 2), ("three", 3)])
});

fn main() {
    step(1, "Once：一段代码只运行一次");
    let hs: Vec<_> = (0..4)
        .map(|i| {
            thread::spawn(move || {
                INIT.call_once(|| {
                    // 4 个线程同时到达这里，只有一个会执行闭包，其余的等它结束
                    println!("  [Once] 线程 {i} 执行了一次性初始化");
                    thread::sleep(Duration::from_millis(30));
                });
                // 走到这里时，初始化一定已经完成
                INIT.is_completed()
            })
        })
        .collect();
    let all_completed = hs.into_iter().all(|h| h.join().unwrap());
    println!("  所有线程通过 call_once 之后都看到 is_completed = {all_completed}");
    println!("  注：上面打印的线程编号（i）具体是几，不固定；但恰好打印一行");

    step(2, "OnceLock：值要等「运行时输入」才知道时用它");
    // 取舍：初始化内容在声明处就确定 → 用 LazyLock（步骤 3）；
    // 初始化内容依赖启动后才有的输入（命令行参数、配置文件）→ 用 OnceLock，在 main 里 set 一次。
    println!("  初始化之前 get() = {:?}", CONFIG.get());
    let workers_from_args = 4; // 假装这是从命令行解析来的
    CONFIG
        .set(Config {
            name: "demo",
            workers: workers_from_args,
        })
        .expect("只应初始化一次");
    let hs: Vec<_> = (0..4)
        .map(|_| {
            thread::spawn(|| {
                let c = CONFIG.get().expect("main 已经初始化过");
                c as *const Config as usize // 返回地址，用来验证「同一个对象」
            })
        })
        .collect();
    let addrs: Vec<usize> = hs.into_iter().map(|h| h.join().unwrap()).collect();
    println!(
        "  四个线程拿到的地址完全相同 ? {}",
        addrs.windows(2).all(|w| w[0] == w[1])
    );
    if let Some(c) = CONFIG.get() {
        println!("  读取字段：name = {}，workers = {}", c.name, c.workers);
    }
    // 已经初始化过：set 失败，把你给的值原样还回来
    match CONFIG.set(Config {
        name: "second",
        workers: 1,
    }) {
        Ok(()) => println!("  set 成功（不应发生）"),
        Err(rejected) => println!("  再 set 被拒绝，值还给你: {rejected:?}"),
    }

    // get_or_init：多个线程竞争初始化，闭包只运行一次（用局部 OnceLock + scope，不需要 static）
    let cell: OnceLock<String> = OnceLock::new();
    let runs = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                cell.get_or_init(|| {
                    runs.fetch_add(1, Ordering::SeqCst);
                    thread::sleep(Duration::from_millis(20));
                    "初始化完成".to_string()
                });
            });
        }
    });
    println!(
        "  4 个线程同时 get_or_init：闭包运行了 {} 次，值 = {:?}",
        runs.load(Ordering::SeqCst),
        cell.get()
    );
    println!(
        "  局部 OnceLock: 再 set = {:?}（先到先得）",
        cell.set("B".to_string())
    );

    step(3, "LazyLock：static 里的惰性全局");
    println!("  main 开始，TABLE 还没人碰，没有构建");
    let hs: Vec<_> = (0..3)
        .map(|_| thread::spawn(|| TABLE.get("two").copied())) // 第一次解引用触发构建
        .collect();
    let got: Vec<Option<u32>> = hs.into_iter().map(|h| h.join().unwrap()).collect();
    println!("  三个线程查 \"two\": {got:?}");
    println!("  再查 \"three\" = {:?}（不会再构建）", TABLE.get("three"));
    println!("  表大小 = {}", TABLE.len());
    // 局部的 LazyLock 与 LazyLock::force
    let lazy = LazyLock::new(|| {
        println!("  [LazyLock] 局部值被构建");
        42
    });
    println!("  创建了 lazy 但还没解引用");
    LazyLock::force(&lazy); // 显式触发
    println!("  *lazy = {}", *lazy);

    step(4, "单线程版本：OnceCell / LazyCell（std::cell，不是 Sync）");
    let once: OnceCell<Vec<i32>> = OnceCell::new();
    println!("  get = {:?}", once.get());
    let v = once.get_or_init(|| vec![1, 2, 3]);
    println!("  get_or_init 之后 = {v:?}");
    let lazy_cell = LazyCell::new(|| {
        println!("  [LazyCell] 构建");
        "hello".len()
    });
    println!("  *lazy_cell = {}", *lazy_cell);
    println!("  再用一次 = {}（不会再构建）", *lazy_cell);

    step(5, "OnceLock 的取回/重置：take、into_inner、get_mut");
    let mut cell: OnceLock<i32> = OnceLock::new();
    cell.set(7).unwrap();
    if let Some(v) = cell.get_mut() {
        *v += 1; // 独占时可以修改
    }
    println!("  修改后 get = {:?}", cell.get());
    println!(
        "  take() 取走 = {:?}，之后 get = {:?}（又回到未初始化，可以重新 set）",
        cell.take(),
        cell.get()
    );
    cell.set(100).unwrap();
    println!("  into_inner = {:?}", cell.into_inner());

    step(6, "初始化时 panic：Once 中毒 vs OnceLock 可重试");
    panic::set_hook(Box::new(|_| {})); // 静音
    static ONCE2: Once = Once::new();
    let r = thread::spawn(|| ONCE2.call_once(|| panic!("初始化失败"))).join();
    println!(
        "  第一次 call_once 里 panic，线程 join 是 Err: {}",
        r.is_err()
    );
    println!("  Once 之后 is_completed = {}", ONCE2.is_completed());
    // call_once_force：即使「中毒」也强行再试一次，闭包参数能告诉你之前是否中毒
    ONCE2.call_once_force(|state| {
        println!(
            "  call_once_force 重试，之前中毒了吗? {}",
            state.is_poisoned()
        )
    });
    println!("  强行重试成功后 is_completed = {}", ONCE2.is_completed());

    // 局部 OnceLock + scope：不需要 static（static 里初始化固定的值，本来就该用 LazyLock）
    let retry: OnceLock<i32> = OnceLock::new();
    let r = thread::scope(|s| {
        s.spawn(|| {
            retry.get_or_init(|| -> i32 { panic!("第一次失败") });
        })
        .join()
    });
    println!(
        "  OnceLock：第一次 get_or_init 里 panic: {}，get = {:?}",
        r.is_err(),
        retry.get()
    );
    println!(
        "  OnceLock：再来一次 get_or_init = {}（正常成功，没有中毒）",
        retry.get_or_init(|| 7)
    );
}
