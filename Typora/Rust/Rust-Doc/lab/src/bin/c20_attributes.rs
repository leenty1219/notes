//! # c20_attributes：常用属性、`const fn`、`static` / `const` / 懒初始化
//!
//! 运行：`cargo run -p lab --bin c20_attributes`
//! 附加：`cargo run -p lab --bin c20_attributes --release`（观察 `debug_assertions` / `cfg!` 的差别）
//!
//! 观察：`#[must_use]`、`#[deprecated]`、`#[inline]`、`#[cfg]` / `cfg!`、`#[derive]`、
//! `#[allow/warn/deny/expect]`、`#[repr]`、`#[non_exhaustive]`；`const` vs `static` vs `LazyLock`/`OnceLock`。
//!
//! 试着改改：
//! 1. 去掉 `#[allow(deprecated)]`：编译警告 `use of deprecated function`。
//! 2. 不使用 `compute()` 的返回值（单独一行 `compute(1);`）：警告 `unused_must_use`。
//! 3. 把 `#[expect(unused_variables)]` 下面的变量用起来：警告 `unfulfilled_lint_expectation`（expect 的特性：期望的 lint 没触发就提醒你）。
//! 4. 把 `static COUNT: AtomicUsize` 改成 `static mut`：要写 unsafe，且 2024 下引用它会被拒绝。

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, OnceLock};

#[must_use = "忽略结果会丢失计算"]
fn compute(x: i32) -> i32 {
    x * 2
}

#[deprecated(since = "0.2.0", note = "请改用 compute")]
fn old_compute(x: i32) -> i32 {
    x + x
}

#[inline] // 建议内联（只是建议）；#[inline(always)] 更强，#[inline(never)] 禁止
fn tiny(x: u32) -> u32 {
    x + 1
}

#[cfg(target_os = "macos")]
fn platform() -> &'static str {
    "macOS"
}
#[cfg(not(target_os = "macos"))]
fn platform() -> &'static str {
    "其它系统"
}

#[cfg(debug_assertions)]
const MODE: &str = "debug 构建";
#[cfg(not(debug_assertions))]
const MODE: &str = "release 构建";

#[repr(u8)]
#[derive(Debug, Clone, Copy)]
enum Op {
    Add = 1,
    Sub = 2,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Tag(String);

// const：每个使用处都"内联一份"，没有固定地址
const MAX: usize = 3;
// static：整个程序一个地址，'static 生命周期；可变需要原子/锁
static COUNT: AtomicUsize = AtomicUsize::new(0);
// 懒初始化（1.80+ 稳定于 std）：第一次访问才执行；以前用 once_cell / lazy_static
static CONFIG: LazyLock<Vec<u32>> = LazyLock::new(|| {
    println!("  （CONFIG 初始化中，只会打印一次）");
    vec![1, 2, 3]
});
// OnceLock：运行时一次性设置
static NAME: OnceLock<String> = OnceLock::new();

fn main() {
    println!("== 1. must_use ==");
    let r = compute(21);
    println!("  compute = {r}");

    println!("== 2. deprecated ==");
    #[allow(deprecated)]
    let old = old_compute(4);
    println!("  old_compute = {old}");

    println!("== 3. inline / cfg ==");
    println!("  tiny(1) = {}", tiny(1));
    println!("  platform = {}，{MODE}", platform());
    // cfg! 是运行期的布尔值（两个分支都会被编译检查）；#[cfg] 是编译期删除代码
    println!("  cfg!(debug_assertions) = {}", cfg!(debug_assertions));
    println!(
        "  cfg!(target_pointer_width = \"64\") = {}",
        cfg!(target_pointer_width = "64")
    );

    println!("== 4. lint 控制 ==");
    #[expect(unused_variables)]
    let not_used = 1;
    #[allow(clippy::needless_range_loop)]
    for i in 0..MAX {
        COUNT.fetch_add(i, Ordering::Relaxed);
    }
    println!("  COUNT = {}", COUNT.load(Ordering::Relaxed));

    println!("== 5. repr / derive ==");
    println!(
        "  Op::Sub as u8 = {}, size_of::<Op>() = {}",
        Op::Sub as u8,
        size_of::<Op>()
    );
    let _ = Op::Add;
    let t = Tag::default();
    println!("  {t:?} {}", t == Tag(String::new()));

    println!("== 6. 懒初始化 ==");
    println!("  还没访问 CONFIG");
    println!("  CONFIG = {:?}", *CONFIG);
    println!("  CONFIG 再访问一次 = {}", CONFIG.len());
    NAME.set("alice".into()).unwrap();
    println!(
        "  NAME = {}，再 set 会失败: {}",
        NAME.get().unwrap(),
        NAME.set("bob".into()).is_err()
    );
}
