//! # c03_integers:整数类型、字面量、溢出的四种处理方式
//!
//! 运行:
//! - `cargo run -p lab --bin c03_integers`
//! - `cargo run -p lab --release --bin c03_integers`   (对比 debug / release 的溢出表现)
//! - `cargo run -p lab --bin c03_integers -- --overflow` (在 debug 下亲眼看到溢出 panic)
//!
//! 对应文档:docs/ch03-common-concepts.md(整数类型 / 整数溢出)
//!
//! ## 观察什么
//! - 12 种整数类型的最小值、最大值,和书里的表格对得上。
//! - 数字字面量的各种写法:`1_000`、`0xff`、`0o77`、`0b1111_0000`、`b'A'`、`57u8`。
//! - 溢出处理有四个系列:`wrapping_*`(回绕)、`checked_*`(返回 Option)、
//!   `saturating_*`(卡在边界)、`overflowing_*`(返回 (结果, 是否溢出))。
//!   这四个在 debug 和 release 里行为**完全一致**;只有裸的 `+` `-` `*` 才分模式。
//! - 步骤8:用 `--overflow` 运行,debug 下 panic;加 `--release` 则悄悄回绕成 0。
//!
//! ## 试着改改
//! 1. 在 main 里加一行 `let tiny: u8 = 256;`。
//!    预期:`error: literal out of range for `u8``(`#[deny(overflowing_literals)]`,默认直接是错误)。
//! 2. 在 main 里加 `let a: i32 = 5; let b: i64 = 6; let c = a + b;`。
//!    预期:`error[E0308]: mismatched types`(expected `i32`, found `i64`),同时伴随 `E0277: cannot add `i64` to `i32``。Rust 不做隐式整数转换。
//! 3. 删掉 `black_box(...)`,写成 `let big: u8 = 255; let boom = big + 1;`。
//!    预期:编译期 `error: this arithmetic operation will overflow`(`arithmetic_overflow` lint)。
//!    black_box 的作用就是骗过编译器,让它没法在编译期提前算出结果。
//! 4. 给 `let n = -5_i32;` 换成 `let n = -5_u32;`。预期:`error[E0600]: cannot apply unary operator `-` to type `u32``。
//! 5. 在 `Cargo.toml` 里给 `[profile.dev]` 加一行 `overflow-checks = false` 再运行 `--overflow`
//!    (改完记得还原!本仓库的 Cargo.toml 不归你改,可以复制成独立项目试)。

use std::hint::black_box;

/// 用宏批量打印各整数类型的范围,避免写 12 遍相同的代码。
macro_rules! show_range {
    ($($t:ty),*) => {
        $(
            println!(
                "  {:<6} {:>3} 位  最小 {:>41}  最大 {:>41}",
                stringify!($t),
                <$t>::BITS,
                <$t>::MIN,
                <$t>::MAX
            );
        )*
    };
}

fn main() {
    let overflow_flag = std::env::args().any(|a| a == "--overflow");

    println!("[步骤1] 各整数类型的范围(.MIN / .MAX / .BITS 是关联常量)");
    show_range!(
        i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
    );

    println!("[步骤2] 字面量的各种写法");
    println!("  98_222        = {}(下划线只为好读)", 98_222);
    println!("  0xff          = {}(十六进制)", 0xff);
    println!("  0o77          = {}(八进制)", 0o77);
    println!("  0b1111_0000   = {}(二进制)", 0b1111_0000);
    println!("  b'A'          = {}(ASCII 字节,类型一定是 u8)", b'A');
    println!("  57u8          = {}(后缀指定类型)", 57u8);
    println!("  1_000_i64     = {}(下划线 + 后缀)", 1_000_i64);
    println!(
        "  不写类型时整数默认是 i32:size_of 是 {} 字节",
        size_of_val(&42)
    );

    println!("[步骤3] 同一个数的不同进制输出");
    let n = 255;
    println!("  十进制 {n}  十六进制 {n:x} / {n:#X}  八进制 {n:o}  二进制 {n:b} / {n:#010b}");

    println!("[步骤4] 补码:负数的二进制");
    let neg: i8 = -1;
    println!("  -1_i8 的二进制 = {:08b}(全 1)", neg);
    println!("  -1_i8 当作 u8   = {}", neg as u8);
    println!("  i8::MIN         = {},二进制 {:08b}", i8::MIN, i8::MIN);

    println!("[步骤5] 溢出的四种显式处理(debug / release 行为一致)");
    // black_box 让编译器“看不穿”这个值,否则它会在编译期发现溢出直接报错
    let small: u8 = black_box(250);
    let one_more: u8 = black_box(10);
    println!("  250_u8 + 10 的几种结果:");
    println!("    wrapping_add    = {}", small.wrapping_add(one_more)); // 回绕:260-256=4
    println!("    checked_add     = {:?}", small.checked_add(one_more)); // None 表示溢出
    println!("    saturating_add  = {}", small.saturating_add(one_more)); // 卡在 255
    println!(
        "    overflowing_add = {:?}",
        small.overflowing_add(one_more)
    ); // (4, true)
    println!(
        "  250_u8 + 5(没溢出)的 checked_add = {:?}",
        small.checked_add(5)
    );
    let minus: i8 = black_box(i8::MIN);
    println!(
        "  i8::MIN.wrapping_abs()   = {}(绝对值也会溢出!)",
        minus.wrapping_abs()
    );
    println!("  i8::MIN.checked_abs()    = {:?}", minus.checked_abs());
    println!("  i8::MIN.checked_neg()    = {:?}", minus.checked_neg());
    println!(
        "  0_u8.checked_sub(1)      = {:?}",
        black_box(0_u8).checked_sub(1)
    );
    println!(
        "  0_u8.saturating_sub(1)   = {}",
        black_box(0_u8).saturating_sub(1)
    );
    println!(
        "  7_i32.checked_div(0)     = {:?}(除零不 panic,而是 None)",
        black_box(7_i32).checked_div(0)
    );

    println!("[步骤6] 常用整数方法");
    println!("  (-7_i32).abs()           = {}", (-7_i32).abs());
    println!("  (-7_i32).signum()        = {}", (-7_i32).signum());
    println!("  7_i32.pow(3)             = {}", 7_i32.pow(3));
    println!(
        "  10_u32.abs_diff(15)      = {}(无符号数相减不用担心下溢)",
        10_u32.abs_diff(15)
    );
    println!("  -7 / 2                   = {}(整数除法向 0 取整)", -7 / 2);
    println!("  -7 % 2                   = {}(余数符号跟被除数)", -7 % 2);
    println!(
        "  (-7_i32).rem_euclid(2)   = {}(数学意义的非负余数)",
        (-7_i32).rem_euclid(2)
    );
    println!("  (-7_i32).div_euclid(2)   = {}", (-7_i32).div_euclid(2));
    println!("  0b1011_u8.count_ones()   = {}", 0b1011_u8.count_ones());
    println!("  1_u32.leading_zeros()    = {}", 1_u32.leading_zeros());
    println!("  8_u32.trailing_zeros()   = {}", 8_u32.trailing_zeros());
    println!("  1_u32 << 4               = {}", 1_u32 << 4);
    println!("  0xF0_u8 >> 4             = {}", 0xF0_u8 >> 4);
    println!(
        "  !0b0000_1111_u8          = {:08b}(按位取反用 !,不是 ~)",
        !0b0000_1111_u8
    );
    println!("  12_u32 & 10 | 1 ^ 3      = {}", 12_u32 & 10 | 1 ^ 3);
    println!("  100_u32.isqrt()          = {}", 100_u32.isqrt());
    println!("  1000_u32.ilog10()        = {}", 1000_u32.ilog10());
    println!(
        "  u32::from_str_radix(\"ff\", 16) = {:?}",
        u32::from_str_radix("ff", 16)
    );
    println!(
        "  258_u16.to_be_bytes()    = {:?}(大端字节序)",
        258_u16.to_be_bytes()
    );
    println!(
        "  258_u16.to_le_bytes()    = {:?}(小端字节序)",
        258_u16.to_le_bytes()
    );
    println!(
        "  u16::from_be_bytes([1,2])= {}",
        u16::from_be_bytes([1, 2])
    );
    println!("  5_i32.clamp(0, 3)        = {}", 5_i32.clamp(0, 3));
    let three = 3_i32;
    println!(
        "  3_i32.min(9) / max(9)    = {} / {}",
        three.min(9),
        three.max(9)
    );
    println!("  17_u32.is_power_of_two() = {}", 17_u32.is_power_of_two());
    println!(
        "  17_u32.next_power_of_two() = {}",
        17_u32.next_power_of_two()
    );
    println!(
        "  10_u32.div_ceil(3)       = {}(向上取整除法)",
        10_u32.div_ceil(3)
    );

    println!("[步骤7] usize / isize 的位数取决于平台");
    println!("  usize::BITS = {}(这台机器)", usize::BITS);
    println!(
        "  数组下标、len() 的类型都是 usize:vec![1,2,3].len() 的类型是 {}",
        std::any::type_name_of_val(&vec![1, 2, 3].len())
    );

    println!("[步骤8] 裸 `+` 的溢出:debug 里 panic,release 里回绕");
    let big: u8 = black_box(255);
    if overflow_flag {
        println!("  即将计算 255_u8 + 1 ……");
        let result = big + 1; // debug: panic: attempt to add with overflow;release: 0
        println!("  结果 = {result}(如果你在 release 下看到这行,说明默默回绕成了 0)");
    } else {
        println!("  这一步默认跳过。加 `-- --overflow` 运行,debug 下会 panic,release 下得到 0。");
        println!(
            "  当前构建是 {}",
            if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            }
        );
    }
}
