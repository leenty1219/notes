//! # c06_enum_size_niche：枚举有多大？—— 判别标签、对齐与「空位优化」（niche optimization）
//!
//! 运行：`cargo run -p lab --bin c06_enum_size_niche`
//!
//! ## 观察什么
//! - 枚举大小 ≈ 最大变体的载荷 + 判别标签（tag），再按对齐向上取整。
//! - `Option<&T>`、`Option<Box<T>>`、`Option<NonZeroU32>`、`Option<String>`、`Option<Vec<T>>`
//!   与不带 Option 的版本一样大——因为这些类型有「永远不会出现的位模式」（空位 niche，比如指针不会是 0），
//!   编译器把 `None` 藏在那个位模式里，不再额外存 tag。
//! - `Option<u32>` 没有这样的空位，所以是 8 字节（4 tag/对齐 + 4 数据）。
//! - 枚举的大小由「最大」变体决定：一个大变体会撑大所有实例。常见优化：把大变体 `Box` 起来。
//!
//! ## 试着改改
//! 1. 在 `Big` 枚举里把 `[u8; 1000]` 变体改成 `Box<[u8; 1000]>`，看 size_of 变成多少。
//! 2. 给 `Shape` 增加一个 `Triangle(f64, f64, f64)` 变体，观察大小变化（最大载荷变大）。
//! 3. 把 `#[repr(u8)]` 去掉/换成 `#[repr(u32)]`，观察 `Level` 的大小。
//! 4. 尝试 `transmute` 之类的未定义行为不要碰——本例只用安全的 `size_of`。
//!
//! 注意：布局细节是实现细节，除 repr(C)/repr(u8) 等显式承诺外，不同编译器版本可能不同；
//! 下面打印的数字是在本机 rustc 1.97 + aarch64 上观察到的。

// 故意制造一个「大变体」的枚举来演示尺寸；clippy 的 large_enum_variant 正是针对它的。
#![allow(clippy::large_enum_variant)]

use std::mem::{align_of, size_of};
use std::num::NonZeroU32;
use std::rc::Rc;

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

macro_rules! show {
    ($t:ty) => {
        println!(
            "  {:<34} size = {:>3}, align = {}",
            stringify!($t),
            size_of::<$t>(),
            align_of::<$t>()
        );
    };
}

#[allow(dead_code)]
enum Level {
    Low,
    Mid,
    High,
}

#[allow(dead_code)]
enum Shape {
    Circle(f64),
    Rect(f64, f64),
    Unit,
}

#[allow(dead_code)]
enum Big {
    Small(u8),
    Huge([u8; 1000]),
}

#[allow(dead_code)]
enum BigBoxed {
    Small(u8),
    Huge(Box<[u8; 1000]>),
}

#[allow(dead_code)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}

#[allow(dead_code)]
enum Never {} // 无变体枚举：不可能有值，大小为 0

fn main() {
    println!("=== 枚举大小与空位优化 ===");

    step(1, "无数据枚举：只需要标签");
    show!(Level);
    show!(Never);
    show!(Option<Level>);
    println!(
        "  Level 只有 3 个值，1 字节足够；Option<Level> 仍然 1 字节：用 tag 的第 4 个取值表示 None。"
    );

    step(2, "带数据：最大变体 + 标签");
    show!(Shape);
    println!("  Circle(f64)=8、Rect(f64,f64)=16、Unit=0 → 最大载荷 16，再加 tag，对齐 8 → 24。");
    show!(Message);
    println!(
        "  Message 里 Write(String) 是 24 字节，String 的指针位置有空位，tag 藏进去 → 仍 24。"
    );

    step(3, "Option<T> 空位优化：指针永远不为 0");
    show!(&u32);
    show!(Option<&u32>);
    show!(Box<u32>);
    show!(Option<Box<u32>>);
    show!(Rc<u32>);
    show!(Option<Rc<u32>>);
    show!(&[u8]);
    show!(Option<&[u8]>);
    show!(String);
    show!(Option<String>);
    show!(Vec<u8>);
    show!(Option<Vec<u8>>);
    show!(fn(i32) -> i32);
    show!(Option<fn(i32) -> i32>);
    println!("  → 这就是 Rust 的 Option<&T> 与 C 的「可能为 NULL 的指针」同样大的原因：零成本。");

    step(4, "没有空位的类型：Option 要多加标签");
    show!(u32);
    show!(Option<u32>);
    show!(u64);
    show!(Option<u64>);
    show!(f64);
    show!(Option<f64>);
    show!(NonZeroU32);
    show!(Option<NonZeroU32>);
    println!(
        "  NonZeroU32 保证不为 0，于是 0 这个位模式被让给 None：Option<NonZeroU32> 仍是 4 字节。"
    );
    show!(bool);
    show!(Option<bool>);
    show!(char);
    show!(Option<char>);
    println!("  bool 只用 0/1、char 只用到 0x10FFFF，剩余位模式都是空位。");
    show!(Option<Option<bool>>);
    show!(Option<Option<Option<bool>>>);

    step(5, "最大变体撑大所有实例 → Box 掉大变体");
    show!(Big);
    show!(BigBoxed);
    println!("  一个 Vec<Big> 里每个元素都是 1001+ 字节，哪怕大多数是 Small。");
    println!("  clippy 有 large_enum_variant 警告专门提醒这件事。");

    step(6, "Result 同理");
    show!(Result<u32, ()>);
    show!(Result<(), Box<dyn std::error::Error>>);
    show!(Result<Box<u32>, ()>);
    show!(Result<NonZeroU32, std::convert::Infallible>);

    step(7, "元组/数组/切片引用 与 dyn");
    show!(&dyn std::fmt::Debug);
    show!(Box<dyn std::fmt::Debug>);
    show!(Option<Box<dyn std::fmt::Debug>>);

    println!("\n=== 结束 ===");
}
