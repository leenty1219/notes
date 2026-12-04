//! # c03_floats:浮点数、NaN、精度陷阱、数值运算
//!
//! 运行:`cargo run -p lab --bin c03_floats`
//!
//! 对应文档:docs/ch03-common-concepts.md(浮点类型 / 数值运算)
//!
//! ## 观察什么
//! - `0.1 + 0.2 != 0.3`:这不是 Rust 的问题,是 IEEE-754 二进制表示的问题(JS、Python、Swift 同样如此)。
//! - `NaN != NaN`,所以 `f64` 没有实现 `Eq` 和 `Ord`,不能直接放进 `HashMap` 的 key,也不能直接 `sort()`。
//! - 浮点除以 0 **不会 panic**,得到 `inf` 或 `NaN`;整数除以 0 才 panic。
//! - 排序浮点数用 `sort_by(|a, b| a.total_cmp(b))`。
//!
//! ## 试着改改
//! 1. 把 `let mut v = vec![3.5, 1.0, 2.25]; v.sort();` 写进去。
//!    预期:`error[E0277]: the trait bound `{float}: Ord` is not satisfied`。
//! 2. 写 `let x: f32 = 2.0; let y: f64 = 3.0; x + y`。预期:`error[E0308]: mismatched types`(expected `f32`, found `f64`),同时伴随 `E0277: cannot add `f64` to `f32``。
//! 3. 写 `let n = 5; let r = n / 2.0;`。预期:`error[E0277]: cannot divide `{integer}` by `{float}``。
//!    (整数和浮点不会自动混算,必须 `n as f64 / 2.0`。)
//! 4. 把 [步骤3] 的 `f64::NAN == f64::NAN` 改成 `f64::NAN.is_nan()`,理解为什么要有 is_nan。
//! 5. 把 1e16 加 1 后和 1e16 比较,看看大数吃小数。

fn main() {
    println!("[步骤1] f32 与 f64:默认是 f64");
    let x = 2.0; // f64
    let y: f32 = 3.0; // f32
    let z = 1.5_f32; // 后缀指定
    println!(
        "  x={x} (f64 {} 字节)  y={y} (f32 {} 字节)  z={z}",
        size_of_val(&x),
        size_of_val(&y)
    );
    println!("  1.0 / 3.0 (f64) = {}", 1.0_f64 / 3.0);
    println!("  1.0 / 3.0 (f32) = {}", 1.0_f32 / 3.0);
    println!(
        "  浮点字面量写法:1e3 = {}, 2.5e-3 = {}, 1_000.5 = {}",
        1e3, 2.5e-3, 1_000.5
    );

    println!("[步骤2] 经典精度问题");
    println!("  0.1 + 0.2        = {}", 0.1 + 0.2);
    println!("  0.1 + 0.2 == 0.3 ? {}", 0.1 + 0.2 == 0.3);
    let diff = ((0.1_f64 + 0.2) - 0.3).abs();
    println!("  差值             = {diff:e}");
    println!(
        "  差值 < EPSILON ? {}(f64::EPSILON = {:e})",
        diff < f64::EPSILON,
        f64::EPSILON
    );
    println!("  正确做法:比较时给一个容差,而不是用 ==");
    // 大数吃小数
    let big = 1e16_f64;
    println!(
        "  1e16 + 1.0 == 1e16 ? {}(f64 只有约 15~17 位有效数字)",
        big + 1.0 == big
    );
    // f32 更惨
    println!(
        "  16_777_216_f32 + 1.0 = {}(f32 的整数精度只到 2^24)",
        16_777_216_f32 + 1.0
    );

    println!("[步骤3] 特殊值:inf、-inf、NaN");
    // black_box 让编译器看不出分母是 0.0,否则 clippy 会对“常量 0.0/0.0”报 lint
    let zero = std::hint::black_box(0.0_f64);
    let zero2 = std::hint::black_box(0.0_f64);
    let inf = 1.0_f64 / zero;
    let ninf = -1.0_f64 / zero;
    let nan = zero / zero2;
    let nan_copy = nan;
    println!("  1.0/0.0  = {inf}");
    println!("  -1.0/0.0 = {ninf}");
    println!("  0.0/0.0  = {nan}");
    println!(
        "  nan == nan ? {}  (NaN 不等于任何东西,包括自己)",
        nan == nan_copy
    );
    println!(
        "  nan.is_nan() = {}, inf.is_infinite() = {}, 1.0.is_finite() = {}",
        nan.is_nan(),
        inf.is_infinite(),
        1.0_f64.is_finite()
    );
    println!(
        "  NaN 的传染性:nan + 1.0 = {}, nan.max(1.0) = {}(max 会忽略 NaN)",
        nan + 1.0,
        nan.max(1.0)
    );
    println!(
        "  0.0 == -0.0 ? {};但 1/0.0 = {},1/-0.0 = {}",
        0.0_f64 == -0.0,
        1.0 / 0.0_f64,
        1.0 / -0.0_f64
    );
    println!(
        "  (-1.0_f64).sqrt() = {}(负数开方得 NaN,不会 panic)",
        (-1.0_f64).sqrt()
    );

    println!("[步骤4] 整数除以 0 会 panic,浮点不会;checked_div 是安全写法");
    let zero = std::hint::black_box(0_i32);
    println!("  10_i32.checked_div(0) = {:?}", 10_i32.checked_div(zero));
    // println!("{}", 10 / zero); // 取消注释:运行期 panic: attempt to divide by zero

    println!("[步骤5] 数值运算:+ - * / %");
    println!("  5 + 10      = {}", 5 + 10);
    println!("  95.5 - 4.3  = {}", 95.5 - 4.3);
    println!("  4 * 30      = {}", 4 * 30);
    println!("  56.7 / 32.2 = {}", 56.7 / 32.2);
    println!("  -5 / 3      = {}(整数除法向 0 截断)", -5 / 3);
    println!("  -5 % 3      = {}(余数符号和被除数一致)", -5 % 3);
    println!("  5.5 % 2.0   = {}(浮点也能取余)", 5.5 % 2.0);
    println!("  (-5_i32).rem_euclid(3) = {}", (-5_i32).rem_euclid(3));
    println!(
        "  整数除法 vs 浮点除法:7/2 = {},7.0/2.0 = {}",
        7 / 2,
        7.0 / 2.0
    );

    println!("[步骤6] 常用浮点方法");
    let v = 2.7_f64;
    println!(
        "  {v}.floor() = {}  ceil() = {}  round() = {}  trunc() = {}  fract() = {:.1}",
        v.floor(),
        v.ceil(),
        v.round(),
        v.trunc(),
        v.fract()
    );
    println!(
        "  (-2.5).round() = {}(四舍五入,远离 0)  (2.5).round_ties_even() = {}(银行家舍入)",
        (-2.5_f64).round(),
        2.5_f64.round_ties_even()
    );
    println!(
        "  2.0.powi(10) = {}  2.0.powf(0.5) = {:.6}  16.0.sqrt() = {}",
        2.0_f64.powi(10),
        2.0_f64.powf(0.5),
        16.0_f64.sqrt()
    );
    println!(
        "  (-3.5).abs() = {}  3.5.signum() = {}  (-3.5).copysign(1.0) = {}",
        (-3.5_f64).abs(),
        3.5_f64.signum(),
        (-3.5_f64).copysign(1.0)
    );
    println!("  std::f64::consts::PI = {}", std::f64::consts::PI);
    println!("  90° 的正弦 = {:.4}", (90.0_f64).to_radians().sin());
    println!(
        "  7.5.clamp(0.0, 5.0) = {}  1.0.min(f64::NAN) = {}",
        7.5_f64.clamp(0.0, 5.0),
        1.0_f64.min(f64::NAN)
    );
    println!(
        "  3.0.hypot(4.0) = {}  ln(e) = {}  100.0.log10() = {}",
        3.0_f64.hypot(4.0),
        std::f64::consts::E.ln(),
        100.0_f64.log10()
    );
    println!(
        "  mul_add:2.0.mul_add(3.0, 1.0) = {}(2*3+1,只舍入一次)",
        2.0_f64.mul_add(3.0, 1.0)
    );

    println!("[步骤7] 位级别:f64 就是 64 个比特");
    println!("  1.0_f64.to_bits() = {:#018x}", 1.0_f64.to_bits());
    println!(
        "  f64::MAX = {:e}  f64::MIN_POSITIVE = {:e}",
        f64::MAX,
        f64::MIN_POSITIVE
    );
    println!(
        "  f32::MAX = {:e}  f32::EPSILON = {:e}",
        f32::MAX,
        f32::EPSILON
    );

    println!("[步骤8] 排序与比较:partial_cmp / total_cmp");
    let mut data = vec![3.5, f64::NAN, 1.0, -2.0, 2.25];
    println!(
        "  1.0.partial_cmp(&NaN) = {:?}(可能比不出来,所以是 Option)",
        1.0_f64.partial_cmp(&f64::NAN)
    );
    data.sort_by(|a, b| a.total_cmp(b)); // total_cmp:给出一个全序,NaN 排在最后
    println!("  total_cmp 排序后 = {data:?}");
    let clean = [3.5, 1.0, 2.25];
    let max = clean.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let min = clean.iter().copied().reduce(f64::min).unwrap();
    println!("  fold(f64::max) 求最大 = {max};reduce(f64::min) 求最小 = {min}");

    println!("[步骤9] 金额不要用 f64!整数分更安全");
    let price_cents: i64 = 1999; // 19.99 元
    let qty = 3;
    let total = price_cents * qty;
    println!(
        "  总价 = {}.{:02} 元(用“分”做整数,不会有误差)",
        total / 100,
        total % 100
    );
    let sum_f = (0..10).fold(0.0_f64, |acc, _| acc + 0.1);
    println!("  0.1 加 10 次 = {sum_f}(不等于 1.0)");
}
