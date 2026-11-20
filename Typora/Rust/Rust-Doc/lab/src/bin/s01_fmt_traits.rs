//! s01 格式化 traits 与格式说明符(format spec)速查
//!
//! 运行: `cargo run -p lab --bin s01_fmt_traits`
//!
//! 观察输出:
//! - 同一个整数 255 经过 Display/Debug/LowerHex/UpperHex/Octal/Binary/LowerExp/UpperExp 后的 8 种面孔;
//! - 说明符迷你语言 `{:fill align sign # 0 width .precision type}` 每一段的作用;
//! - 自定义类型如何用 `f.pad` 支持 `{:>8}` 这类宽度/对齐, 以及不用 `f.pad` 时宽度被"吞掉"的现象;
//! - `Formatter` 的只读方法 width()/precision()/alternate()/fill()/align()/sign_plus() 看到的值。
//!
//! 试着改改:
//! 1. 把 `Name` 的 `impl Display` 里的 `f.pad(self.0)` 换成 `write!(f, "{}", self.0)`,
//!    再看 `{:>8}` 的输出: 宽度被忽略了(write! 到 f 时, 外层的宽度不会自动传递)。
//! 2. 在 `main` 里加一行 `println!("{:x}", 1.5f64);`, 编译器报 `E0277`:
//!    `the trait bound `f64: LowerHex` is not satisfied`(浮点没有十六进制格式)。
//! 3. 删掉 `impl fmt::Display for Point` 整块, 会得到 `E0277`:
//!    `Point` doesn't implement `std::fmt::Display`。
//! 4. 把 `let w = 7;` 改成 `let w: i32 = 7;`, `{:<w$}` 会报 `E0308`
//!    (expected `&usize`, found `&i32`): 宽度参数必须是 usize。
//! 5. 加一行 `println!("{:5.1$}", 2.99792, 2);`(输出 ` 3.00`)与 `println!("{:.*}", 2, 2.99792);`
//!    (输出 `3.00`), 体会 `.*` 一次吃两个参数而 `.N$` 只引用不消耗。

use std::fmt;

/// 只实现 Display, 且用 f.pad 支持宽度/对齐/精度(精度对字符串意味着"最多取前 N 个字符")。
struct Name(&'static str);

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.0)
    }
}

/// 反面教材: 直接 write!, 不理会调用方给的宽度。
struct Rude(&'static str);

impl fmt::Display for Rude {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

struct Point {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // 约定: `{:#}` 输出多行/详细形式; 精度作用于两个坐标(这里把它当作"保留小数位"的演示)。
        if f.alternate() {
            write!(f, "Point(\n  x = {},\n  y = {},\n)", self.x, self.y)
        } else {
            write!(f, "({}, {})", self.x, self.y)
        }
    }
}

/// 手写 LowerHex/Binary: 让自己的类型支持 `{:x}` `{:#x}` `{:08b}`。
/// 技巧: 直接把格式化委托给内部整数, 宽度/填充/`#` 都会原样继续生效。
struct Rgb(u8, u8, u8);

impl fmt::LowerHex for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let packed = (u32::from(self.0) << 16) | (u32::from(self.1) << 8) | u32::from(self.2);
        fmt::LowerHex::fmt(&packed, f)
    }
}

impl fmt::Binary for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let packed = (u32::from(self.0) << 16) | (u32::from(self.1) << 8) | u32::from(self.2);
        fmt::Binary::fmt(&packed, f)
    }
}

/// 把 Formatter 看到的所有参数打印出来的探测器。
struct Probe;

impl fmt::Display for Probe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[width={:?} precision={:?} fill={:?} align={} alt={} plus={} zero={}]",
            f.width(),
            f.precision(),
            f.fill(),
            match f.align() {
                Some(fmt::Alignment::Left) => "Left",
                Some(fmt::Alignment::Right) => "Right",
                Some(fmt::Alignment::Center) => "Center",
                None => "None",
            },
            f.alternate(),
            f.sign_plus(),
            f.sign_aware_zero_pad(),
        )
    }
}

fn main() {
    println!("== 1. 一个整数的 8 张面孔(255) ==");
    println!("Display    {{}}   = {}", 255);
    println!("Debug      {{:?}} = {:?}", 255);
    println!("LowerHex   {{:x}} = {:x}", 255);
    println!("UpperHex   {{:X}} = {:X}", 255);
    println!("Octal      {{:o}} = {:o}", 255);
    println!("Binary     {{:b}} = {:b}", 255);
    println!("LowerExp   {{:e}} = {:e}", 255);
    println!("UpperExp   {{:E}} = {:E}", 255);
    let n = 5;
    let p = format!("{:p}", &n);
    println!(
        "Pointer    {{:p}} 以 0x 开头: {}(地址每次运行不同, 所以不打印)",
        p.starts_with("0x")
    );

    println!("\n== 2. 浮点数: Display/Debug/e 的差别 ==");
    println!("1.0 -> {} | {:?}", 1.0f64, 1.0f64); // Display 会省略 .0, Debug 保留
    println!("1e21 -> {} | {:?}", 1e21f64, 1e21f64);
    println!("1e-7 -> {} | {:?}", 1e-7f64, 1e-7f64);
    println!("0.1+0.2 -> {} | {:.20}", 0.1 + 0.2, 0.1 + 0.2);
    println!(
        "123456.789 -> {:e} | {:E} | {:.2e}",
        123456.789f64, 123456.789f64, 123456.789f64
    );
    println!(
        "NaN/inf -> {} {} {} | {:?}",
        f64::NAN,
        f64::INFINITY,
        -f64::INFINITY,
        f64::NAN
    );
    println!("-0.0 -> {} | {:?} | {:+}", -0.0f64, -0.0f64, 0.0f64);

    println!("\n== 3. 说明符迷你语言: {{:fill align sign # 0 width .precision type}} ==");
    println!("默认右对齐数字   |{:8}|", 42);
    println!("默认左对齐字符串 |{:8}|", "ab");
    println!("左对齐 <         |{:<8}|", 42);
    println!("居中 ^           |{:^8}|", 42);
    println!("右对齐 >         |{:>8}|", "ab");
    println!("自定义填充 *     |{:*^9}|", "mid");
    println!("填充 - 左对齐    |{:-<9}|", "ab");
    println!("符号 +           |{:+}| |{:+}|", 5, -5);
    println!("# 备用形式       {:#x} {:#X} {:#o} {:#b}", 255, 255, 8, 5);
    println!("# 对 Debug       {:#?}", (1, "a"));
    println!(
        "零填充 0         |{:08}| |{:+08}| |{:08.2}|",
        42, 42, -2.99792
    );
    println!("零填充 + # 十六进制 |{:#010x}| |{:#06b}|", 255, 5);
    println!(
        "精度(浮点)       |{:.0}| |{:.1}| |{:.3}|",
        2.5, 2.25, 2.99792
    );
    println!(
        "精度(字符串)     |{:.3}| |{:8.3}| |{:<8.3}|",
        "abcdef", "abcdef", "abcdef"
    );
    println!("宽度+精度        |{:>8.3}| |{:^10.2}|", 2.99792, 1.61803);
    println!(
        "四舍五入是\"银行家\"吗? {:.0} {:.0} {:.0} {:.0}",
        0.5, 1.5, 2.5, 3.5
    );
    println!("负数十六进制(补码) {:x} {:b}", -1i8, -2i8);

    println!("\n== 4. 参数的 5 种写法 ==");
    let name = "Ferris";
    let width = 10;
    let prec = 2;
    let val = 2.99792;
    let (a, b) = ("a", "b");
    println!("位置:        {0}-{1}-{0}", a, b);
    let age = 30;
    println!("具名:        {who} is {age}", who = name, age = age);
    println!("内联捕获:    {name} {name:?} {val:.prec$}");
    println!(
        "宽度参数:    |{:>width$}| |{:>1$}| |{name:>w2$}|",
        name,
        8,
        w2 = 7
    );
    println!("精度参数:    |{:.prec$}| |{val:.prec$}|", val);
    println!("精度 .*:     |{:.*}|  (先吃精度 3, 再吃值)", 3, val);
    println!(
        "精度 .N$:    |{:.1$}|  (值是下一个位置参数 val, 精度取自参数 1 即 4)",
        val, 4
    );
    println!("宽+精度:     |{val:>width$.prec$}| |{val:^+width$.prec$}|");
    println!("花括号转义:  {{}} {{{}}}", 1);

    println!("\n== 5. Debug 与转义: {{:?}} / {{:#?}} ==");
    println!("{:?}", "tab\there \"quote\" \\ 换行\n 中文 é \u{1F600}");
    println!("{:?} {:?} {:?}", 'a', '\'', '\n');
    println!("{:?}", "a\u{7f}b\u{200b}c"); // 不可见字符以 \u{..} 呈现
    println!("{:?}", Some("x"));
    println!("{:?}", vec![Some(1), None]);
    println!("{:#?}", vec![(1, "a"), (2, "b")]);
    println!("{:02x?} {:X?}", vec![1u8, 171, 255], vec![171u8, 255]); // {:x?}: 容器里的整数以十六进制显示

    println!("\n== 6. 自定义类型 + f.pad ==");
    println!("Name 默认        |{}|", Name("Alice"));
    println!("Name {{:>8}}       |{:>8}|", Name("Alice"));
    println!("Name {{:<8}}       |{:<8}|", Name("Alice"));
    println!("Name {{:^9}}       |{:^9}|", Name("Alice"));
    println!("Name {{:.*^9.3}}   |{:*^9.3}|", Name("Alice"));
    println!("Rude {{:>8}}       |{:>8}|  <- 宽度被吞", Rude("Alice"));
    println!("Rude 转 String 再对齐 |{:>8}|", Rude("Alice").to_string());
    println!("Point            {}", Point { x: 1, y: 2 });
    println!("Point {{:#}}\n{:#}", Point { x: 1, y: 2 });
    println!(
        "Rgb {{:x}} {:x} | {{:#x}} {:#x} | {{:#010x}} {:#010x}",
        Rgb(255, 128, 0),
        Rgb(255, 128, 0),
        Rgb(255, 128, 0)
    );
    println!(
        "Rgb {{:b}} {:b} | {{:#b}} {:#b}",
        Rgb(0, 0, 5),
        Rgb(0, 0, 5)
    );

    println!("\n== 7. Formatter 看到了什么 ==");
    println!("{}", Probe);
    println!("{:>8}", Probe);
    println!("{:*^10.3}", Probe);
    println!("{:+#012.4}", Probe);
    let w = 7;
    println!("{:<w$}", Probe);
}
