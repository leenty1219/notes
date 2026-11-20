//! s08 char 方法表 与 parse / FromStr: 判断/转换/Unicode/数字解析
//!
//! 运行: `cargo run -p lab --bin s08_char_and_parse`
//!
//! 观察输出:
//! - char 是 4 字节的 Unicode 标量值(不是 1 字节!); `len_utf8` 因字符而异;
//! - is_alphabetic / is_numeric / is_alphanumeric(Unicode 感知) 与 is_ascii_*(只认 ASCII) 的差别;
//! - to_digit / from_digit / from_u32 / `as u8`/`as u32` / `u8::try_from(char)` 的转换方向与失败情形;
//! - to_uppercase 返回迭代器(ß -> SS); escape_*;
//! - parse::<T>() 家族: 整数/浮点/bool/char 的各种错误种类; 自定义 `FromStr` 并配合 `?`;
//! - 一个 mini 词法分析器: 用 `chars().peekable()` 把 "12+3.5*x" 切成 token。
//!
//! 试着改改:
//! 1. 在 `section_convert` 里加一行 `println!("{}", '😀' as u8);`, 输出 `0`(U+1F600 的低 8 位被截断); `u8::try_from('😀')` 则是 `Err`。
//! 2. 把 `let c: char = 97u8 as char;` 改成 `let c: char = 97u32 as char;`, 得到 `E0604`:
//!    only `u8` can be cast as `char`, not `u32`(用 `char::from_u32(97)` 或 `char::from(97u8)`)。
//! 3. 把 `Rgb` 的 `from_str` 里 `let s = s.strip_prefix('#').unwrap_or(s);` 改成 `let s = s;`,
//!    解析 "#ff8000" 变成 `Err(BadLen(7))`(`#` 被算进了长度)。
//! 4. 把 `"٣".parse::<i32>()` 保留不动, 再试 `'٣'.to_digit(10)` 与 `'٣'.is_numeric()`:
//!    阿拉伯-印度数字 `is_numeric` 为 true, 但 `to_digit(10)` 与 `parse` 都只认 ASCII 数字。
//! 5. 在 `main` 里加 `let c: char = "ab";`, 得到 `E0308`: mismatched types(char 字面量用单引号 `'a'`)。

use std::fmt;
use std::num::{IntErrorKind, ParseIntError};
use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Rgb(u8, u8, u8);

#[derive(Debug, PartialEq)]
enum RgbError {
    BadLen(usize),
    InvalidHex(ParseIntError),
}

impl fmt::Display for RgbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RgbError::BadLen(n) => write!(f, "需要 6 位十六进制, 得到 {n} 位"),
            RgbError::InvalidHex(e) => write!(f, "十六进制无效: {e}"),
        }
    }
}

impl From<ParseIntError> for RgbError {
    fn from(e: ParseIntError) -> Self {
        RgbError::InvalidHex(e)
    }
}

impl FromStr for Rgb {
    type Err = RgbError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.strip_prefix('#').unwrap_or(s);
        if s.len() != 6 {
            return Err(RgbError::BadLen(s.len()));
        }
        Ok(Rgb(
            u8::from_str_radix(&s[0..2], 16)?,
            u8::from_str_radix(&s[2..4], 16)?,
            u8::from_str_radix(&s[4..6], 16)?,
        ))
    }
}

#[derive(Debug, PartialEq)]
enum Token {
    Num(f64),
    Ident(String),
    Op(char),
}

fn lex(src: &str) -> Vec<Token> {
    let mut out = vec![];
    let mut it = src.chars().peekable();
    while let Some(&c) = it.peek() {
        if c.is_whitespace() {
            it.next();
        } else if c.is_ascii_digit() {
            let mut buf = String::new();
            while let Some(&d) = it.peek() {
                if d.is_ascii_digit() || d == '.' {
                    buf.push(d);
                    it.next();
                } else {
                    break;
                }
            }
            out.push(Token::Num(buf.parse().unwrap()));
        } else if c.is_alphabetic() || c == '_' {
            let mut buf = String::new();
            while let Some(d) = it.next_if(|d| d.is_alphanumeric() || *d == '_') {
                buf.push(d);
            }
            out.push(Token::Ident(buf));
        } else {
            out.push(Token::Op(c));
            it.next();
        }
    }
    out
}

fn section_classify() {
    println!("== 1. 判断: Unicode 感知 vs ASCII ==");
    println!(
        "{:<6}{:>6}{:>6}{:>6}{:>6}{:>6}{:>6}{:>6}{:>6}",
        "char", "alpha", "num", "alnum", "upper", "lower", "space", "ctrl", "ascii"
    );
    for c in [
        'a', 'Z', '5', '٣', '你', 'é', ' ', '\n', '\u{3000}', '\t', '_', '😀',
    ] {
        println!(
            "{:<6}{:>6}{:>6}{:>6}{:>6}{:>6}{:>6}{:>6}{:>6}",
            format!("{c:?}"),
            c.is_alphabetic(),
            c.is_numeric(),
            c.is_alphanumeric(),
            c.is_uppercase(),
            c.is_lowercase(),
            c.is_whitespace(),
            c.is_control(),
            c.is_ascii()
        );
    }
    println!(
        "is_ascii_*: alphabetic/digit/hexdigit/punctuation/graphic/whitespace/control/uppercase/lowercase/alphanumeric"
    );
    for c in ['a', '7', 'f', 'G', '!', ' '] {
        println!(
            "{c:?}: alphabetic={} digit={} hexdigit={} punct={} graphic={} whitespace={}",
            c.is_ascii_alphabetic(),
            c.is_ascii_digit(),
            c.is_ascii_hexdigit(),
            c.is_ascii_punctuation(),
            c.is_ascii_graphic(),
            c.is_ascii_whitespace()
        );
    }
    let radix = 16;
    println!(
        "is_digit(2)={} is_digit({radix})={} (radix 版)",
        '1'.is_digit(2),
        'f'.is_digit(radix)
    );
}

fn section_convert() {
    println!("\n== 2. 转换 ==");
    println!(
        "to_digit(10)  : {:?} {:?} {:?}",
        '7'.to_digit(10),
        'a'.to_digit(10),
        'a'.to_digit(16)
    );
    println!(
        "from_digit    : {:?} {:?} {:?}",
        char::from_digit(7, 10),
        char::from_digit(11, 16),
        char::from_digit(11, 10)
    );
    println!(
        "from_u32      : {:?} {:?} {:?}",
        char::from_u32(0x41),
        char::from_u32(0x4F60),
        char::from_u32(0xD800)
    ); // 代理区非法
    println!(
        "char::from(u8): {:?}  u32::from(c)={}  c as u32={}",
        char::from(65u8),
        u32::from('A'),
        '你' as u32
    );
    let c: char = 97u8 as char; // 只有 u8 可以 `as char`
    #[allow(clippy::char_lit_as_u8)] // 刻意演示: 对非 ASCII 字符 `as u8` 会静默截断
    let (a_u8, ni_u8) = ('a' as u8, '你' as u8);
    println!("97u8 as char  = {c}   'a' as u8 = {a_u8}   '你' as u8 = {ni_u8} (被截断!)");
    println!(
        "u8::try_from  : {:?} {:?}",
        u8::try_from('a'),
        u8::try_from('你')
    );
    println!(
        "len_utf8      : {} {} {} {}",
        'a'.len_utf8(),
        'é'.len_utf8(),
        '你'.len_utf8(),
        '😀'.len_utf8()
    );
    println!("len_utf16     : {} {}", 'a'.len_utf16(), '😀'.len_utf16());
    let mut buf = [0u8; 4];
    let encoded = '你'.encode_utf8(&mut buf);
    println!("encode_utf8   : {encoded:?} bytes={:?}", encoded.as_bytes());
    println!(
        "MIN={:?} MAX={:?} MAX as u32={:#x} REPLACEMENT={:?}",
        char::MIN,
        char::MAX,
        char::MAX as u32,
        char::REPLACEMENT_CHARACTER
    );
    println!(
        "字母表算术    : {:?}",
        (0..5).map(|i| (b'a' + i) as char).collect::<String>()
    );
    let h = b'h';
    println!(
        "rot13 'h'     : {}",
        (((h - b'a' + 13) % 26) + b'a') as char
    );
    println!(
        "size_of::<char>() = {} (u8 是 {})",
        size_of::<char>(),
        size_of::<u8>()
    );
}

fn section_case() {
    println!("\n== 3. 大小写与转义 ==");
    println!(
        "to_uppercase 是迭代器: ß -> {:?}, a -> {:?}",
        'ß'.to_uppercase().collect::<String>(),
        'a'.to_uppercase().collect::<String>()
    );
    println!("to_uppercase 直接 Display: {}", 'ß'.to_uppercase()); // ToUppercase 实现了 Display
    println!(
        "to_lowercase  : {} (İ 变成两个 code point: {:?})",
        'A'.to_lowercase(),
        'İ'.to_lowercase().collect::<Vec<_>>()
    );
    println!(
        "to_ascii_uppercase: {} {}",
        'a'.to_ascii_uppercase(),
        'é'.to_ascii_uppercase()
    );
    println!("eq_ignore_ascii_case: {}", 'a'.eq_ignore_ascii_case(&'A'));
    println!(
        "escape_default {} / escape_debug {} / escape_unicode {}",
        '\n'.escape_default(),
        '\''.escape_debug(),
        'é'.escape_unicode()
    );
    println!("Debug: {:?} {:?} {:?}", '\t', '"', '\u{7f}');
    let mut m = 'a';
    m.make_ascii_uppercase();
    println!("make_ascii_uppercase: {m}");
}

fn section_parse() {
    println!("\n== 4. parse::<T>() 家族 ==");
    println!(
        "i32  : {:?} {:?} {:?} {:?}",
        "42".parse::<i32>(),
        "-42".parse::<i32>(),
        "+42".parse::<i32>(),
        "4_2".parse::<i32>()
    );
    println!(
        "空白 : {:?} {:?}",
        " 42".parse::<i32>(),
        " 42 ".trim().parse::<i32>()
    );
    println!(
        "u8   : {:?} {:?} {:?}",
        "255".parse::<u8>(),
        "256".parse::<u8>(),
        "-1".parse::<u8>()
    );
    println!("i8   : {:?}", "-129".parse::<i8>());
    println!(
        "阿拉伯数字: {:?} (parse 只认 ASCII), is_numeric={} to_digit={:?}",
        "٣".parse::<i32>(),
        '٣'.is_numeric(),
        '٣'.to_digit(10)
    );
    for s in ["", "abc", "12a", "99999999999"] {
        match s.parse::<i32>() {
            Ok(n) => println!("{s:?} -> {n}"),
            Err(e) => {
                let kind = match e.kind() {
                    IntErrorKind::Empty => "Empty",
                    IntErrorKind::InvalidDigit => "InvalidDigit",
                    IntErrorKind::PosOverflow => "PosOverflow",
                    IntErrorKind::NegOverflow => "NegOverflow",
                    IntErrorKind::Zero => "Zero",
                    _ => "其它",
                };
                println!("{s:?} -> 错误 {kind}: {e}");
            }
        }
    }
    println!(
        "f64  : {:?} {:?} {:?} {:?} {:?}",
        "3.14".parse::<f64>(),
        ".5".parse::<f64>(),
        "5.".parse::<f64>(),
        "1e-3".parse::<f64>(),
        "1,5".parse::<f64>()
    );
    println!(
        "f64 特殊: {:?} {:?} {:?} {:?}",
        "inf".parse::<f64>(),
        "-Infinity".parse::<f64>(),
        "nan".parse::<f64>(),
        "0x10".parse::<f64>()
    );
    println!(
        "bool : {:?} {:?} {:?}",
        "true".parse::<bool>(),
        "false".parse::<bool>(),
        "1".parse::<bool>()
    );
    println!(
        "char : {:?} {:?} {:?}",
        "a".parse::<char>(),
        "你".parse::<char>(),
        "".parse::<char>()
    );
    println!("String: {:?} (Infallible)", "x".parse::<String>());
    println!(
        "from_str_radix: {:?} {:?} {:?} {:?}",
        i32::from_str_radix("ff", 16),
        i32::from_str_radix("-1010", 2),
        u8::from_str_radix("zz", 36),
        i32::from_str_radix("0xff", 16)
    );
    println!("parse 到 Option: {:?}", "x".parse::<i32>().ok());
    println!("parse 带默认值: {}", "x".parse::<i32>().unwrap_or(0));
    println!(
        "turbofish vs 类型标注: {} {}",
        "5".parse::<u8>().unwrap(),
        {
            let n: u8 = "6".parse().unwrap();
            n
        }
    );
    println!(
        "collect 解析一行: {:?}",
        "1 2 3"
            .split(' ')
            .map(str::parse::<i32>)
            .collect::<Result<Vec<_>, _>>()
    );
    println!(
        "字符 -> 数字 -> 求和: {}",
        "12345".chars().filter_map(|c| c.to_digit(10)).sum::<u32>()
    );
}

fn section_fromstr() {
    println!("\n== 5. 自定义 FromStr ==");
    println!("{:?}", "#ff8000".parse::<Rgb>());
    println!("{:?}", "00FF7f".parse::<Rgb>());
    println!("{:?}", Rgb::from_str("12345"));
    match "#gg0000".parse::<Rgb>() {
        Ok(c) => println!("{c:?}"),
        Err(e) => println!("错误: {e} | Debug: {e:?}"),
    }
    let r: Result<Rgb, _> = "#000000".parse();
    println!("{r:?}");
}

fn section_lex() {
    println!("\n== 6. 迷你词法分析器 ==");
    println!("{:?}", lex("12+3.5*x_1 - (y2)"));
}

fn main() {
    section_classify();
    section_convert();
    section_case();
    section_parse();
    section_fromstr();
    section_lex();
}
