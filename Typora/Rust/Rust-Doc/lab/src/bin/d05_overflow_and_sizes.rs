//! # d05_overflow_and_sizes：debug/release 行为差异 + size_of/align_of 报告
//!
//! 运行：`cargo run -p lab --bin d05_overflow_and_sizes`
//! 对比：`cargo run --release -p lab --bin d05_overflow_and_sizes`
//! 观察：
//!   - 整数溢出：debug 下 panic（本程序用 catch_unwind 接住并报告），release 下静默回绕。
//!   - `debug_assert!` 只在 debug 里生效。
//!   - 常见类型的大小；Option<Box<T>>、Option<&T> 与 T 同大小（空指针优化）。
//!
//! 试着改改：
//! 1. 把 `checked_add` 的结果直接 `.unwrap()`，观察 None 时的 panic 信息。
//! 2. 给 `Layout` 结构体加 `#[repr(C)]`，字段顺序固定后 size 可能变大。
//! 3. 把 `Shape` 枚举再加一个 `[u8; 100]` 的变体，观察整个枚举的大小暴涨（最大变体决定大小）。
//! 4. 写 `let x: u8 = 256;`：编译期直接报错（deny 级 lint `overflowing_literals`，不是 E 编号错误）。

use std::mem::{align_of, size_of};
use std::panic::{self, AssertUnwindSafe};

#[allow(dead_code)]
struct Rearranged {
    a: u8,
    b: u32,
    c: u8,
}

#[allow(dead_code)]
#[repr(C)]
struct CLayout {
    a: u8,
    b: u32,
    c: u8,
}

#[allow(dead_code)]
enum Shape {
    Circle(f64),
    Rect(f64, f64),
    Unit,
}

macro_rules! sz {
    ($t:ty) => {
        println!(
            "  {:<24} size = {:>3}  align = {}",
            stringify!($t),
            size_of::<$t>(),
            align_of::<$t>()
        );
    };
}

fn add_u8(a: u8, b: u8) -> u8 {
    a + b // debug：溢出 panic；release：回绕
}

fn main() {
    println!(
        "当前构建：{}",
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
    );

    println!("\n1. 整数溢出");
    panic::set_hook(Box::new(|_| {})); // 隐藏默认 panic 输出
    let r = panic::catch_unwind(AssertUnwindSafe(|| add_u8(std::hint::black_box(250), 10)));
    let _ = panic::take_hook();
    match r {
        Ok(v) => println!("  250u8 + 10 = {v}（release：静默回绕）"),
        Err(_) => println!("  250u8 + 10 panic 了（debug：attempt to add with overflow）"),
    }
    println!("  checked_add    = {:?}", 250u8.checked_add(10));
    println!("  wrapping_add   = {:?}", 250u8.wrapping_add(10));
    println!("  saturating_add = {:?}", 250u8.saturating_add(10));
    println!("  overflowing_add= {:?}", 250u8.overflowing_add(10));

    println!("\n2. debug_assert! 只在 debug 里生效");
    let two = std::hint::black_box(1 + 1);
    let r = panic::catch_unwind(|| debug_assert!(two == 3, "数学坏了"));
    println!("  debug_assert 失败是否触发 panic: {}", r.is_err());

    println!("\n3. 基本类型大小");
    sz!(u8);
    sz!(i32);
    sz!(u64);
    sz!(u128);
    sz!(usize);
    sz!(char);
    sz!(bool);
    sz!(f64);
    sz!(());

    println!("\n4. 指针与胖指针（fat pointer）");
    sz!(&u8);
    sz!(&str);
    sz!(&[i32]);
    sz!(Box<i32>);
    sz!(Box<dyn Fn()>);
    sz!(&dyn std::fmt::Debug);

    println!("\n5. 堆上容器的「栈上部分」");
    sz!(String);
    sz!(Vec<u8>);
    sz!(Vec<u64>);
    sz!(std::collections::HashMap<u8, u8>);
    sz!(std::rc::Rc<i32>);

    println!("\n6. 空指针优化（niche optimization）");
    sz!(Option<u8>);
    sz!(Option<u32>);
    sz!(Option<&u8>);
    sz!(Option<Box<i32>>);
    sz!(Option<std::num::NonZeroU32>);
    sz!(Option<String>);

    println!("\n7. 结构体字段重排 & enum");
    sz!(Rearranged);
    sz!(CLayout);
    sz!(Shape);
    sz!(Result<u8, ()>);
    sz!(Option<Option<bool>>);
}
