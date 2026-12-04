//! # s22_num_types：整数/浮点方法、溢出四件套、as 转换、NonZero、Wrapping/Saturating、字节序
//!
//! 运行：`cargo run -p lab --bin s22_num_types`
//! 观察：
//!   - checked_ / wrapping_ / saturating_ / overflowing_ 四种溢出策略对同一输入的不同结果。
//!   - `as` 转换：整数截断、符号扩展、浮点→整数饱和（NaN → 0）。
//!   - 位运算方法、`isqrt/ilog/div_ceil/rem_euclid`、`from_str_radix`、字节序转换。
//!   - 浮点：舍入家族、NaN/Inf、`total_cmp`、`EPSILON` 比较；`f32` 精度损失。
//!   - `NonZeroU32` 的 niche；`Wrapping<T>` / `Saturating<T>`；`IntErrorKind`。
//!
//! 试着改改：
//! 1. 在第 2 节附近写 `let big: u8 = std::hint::black_box(255); let _ = big + 1;`（不用 wrapping）：debug 下 panic `attempt to add with overflow`；
//!    `cargo run --release` 则静默回绕为 0。编译期能看出来的常量溢出直接报错（deny 级 lint `arithmetic_overflow`）。
//! 2. 把 `let x: u8 = 256;`：编译错误（deny 级 lint `overflowing_literals`）。
//! 3. 把 `NonZeroU32::new(0)` 的结果 `.unwrap()`：panic；换成 `NonZeroU32::MIN` 或常量 `const { NonZero::new(5).unwrap() }`。
//! 4. 试 `1 / 0`（整数）：编译期 deny lint `unconditional_panic`；用变量除零则运行期 panic。`1.0 / 0.0` 是 inf，不 panic。
//! 5. 试 `let a: i32 = 5; let b: i64 = a;`：E0308；Rust 没有隐式整数拓宽，要写 `i64::from(a)`。

use std::num::{IntErrorKind, NonZero, NonZeroU32, Saturating, Wrapping};

// 这个演示故意写出一堆「clippy 认为可疑」的写法，以展示真实语义：
// cast_nan_to_int（NaN as i32）、char_lit_as_u8（'é' as u8）、zero_divided_by_zero 与 eq_op（0.0/0.0 得 NaN）。
#[allow(
    clippy::cast_nan_to_int,
    clippy::char_lit_as_u8,
    clippy::zero_divided_by_zero,
    clippy::eq_op
)]
fn main() {
    println!("== 1. 范围常量 ==");
    println!(
        "i8: {}..={}，u8::MAX = {}，i32::BITS = {}，u64::MAX = {}",
        i8::MIN,
        i8::MAX,
        u8::MAX,
        i32::BITS,
        u64::MAX
    );
    println!("i128::MAX = {}", i128::MAX);
    println!(
        "f64: MAX = {:e}, MIN_POSITIVE = {:e}, EPSILON = {:e}",
        f64::MAX,
        f64::MIN_POSITIVE,
        f64::EPSILON
    );

    println!("\n== 2. 溢出四件套：200u8 + 100 ==");
    let (a, b) = (200u8, 100u8);
    println!(
        "checked_add    = {:?}   → None 表示溢出，由你决定怎么办",
        a.checked_add(b)
    );
    println!(
        "wrapping_add   = {}      → 回绕（mod 256）",
        a.wrapping_add(b)
    );
    println!("saturating_add = {}    → 卡在 MAX", a.saturating_add(b));
    println!(
        "overflowing_add= {:?} → (回绕值, 是否溢出)",
        a.overflowing_add(b)
    );
    println!(
        "-128i8: abs() 会溢出 → checked_abs = {:?}, wrapping_abs = {}, unsigned_abs = {}",
        i8::MIN.checked_abs(),
        i8::MIN.wrapping_abs(),
        i8::MIN.unsigned_abs()
    );
    println!(
        "i8::MIN.checked_neg() = {:?}；i32::MIN.checked_div(-1) = {:?}",
        i8::MIN.checked_neg(),
        i32::MIN.checked_div(-1)
    );
    println!(
        "5u8.checked_sub(6) = {:?}；5u8.saturating_sub(6) = {}；5u8.abs_diff(9) = {}",
        5u8.checked_sub(6),
        5u8.saturating_sub(6),
        5u8.abs_diff(9)
    );
    println!(
        "checked_pow：2u32.checked_pow(31) = {:?}，2u32.checked_pow(32) = {:?}",
        2u32.checked_pow(31),
        2u32.checked_pow(32)
    );
    println!(
        "checked_mul 链：{:?}",
        1000u32
            .checked_mul(1000)
            .and_then(|x| x.checked_mul(10_000))
    );
    println!(
        "checked_add_signed：5u32.checked_add_signed(-6) = {:?}，5u32.saturating_add_signed(-6) = {}",
        5u32.checked_add_signed(-6),
        5u32.saturating_add_signed(-6)
    );
    println!(
        "checked_shl(33) = {:?}，wrapping_shl(33) = {}",
        1u32.checked_shl(33),
        1u32.wrapping_shl(33)
    );

    println!("\n== 3. 除法家族与取余 ==");
    println!(
        "-7 / 2 = {}（向零截断）；-7 % 2 = {}（符号随被除数）",
        -7 / 2,
        -7 % 2
    );
    println!(
        "div_euclid = {}；rem_euclid = {}（余数永远非负，做环形下标用它）",
        (-7i32).div_euclid(2),
        (-7i32).rem_euclid(2)
    );
    println!(
        "(-1).rem_euclid(5) = {}；数组环形：(i - 1).rem_euclid(len)",
        (-1i32).rem_euclid(5)
    );
    println!(
        "7u32.div_ceil(2) = {}；向上取整到 8 的倍数：10u32.next_multiple_of(8) = {}",
        7u32.div_ceil(2),
        10u32.next_multiple_of(8)
    );
    println!(
        "isqrt(99) = {}；ilog2(1024) = {}；ilog10(999) = {}；ilog(81, 3) = {}",
        99u32.isqrt(),
        1024u32.ilog2(),
        999u32.ilog10(),
        81u32.ilog(3)
    );
    println!(
        "2i32.pow(10) = {}；(-3i32).signum() = {}；10u32.is_power_of_two() = {}；10u32.next_power_of_two() = {}",
        2i32.pow(10),
        (-3i32).signum(),
        10u32.is_power_of_two(),
        10u32.next_power_of_two()
    );
    println!(
        "midpoint(10, 20) = {}；u8 midpoint(250, 252) = {}（不会中途溢出）",
        10u32.midpoint(20),
        250u8.midpoint(252)
    );

    println!("\n== 4. 位操作 ==");
    let x = 0b0010_1100u8;
    println!(
        "x = {x:#010b}；count_ones = {}；count_zeros = {}；leading_zeros = {}；trailing_zeros = {}",
        x.count_ones(),
        x.count_zeros(),
        x.leading_zeros(),
        x.trailing_zeros()
    );
    println!(
        "rotate_left(3) = {:#010b}；swap_bytes(0x1234u16) = {:#x}；reverse_bits = {:#010b}",
        x.rotate_left(3),
        0x1234u16.swap_bytes(),
        x.reverse_bits()
    );
    println!(
        "取最低位 1：x & x.wrapping_neg() = {:#b}；清最低位：x & (x - 1) = {:#b}",
        x & x.wrapping_neg(),
        x & (x - 1)
    );
    println!(
        "-1i32 as u32 = {:#x}；1u32 << 31 = {}；(-8i32) >> 1 = {}（算术右移）；(0x80000000u32) >> 1 = {:#x}（逻辑右移）",
        -1i32 as u32,
        1u32 << 31,
        (-8i32) >> 1,
        0x8000_0000u32 >> 1
    );

    println!("\n== 5. as 转换：规则要背 ==");
    println!("300i32 as u8 = {}（截断低 8 位）", 300i32 as u8);
    println!(
        "-1i32 as u8 = {}；-1i8 as u32 = {}（符号扩展！）；255u8 as i8 = {}",
        -1i32 as u8, -1i8 as u32, 255u8 as i8
    );
    println!(
        "3.99f64 as i32 = {}；-3.99f64 as i32 = {}（向零截断，不是 floor）",
        3.99f64 as i32, -3.99f64 as i32
    );
    println!(
        "1e10f64 as i32 = {}（饱和到 MAX）；-1e10 as i32 = {}；NaN as i32 = {}",
        1e10f64 as i32,
        -1e10f64 as i32,
        f64::NAN as i32
    );
    println!(
        "-5.0f64 as u32 = {}（负数饱和到 0）；u64::MAX as f32 = {}",
        -5.0f64 as u32,
        u64::MAX as f32
    );
    println!(
        "16777217i32 as f32 = {}（f32 只有 24 位尾数，精度丢失）",
        16_777_217i32 as f32
    );
    println!(
        "'A' as u8 = {}；65u8 as char = {}；char::from_u32(0x1F980) = {:?}；'é' as u8 = {}（截断！）",
        'A' as u8,
        65u8 as char,
        char::from_u32(0x1F980),
        'é' as u8
    );
    println!(
        "true as i32 = {}；false as u8 = {}",
        true as i32, false as u8
    );
    println!(
        "无损转换用 From，可能失败用 TryFrom：i64::from(7i32) = {}，u8::try_from(300i32).is_err() = {}",
        i64::from(7i32),
        u8::try_from(300i32).is_err()
    );
    println!(
        "usize ↔ u64 在 64 位上 as 无损，但标准不保证 → 用 try_from：{:?}",
        u32::try_from(usize::MAX).is_err()
    );

    println!("\n== 6. 解析：from_str_radix / parse / ParseIntError ==");
    println!(
        "from_str_radix(\"ff\", 16) = {:?}；(\"-101\", 2) = {:?}；(\"zz\", 36) = {:?}",
        i32::from_str_radix("ff", 16),
        i32::from_str_radix("-101", 2),
        u32::from_str_radix("zz", 36)
    );
    for s in ["42", "-1", "", "12a", "999999999999", " 5", "+7"] {
        match s.parse::<u8>() {
            Ok(v) => println!("  u8 parse {s:?} = Ok({v})"),
            Err(e) => {
                let kind = match e.kind() {
                    IntErrorKind::Empty => "Empty",
                    IntErrorKind::InvalidDigit => "InvalidDigit",
                    IntErrorKind::PosOverflow => "PosOverflow",
                    IntErrorKind::NegOverflow => "NegOverflow",
                    IntErrorKind::Zero => "Zero",
                    _ => "其他（#[non_exhaustive]）",
                };
                println!("  u8 parse {s:?} = Err({kind})：{e}");
            }
        }
    }
    println!(
        "f64 parse：{:?} {:?} {:?} {:?} {:?}",
        "3.14".parse::<f64>(),
        "1e3".parse::<f64>(),
        "inf".parse::<f64>(),
        "NaN".parse::<f64>(),
        ".5".parse::<f64>()
    );
    println!(
        "bool parse：{:?} {:?}；char parse：{:?}",
        "true".parse::<bool>(),
        "True".parse::<bool>().is_err(),
        "x".parse::<char>()
    );
    println!(
        "输出进制：{:b} {:o} {:x} {:X} {:#x} {:#010b} {:e}",
        10, 64, 255, 255, 255, 5, 1234.5
    );

    println!("\n== 7. 字节序 ==");
    let n = 0x1234_5678u32;
    println!(
        "to_be_bytes = {:02x?}；to_le_bytes = {:02x?}；to_ne_bytes（本机）= {:02x?}",
        n.to_be_bytes(),
        n.to_le_bytes(),
        n.to_ne_bytes()
    );
    println!(
        "from_be_bytes([0,0,1,0]) = {}；from_le_bytes([0,1,0,0]) = {}",
        u32::from_be_bytes([0, 0, 1, 0]),
        u32::from_le_bytes([0, 1, 0, 0])
    );
    let buf = [0xDE, 0xAD, 0xBE, 0xEF, 0x01];
    println!(
        "从切片取：u32::from_be_bytes(buf[..4].try_into().unwrap()) = {:#x}",
        u32::from_be_bytes(buf[..4].try_into().unwrap())
    );
    println!(
        "f32 位：1.0f32.to_bits() = {:#x}；f32::from_bits(0x40490fdb) = {}",
        1.0f32.to_bits(),
        f32::from_bits(0x4049_0fdb)
    );
    println!(
        "本机字节序：{}",
        if cfg!(target_endian = "little") {
            "小端"
        } else {
            "大端"
        }
    );

    println!("\n== 8. 浮点方法 ==");
    let v = -2.5f64;
    println!(
        "floor = {}；ceil = {}；round = {}（半数远离 0）；round_ties_even = {}；trunc = {}；fract = {}",
        v.floor(),
        v.ceil(),
        v.round(),
        v.round_ties_even(),
        v.trunc(),
        v.fract()
    );
    println!(
        "abs = {}；signum = {}；copysign(3, -0.0) = {}；3.0f64.copysign(-1.0) = {}",
        v.abs(),
        v.signum(),
        3.0f64.copysign(-0.0),
        3.0f64.copysign(-1.0)
    );
    println!(
        "sqrt(2) = {}；powi(3) = {}；powf(0.5) = {}；cbrt(27) = {}；hypot(3,4) = {}",
        2f64.sqrt(),
        2f64.powi(3),
        2f64.powf(0.5),
        27f64.cbrt(),
        3f64.hypot(4.0)
    );
    println!(
        "exp(1) = {}；ln(E) = {}；log10(1000) = {}；log2(8) = {}；log(8, 2) = {}",
        1f64.exp(),
        std::f64::consts::E.ln(),
        1000f64.log10(),
        8f64.log2(),
        8f64.log(2.0)
    );
    println!(
        "sin(π/2) = {}；cos(π) = {}；atan2(1,1) = {}；to_degrees = {}；180°.to_radians = {}",
        (std::f64::consts::PI / 2.0).sin(),
        std::f64::consts::PI.cos(),
        1f64.atan2(1.0),
        std::f64::consts::PI.to_degrees(),
        180f64.to_radians()
    );
    println!(
        "sin(π) = {:e}（不是 0！浮点误差）",
        std::f64::consts::PI.sin()
    );
    println!(
        "mul_add(2,3,4) = {}（一次舍入的 a*b+c）；rem_euclid(-7.5, 2) = {}；clamp = {}",
        2f64.mul_add(3.0, 4.0),
        (-7.5f64).rem_euclid(2.0),
        9.0f64.clamp(0.0, 1.0)
    );
    println!(
        "min/max 忽略 NaN：{} {}；NaN.max(NaN) is_nan = {}",
        1f64.min(f64::NAN),
        f64::NAN.max(2.0),
        f64::NAN.max(f64::NAN).is_nan()
    );
    println!(
        "0.1 + 0.2 = {}；== 0.3 ? {}；近似相等 ? {}",
        0.1 + 0.2,
        0.1 + 0.2 == 0.3,
        ((0.1f64 + 0.2) - 0.3).abs() < f64::EPSILON
    );
    println!(
        "1/0.0 = {}；-1/0.0 = {}；0/0.0 = {}（is_nan = {}）；is_finite = {}；is_infinite = {}",
        1.0 / 0.0f64,
        -1.0 / 0.0f64,
        0.0 / 0.0f64,
        (0.0 / 0.0f64).is_nan(),
        1f64.is_finite(),
        f64::INFINITY.is_infinite()
    );
    println!(
        "f32 精度：0.1f32 + 0.2f32 = {}；0.1f32 as f64 = {}",
        0.1f32 + 0.2f32,
        0.1f32 as f64
    );
    println!(
        "整数→浮点 `as`；浮点打印：1.0 = {}；{{:?}} 保留 .0 = {:?}；{{:.2}} = {:.2}；1e21 = {}；1e-7 = {}",
        1.0, 1.0, 1.2345, 1e21, 1e-7
    );
    println!(
        "is_sign_negative(-0.0) = {}；-0.0 == 0.0 = {}；total_cmp = {:?}",
        (-0.0f64).is_sign_negative(),
        -0.0f64 == 0.0,
        (-0.0f64).total_cmp(&0.0)
    );
    println!(
        "consts：PI = {}；TAU = {}；SQRT_2 = {}；LN_2 = {}",
        std::f64::consts::PI,
        std::f64::consts::TAU,
        std::f64::consts::SQRT_2,
        std::f64::consts::LN_2
    );

    println!("\n== 9. NonZero 与 niche ==");
    let nz = NonZeroU32::new(5).unwrap();
    println!(
        "NonZeroU32::new(0) = {:?}；new(5) = {:?}；get() = {}",
        NonZeroU32::new(0),
        nz,
        nz.get()
    );
    println!(
        "size_of::<u32>() = {}；Option<u32> = {}；Option<NonZeroU32> = {}（None 借用了「0」这个位模式）",
        size_of::<u32>(),
        size_of::<Option<u32>>(),
        size_of::<Option<NonZeroU32>>()
    );
    let nz2: NonZero<u8> = NonZero::new(255).unwrap();
    println!(
        "泛型 NonZero<u8> = {nz2}；checked_add(1) = {:?}；saturating_add(1) = {}",
        nz2.checked_add(1),
        nz2.saturating_add(1)
    );
    println!(
        "leading_zeros 等方法也有；NonZeroU32::MIN = {}，MAX = {}",
        NonZeroU32::MIN,
        NonZeroU32::MAX
    );

    println!("\n== 10. Wrapping<T> / Saturating<T>：让所有 + - * 都用某种溢出策略 ==");
    let mut w = Wrapping(250u8);
    w += 10; // 回绕为 4
    w *= Wrapping(3);
    println!("Wrapping: {w}，.0 = {}", w.0);
    let mut s = Saturating(250u8);
    s += 10;
    println!("Saturating: {s}");
    // 经典用途：哈希/校验和，如 FNV-1a
    let fnv = b"rust"
        .iter()
        .fold(Wrapping(0xcbf2_9ce4_8422_2325u64), |h, &b| {
            (h ^ Wrapping(b as u64)) * Wrapping(0x0000_0100_0000_01b3)
        });
    println!("FNV-1a(\"rust\") = {:#018x}", fnv.0);

    println!("\n== 11. 字符与 bool 的数字相关方法 ==");
    println!(
        "'7'.is_ascii_digit() = {}；'7'.to_digit(10) = {:?}；'f'.to_digit(16) = {:?}；char::from_digit(11, 16) = {:?}",
        '7'.is_ascii_digit(),
        '7'.to_digit(10),
        'f'.to_digit(16),
        char::from_digit(11, 16)
    );
    println!(
        "b'a'.is_ascii_alphabetic() = {}；b'a'.to_ascii_uppercase() = {}；b'\\n'.is_ascii_whitespace() = {}；b'x'.is_ascii_hexdigit() = {}",
        b'a'.is_ascii_alphabetic(),
        b'a'.to_ascii_uppercase(),
        b'\n'.is_ascii_whitespace(),
        b'x'.is_ascii_hexdigit()
    );
    println!(
        "(5 > 3).then_some(\"yes\") = {:?}；(5 < 3).then(|| \"lazy\") = {:?}",
        (5 > 3).then_some("yes"),
        (5 < 3).then(|| String::from("lazy"))
    );
    println!(
        "true & false = {}；true ^ true = {}；!true = {}；bool::default() = {}",
        true & false,
        true ^ true,
        !true,
        bool::default()
    );
    println!(
        "单元类型：size_of::<()>() = {}；let u = (); println!(\"{{u:?}}\") = {:?}",
        size_of::<()>(),
        ()
    );
    println!(
        "Ordering/char 排序：'a' < 'b' = {}；'Z' < 'a' = {}",
        'a' < 'b',
        'Z' < 'a'
    );
}
