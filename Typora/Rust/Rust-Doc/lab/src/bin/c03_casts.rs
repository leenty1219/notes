//! # c03_casts:类型转换——as、From、TryFrom、parse
//!
//! 运行:`cargo run -p lab --bin c03_casts`
//!
//! 对应文档:docs/ch03-common-concepts.md(类型转换一节)
//!
//! ## 观察什么
//! - `as` 是“我知道自己在做什么”的强转:整数截断、符号重新解释、浮点转整数饱和(NaN→0),
//!   它**从不报错**,所以最容易埋 bug。
//! - `From`/`Into` 只做“绝不丢信息”的转换(u8→u32、i32→i64、char→u32);
//! - `TryFrom`/`try_into` 做“可能失败”的转换,返回 `Result`;
//! - `parse::<T>()` 是字符串→数字,返回 `Result`。
//! - 经验:能用 `From` 就用 `From`,可能丢信息就用 `try_from`,`as` 只留给明确想要截断/位重解释的场合。
//!
//! ## 试着改改
//! 1. 写 `let a: u8 = 5; let b: u32 = a;`。预期:`error[E0308]: mismatched types`(没有隐式转换)。
//! 2. 写 `let big: i64 = 5; let small: i32 = i32::from(big);`。
//!    预期:`error[E0277]: the trait bound `i32: From<i64>` is not satisfied`——i64→i32 可能丢信息,所以没有 From。
//! 3. 写 `let c: char = 66_u32 as char;`。预期:`error[E0604]: only `u8` can be cast as `char`, not `u32``。
//! 4. 写 `let n = "5" as i32;`。预期:`error[E0606]: casting `&'static str` as `i32` is invalid`。字符串转数字请用 `parse`。
//! 5. 把 [步骤6] 中的 `u8::try_from(300_i32)` 换成 `300_i32 as u8`,体会静默截断(得到 44)。

fn main() {
    println!("[步骤1] as:整数 -> 整数");
    println!(
        "  300_i32 as u8   = {}(截断低 8 位:300 = 256 + 44)",
        std::hint::black_box(300_i32) as u8
    );
    println!(
        "  -1_i32 as u8    = {}(补码全 1)",
        std::hint::black_box(-1_i32) as u8
    );
    println!(
        "  255_u8 as i8    = {}(同样的 8 位,换个解释)",
        std::hint::black_box(255_u8) as i8
    );
    println!(
        "  -1_i32 as u32   = {}",
        std::hint::black_box(-1_i32) as u32
    );
    println!(
        "  -1_i8 as i32    = {}(小转大:符号扩展)",
        std::hint::black_box(-1_i8) as i32
    );
    println!(
        "  255_u8 as i32   = {}(无符号小转大:零扩展)",
        std::hint::black_box(255_u8) as i32
    );
    println!(
        "  u64::MAX as u32 = {}",
        std::hint::black_box(u64::MAX) as u32
    );

    println!("[步骤2] as:浮点 -> 整数(饱和,NaN 变 0,小数部分直接丢)");
    println!(
        "  3.99_f64 as i32    = {}(向 0 截断,不是四舍五入)",
        std::hint::black_box(3.99_f64) as i32
    );
    println!(
        "  -3.99_f64 as i32   = {}",
        std::hint::black_box(-3.99_f64) as i32
    );
    println!(
        "  300.0_f64 as u8    = {}(饱和到 255)",
        std::hint::black_box(300.0_f64) as u8
    );
    println!(
        "  -5.0_f64 as u8     = {}(饱和到 0)",
        std::hint::black_box(-5.0_f64) as u8
    );
    println!(
        "  NaN as i32         = {}(NaN -> 0)",
        std::hint::black_box(f64::NAN) as i32
    );
    println!(
        "  f64::INFINITY as i32 = {}",
        std::hint::black_box(f64::INFINITY) as i32
    );

    println!("[步骤3] as:整数 -> 浮点(可能丢精度)");
    println!(
        "  16_777_217_i32 as f32 = {}(f32 装不下 2^24+1)",
        std::hint::black_box(16_777_217_i32) as f32
    );
    println!(
        "  u64::MAX as f64       = {}",
        std::hint::black_box(u64::MAX) as f64
    );
    println!(
        "  0.1_f32 as f64        = {}(f32 的 0.1 本来就不精确)",
        std::hint::black_box(0.1_f32) as f64
    );

    println!("[步骤4] as:bool / char / u8");
    println!(
        "  true as i32  = {}   false as u8 = {}",
        true as i32, false as u8
    );
    let han = '中';
    println!(
        "  'A' as u32   = {}   '中' as u32 = {}   '中' as u8 = {}(截断!)",
        'A' as u32, han as u32, han as u8
    );
    println!(
        "  65_u8 as char = {:?}(只有 u8 可以直接 as char)",
        65_u8 as char
    );
    println!("  char::from_u32(0x4E2D) = {:?}", char::from_u32(0x4E2D));
    println!(
        "  char::from_u32(0xD800) = {:?}(代理区不是合法的 char)",
        char::from_u32(0xD800)
    );
    println!(
        "  char::from_digit(7, 10) = {:?}  '7'.to_digit(10) = {:?}",
        char::from_digit(7, 10),
        '7'.to_digit(10)
    );

    println!("[步骤5] From / Into:只做不会丢信息的转换");
    let a: u8 = 200;
    let b: u32 = a.into(); // 目标类型由标注推断
    let c = i64::from(a); // 或者显式写 T::from(x)
    let d = f64::from(a);
    let e = u32::from('A'); // char -> u32 也有 From
    let f = u32::from(true);
    println!("  u8 200 -> u32 {b}, i64 {c}, f64 {d}, 'A' -> {e}, true -> {f}");
    println!("  f32 -> f64:{}(From<f32> for f64)", f64::from(1.5_f32));
    println!(
        "  i32 -> f64:{}(From<i32> for f64,因为 f64 能完整装下 i32)",
        f64::from(7_i32)
    );
    // 注意:i64 -> f64 没有 From(f64 的尾数只有 53 位)

    println!("[步骤6] TryFrom / try_into:可能失败 -> 返回 Result");
    println!("  u8::try_from(200_i32)  = {:?}", u8::try_from(200_i32));
    println!("  u8::try_from(300_i32)  = {:?}", u8::try_from(300_i32));
    println!("  u8::try_from(-1_i32)   = {:?}", u8::try_from(-1_i32));
    let r: Result<u8, _> = 300_i32.try_into(); // try_into 需要标注目标类型
    match r {
        Ok(v) => println!("  转换成功 {v}"),
        Err(e) => println!("  转换失败:{e}"), // 错误类型 TryFromIntError 实现了 Display
    }
    println!(
        "  usize::try_from(-1_i64) = {:?}",
        usize::try_from(-1_i64).is_err()
    );
    println!("  char::try_from(65_u32)  = {:?}", char::try_from(65_u32));
    println!("  u8::try_from('中')      = {:?}", u8::try_from('中'));
    println!("  u8::try_from('A')       = {:?}", u8::try_from('A'));
    // 数组/切片 <-> 数组
    let v = [1_u8, 2, 3, 4];
    let arr: [u8; 4] = v[..].try_into().expect("长度正好是 4");
    println!(
        "  切片 -> 定长数组:{arr:?}  -> u32(大端)= {}",
        u32::from_be_bytes(arr)
    );

    println!("[步骤7] 字符串 <-> 数字");
    println!("  \"42\".parse::<i32>()      = {:?}", "42".parse::<i32>());
    println!("  \"3.14\".parse::<f64>()    = {:?}", "3.14".parse::<f64>());
    println!("  \"abc\".parse::<f64>()     = {:?}", "abc".parse::<f64>());
    println!(
        "  \"true\".parse::<bool>()   = {:?}",
        "true".parse::<bool>()
    );
    println!("  \"x\".parse::<char>()      = {:?}", "x".parse::<char>());
    println!(
        "  \"xy\".parse::<char>()     = {:?}",
        "xy".parse::<char>().is_err()
    );
    println!("  \"1e3\".parse::<f64>()     = {:?}", "1e3".parse::<f64>());
    println!("  \"inf\".parse::<f64>()     = {:?}", "inf".parse::<f64>());
    println!(
        "  \"NaN\".parse::<f64>()     = {:?}",
        "NaN".parse::<f64>().map(|v| v.is_nan())
    );
    println!(
        "  42.to_string() = {:?}   3.5.to_string() = {:?}   format!(\"{{}}\", 'x') = {:?}",
        42.to_string(),
        3.5.to_string(),
        format!("{}", 'x')
    );
    // 用 turbofish 或类型标注都行
    let n: u16 = "65535".parse().unwrap();
    let m = "65536".parse::<u16>();
    println!("  \"65535\" -> u16 {n};\"65536\" -> {m:?}");

    println!("[步骤8] 自己写一个“安全的 as”:先 try_from,失败就用 saturating 兜底");
    for v in [10_i32, 255, 256, -3] {
        let clamped = u8::try_from(v).unwrap_or(if v < 0 { u8::MIN } else { u8::MAX });
        println!("  {v:>4} -> u8:{clamped}");
    }
}
