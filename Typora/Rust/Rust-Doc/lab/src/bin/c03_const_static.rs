//! # c03_const_static:const、static、const fn
//!
//! 运行:`cargo run -p lab --bin c03_const_static`
//!
//! 对应文档:docs/ch03-common-concepts.md(声明常量 / const 与 static)
//!
//! ## 观察什么
//! - `const`:编译期常量,每个使用处都被“内联复制”,**没有固定地址**。
//! - `static`:整个程序生命周期里只有**一份**内存,有固定地址(`&STATIC` 每次都一样)。
//! - `static mut` 需要 `unsafe` 才能读写,在 2024 版次里连对它取引用都是错误——
//!   用 `AtomicXxx`、`Mutex`、`OnceLock` 替代。
//! - `const fn`:可以在编译期调用的函数,于是它的结果可以用来初始化 `const` / `static` / 数组长度。
//! - 常量和静态变量的类型**必须**标注。
//!
//! ## 试着改改
//! 1. 写 `const X = 5;`。预期:`error: missing type for `const` item`。
//! 2. 写 `const mut X: i32 = 5;`。预期:`error: const globals cannot be mutable`。
//! 3. 写 `static mut COUNTER: u32 = 0; COUNTER += 1;`(不加 unsafe)。预期:`error[E0133]: use of mutable static is unsafe and requires unsafe block`。
//! 4. 把 `const fn square` 里的 `x * x` 换成 `println!("{x}")`。预期:`error[E0015]: cannot call non-const formatting macro in constant functions`。
//! 5. 写 `const V: Vec<i32> = vec![1];`。预期:`error[E0015]: cannot call non-const associated function `Box::<[i32; 1]>::new_uninit` in constants`
//!    (`vec!` 要在堆上分配,不能在常量里做)。
//!    想要“全局的 Vec / String / HashMap”,用 `static X: LazyLock<...>` 或 `OnceLock`。

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{LazyLock, OnceLock};

// ---- const:编译期常量 ----
const SECONDS_IN_THREE_HOURS: u32 = 60 * 60 * 3; // 常量表达式可以做算术
const GREETING: &str = "你好"; // 字符串常量的类型是 &'static str,可以省略 'static
const PRIMES: [u32; 5] = [2, 3, 5, 7, 11]; // 数组常量
const MAX_LEN: usize = PRIMES.len() * 2; // 常量可以引用其他常量,len() 是 const fn

// ---- const fn:编译期可调用的函数 ----
const fn square(x: u32) -> u32 {
    x * x
}
const NINE: u32 = square(3); // 用 const fn 初始化常量
const BUFFER_SIZE: usize = square(4) as usize; // as 在 const 里也能用
static LOOKUP: [u8; BUFFER_SIZE] = make_lookup(); // 数组长度也能是 const 表达式

const fn make_lookup() -> [u8; BUFFER_SIZE] {
    let mut t = [0_u8; BUFFER_SIZE];
    let mut i = 0;
    // const fn 里不能用 for(迭代器 trait 不是 const),要用 while + 手动下标
    while i < BUFFER_SIZE {
        t[i] = (i * 2) as u8;
        i += 1;
    }
    t
}

// ---- static:全局唯一的一份内存 ----
static APP_NAME: &str = "rust-lab";
static CALL_COUNT: AtomicU32 = AtomicU32::new(0); // 要修改全局状态,用原子类型(或 Mutex)
// OnceLock:初始值要等运行期才知道(比如命令行/配置文件)时用它;初始值在声明处就能写出来时,优先用下面的 LazyLock
static CONFIG: OnceLock<String> = OnceLock::new();
static SQUARES: LazyLock<Vec<u32>> = LazyLock::new(|| {
    // 第一次访问时才执行,之后复用结果
    println!("    (LazyLock 正在初始化:这行只会出现一次)");
    (1..=5).map(|n| n * n).collect()
});

// static mut:2024 版次里禁止对它取引用(static_mut_refs 变成默认拒绝)
// 这里演示最“安全”的用法:只通过原始指针读写,且包在 unsafe 里。生产代码请不要这么写。
static mut LEGACY_COUNTER: u32 = 0;

fn bump() -> u32 {
    CALL_COUNT.fetch_add(1, Ordering::Relaxed) + 1
}

struct Canvas;
impl Canvas {
    // 关联常量:属于类型的常量
    const SCALE: f64 = 2.5;
    const fn area(side: f64) -> f64 {
        Self::SCALE * side * side
    }
}

fn main() {
    println!("[步骤1] const:每次使用都像把值直接写在那里");
    println!("  三小时 = {SECONDS_IN_THREE_HOURS} 秒");
    println!("  GREETING = {GREETING}");
    println!("  PRIMES = {PRIMES:?}, MAX_LEN = {MAX_LEN}");
    println!("  NINE = {NINE}(由 const fn square(3) 在编译期算出)");

    println!("[步骤2] const fn 也可以在运行期照常调用");
    let n = std::env::args().count() as u32 + 4; // 运行期才知道
    println!("  square({n}) = {}", square(n));
    println!(
        "  Canvas::area(2.0) = {}(关联常量 + const fn)",
        Canvas::area(2.0)
    );

    println!("[步骤3] 用 const 表达式做数组长度");
    println!(
        "  LOOKUP 长度 = {},前 5 项 = {:?}",
        LOOKUP.len(),
        &LOOKUP[..5]
    );

    println!("[步骤4] static:地址唯一");
    let p1 = &raw const APP_NAME;
    let p2 = &raw const APP_NAME;
    println!("  APP_NAME = {APP_NAME},两次取地址相同? {}", p1 == p2);

    println!("[步骤5] 原子类型做全局计数");
    for _ in 0..3 {
        let c = bump();
        println!("  第 {c} 次调用 bump()");
    }
    println!("  CALL_COUNT 现在 = {}", CALL_COUNT.load(Ordering::Relaxed));

    println!("[步骤6] OnceLock:只能 set 一次");
    println!("  CONFIG.get() = {:?}", CONFIG.get());
    println!("  第一次 set: {:?}", CONFIG.set("debug=true".to_string()));
    println!(
        "  第二次 set: {:?}(已经有值,返回 Err 并带回新值)",
        CONFIG.set("debug=false".to_string())
    );
    println!("  CONFIG.get() = {:?}", CONFIG.get());

    println!("[步骤7] LazyLock:第一次用到才初始化");
    println!("  第一次访问前……");
    println!("  SQUARES = {:?}", *SQUARES);
    println!("  第二次访问:{:?}", SQUARES.iter().sum::<u32>());

    println!("[步骤8] static mut(了解即可)");
    // SAFETY: 单线程,没有其它地方访问它;用 raw 指针避免创建引用
    unsafe {
        let p = &raw mut LEGACY_COUNTER;
        *p += 1;
        println!("  LEGACY_COUNTER = {}", *p);
    }

    println!("[步骤9] const vs static 速记");
    println!("  const:像 C 的 #define / Swift 的 `let`(全局),内联,无地址");
    println!("  static:像 C 的全局变量,有地址,可放 interior mutability(Atomic / Mutex / OnceLock)");
}
