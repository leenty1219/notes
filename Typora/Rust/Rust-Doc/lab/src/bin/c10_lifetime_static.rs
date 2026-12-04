//! # c10_lifetime_static：`'static` 的各种面孔、Box::leak、thread::spawn 与 scoped threads
//!
//! 运行：`cargo run -p lab --bin c10_lifetime_static`
//!
//! 观察：`&'static T`（引用指向永不释放的数据）与 `T: 'static`（类型里没有短命借用）是两回事。
//!
//! ## 试着改改
//! 1. 在 `[步骤4]` 里把 `move` 去掉：E0373（闭包可能比当前函数活得久）。
//! 2. 在 `[步骤4]` 里让 `thread::spawn` 的闭包借用局部 `data`（`&data`）：E0373 / `borrowed value does not live long enough`；改用 `thread::scope`。
//! 3. 删掉 `leak_config` 返回值的使用，运行 `cargo run` 配合 `valgrind`/`leaks`（macOS: `leaks --atExit -- target/debug/c10_lifetime_static`）观察泄漏。
//! 4. 把 `static COUNTER: AtomicUsize` 改成 `static mut`：需要 `unsafe`，且 2024 版对 `&mut STATIC` 直接报错 `static_mut_refs`。

use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

// ---------- 'static 的来源 1：字面量 / const / static ----------
const VERSION: &str = "1.0"; // &'static str
static BANNER: &str = "== c10 =="; // 'static 数据，整个程序运行期间存在
static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn literal() -> &'static str {
    "字符串字面量存放在可执行文件的只读段里"
}

// ---------- 来源 2：Box::leak，运行期制造 'static ----------
fn leak_config(s: String) -> &'static str {
    // 把堆内存“泄漏”掉：永远不会被释放，所以可以拿到 'static 引用。
    // 适合：全程序生命周期的配置/命令行参数，只调用有限次。别在循环里调用！
    Box::leak(s.into_boxed_str())
}

// ---------- 来源 3：OnceLock / LazyLock（惰性初始化的 static）----------
fn global_name() -> &'static String {
    static NAME: OnceLock<String> = OnceLock::new();
    NAME.get_or_init(|| {
        println!("  （只初始化一次）");
        "全局名字".to_string()
    })
}

// ---------- T: 'static 不等于“活到永远” ----------
fn is_static<T: 'static>(_: &T) {}

fn main() {
    println!("[步骤1] 字面量 / const / static");
    println!("  {BANNER} v{VERSION} / {}", literal());
    COUNTER.fetch_add(1, Ordering::Relaxed);
    println!("  COUNTER = {}", COUNTER.load(Ordering::Relaxed));

    println!("[步骤2] Box::leak");
    let cfg: &'static str = leak_config(format!("运行时拼出来的配置 {}", 42));
    println!("  {cfg}");

    println!("[步骤3] OnceLock 全局（调用两次，只初始化一次）");
    let a = global_name();
    let b = global_name();
    println!("  同一个地址：{}", std::ptr::eq(a, b));

    println!("[步骤4] thread::spawn 要求 'static：必须 move 所有权进去");
    let data = [1, 2, 3];
    let h = thread::spawn(move || data.iter().sum::<i32>()); // data 被 move，闭包不含借用
    println!("  子线程求和 = {}", h.join().unwrap());

    println!("[步骤5] thread::scope：线程保证在作用域结束前 join，所以可以借用局部变量");
    let mut numbers = vec![10, 20, 30];
    let text = String::from("共享只读");
    thread::scope(|s| {
        s.spawn(|| println!("  线程 A 读 text = {text}, numbers.len = {}", numbers.len()));
        s.spawn(|| println!("  线程 B 读 text = {text}"));
    }); // 这里隐式 join
    thread::scope(|s| {
        s.spawn(|| numbers.push(40)); // 独占借用
    });
    println!("  scope 结束后 numbers = {numbers:?}（仍属于 main）");

    println!("[步骤6] T: 'static 的判定");
    is_static(&String::from("owned")); // String 不含借用 -> 'static
    is_static(&"lit"); // &'static str
    let local = String::from("x");
    let _r = &local;
    // is_static(&_r); // 取消注释：&String 含短命借用 -> `local` does not live long enough
    println!("  String、&'static str 满足 T: 'static；&local 不满足");
    println!("  泄漏的 cfg 也满足：{}", {
        is_static(&cfg);
        "是"
    });
}
