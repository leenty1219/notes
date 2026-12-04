//! # c08_string_methods —— &str / String / char 常用方法速览 + 字符串字面量种类
//!
//! 运行:`cargo run -p lab --bin c08_string_methods`
//!
//! 对应文档:docs/ch08-collections.md 的「字符串常用方法」「字符串字面量」两节。
//!
//! ## 观察什么
//! - 每个 `step_` 对应一类操作:查找、切分、清理、转换、解析、char 判断、字面量。
//! - 返回值类型:`find` 返回 `Option<usize>`(字节偏移),`split` 返回迭代器,`parse` 返回 `Result`。
//!
//! ## 试着改改
//! 1. 把 `"42".parse::<i32>()` 改成 `"4x2"`,看 `Err(ParseIntError { kind: InvalidDigit })`。
//! 2. 去掉 `let n: i32 = "42".parse()...` 的类型标注,编译器报 **E0284**/**E0282**(推断不出要解析成什么)。
//! 3. 把 `r#"..."#` 里的 `"` 去掉 `#`,即 `r"say "hi""`,看语法错误。
//! 4. 对 `"ß".to_uppercase()` 观察结果有两个字符("SS"):大小写转换不是一对一的。

fn main() {
    step_search();
    step_split();
    step_trim_strip();
    step_transform();
    step_parse();
    step_mutate_string();
    step_char();
    step_literals();
    step_compare_sort();
}

fn step_search() {
    println!("【步骤 1】查找");
    let s = "the quick brown fox jumps over the lazy dog";
    println!("  contains(\"fox\")       : {}", s.contains("fox"));
    println!("  starts_with(\"the\")    : {}", s.starts_with("the"));
    println!("  ends_with('g')        : {}", s.ends_with('g'));
    println!("  find(\"the\")           : {:?}", s.find("the"));
    println!("  rfind(\"the\")          : {:?}", s.rfind("the"));
    println!(
        "  find(char::is_whitespace): {:?}",
        s.find(char::is_whitespace)
    );
    #[allow(clippy::manual_pattern_char_comparison)] // 故意展示闭包形式的 Pattern
    let by_closure = s.find(|c| c == 'q');
    println!("  find(|c| c == 'q')    : {by_closure:?}");
    println!("  matches(\"o\").count()  : {}", s.matches('o').count());
    println!(
        "  match_indices(\"the\")  : {:?}",
        s.match_indices("the").collect::<Vec<_>>()
    );
    // 模式(Pattern)可以是:&str、char、&[char]、闭包 FnMut(char)->bool
    println!("  find(['x','z'])       : {:?}", s.find(['x', 'z']));
}

fn step_split() {
    println!("【步骤 2】切分");
    let csv = "name,age,,city";
    println!(
        "  split(',')            : {:?}",
        csv.split(',').collect::<Vec<_>>()
    );
    println!(
        "  splitn(2, ',')        : {:?}",
        csv.splitn(2, ',').collect::<Vec<_>>()
    );
    println!(
        "  rsplit(',')           : {:?}",
        csv.rsplit(',').collect::<Vec<_>>()
    );
    println!(
        "  split_terminator      : {:?}",
        "a;b;".split_terminator(';').collect::<Vec<_>>()
    );
    println!(
        "  split(';')(末尾分隔符): {:?}",
        "a;b;".split(';').collect::<Vec<_>>()
    );
    println!(
        "  split_once('=')       : {:?}",
        "key=value=x".split_once('=')
    );
    println!(
        "  rsplit_once('=')      : {:?}",
        "key=value=x".rsplit_once('=')
    );
    println!("  split_once 缺失       : {:?}", "novalue".split_once('='));

    let text = "  a   b\tc\n d  ";
    println!(
        "  split(' ')            : {:?}",
        text.split(' ').collect::<Vec<_>>()
    );
    println!(
        "  split_whitespace      : {:?}",
        text.split_whitespace().collect::<Vec<_>>()
    );

    let multi = "line1\nline2\r\nline3\n";
    println!(
        "  lines()               : {:?}  (自动处理 \\r\\n,不产生末尾空行)",
        multi.lines().collect::<Vec<_>>()
    );
    println!(
        "  split_inclusive('\\n') : {:?}",
        "a\nb\n".split_inclusive('\n').collect::<Vec<_>>()
    );
    println!(
        "  chars().rev()         : {}",
        "abc你好".chars().rev().collect::<String>()
    );
    println!("  split_at(3)           : {:?}", "abcdef".split_at(3));
}

fn step_trim_strip() {
    println!("【步骤 3】去空白 / 去前后缀");
    let s = "  \t hello world \n";
    println!("  trim                  : {:?}", s.trim());
    println!("  trim_start            : {:?}", s.trim_start());
    println!("  trim_end              : {:?}", s.trim_end());
    println!("  trim_matches('x')     : {:?}", "xxhixx".trim_matches('x'));
    println!(
        "  trim_start_matches    : {:?}",
        "007".trim_start_matches('0')
    );
    println!(
        "  strip_prefix(\"http://\"): {:?}",
        "http://a.com".strip_prefix("http://")
    );
    println!(
        "  strip_prefix 不匹配   : {:?}",
        "ftp://a.com".strip_prefix("http://")
    );
    println!(
        "  strip_suffix(\".rs\")   : {:?}",
        "main.rs".strip_suffix(".rs")
    );
    // trim_left/trim_right 已弃用(左右在 RTL 文字里有歧义),用 start/end
}

fn step_transform() {
    println!("【步骤 4】转换(都返回新 String,原串不变)");
    let s = "Hello, Wörld";
    println!("  to_uppercase          : {}", s.to_uppercase());
    println!("  to_lowercase          : {}", s.to_lowercase());
    println!(
        "  \"ß\".to_uppercase()    : {}  <- 长度变了",
        "ß".to_uppercase()
    );
    println!(
        "  to_ascii_uppercase    : {}  (只改 ASCII)",
        s.to_ascii_uppercase()
    );
    println!("  replace(\"l\",\"L\")      : {}", s.replace('l', "L"));
    println!("  replacen(\"l\",\"L\",2)   : {}", s.replacen('l', "L", 2));
    println!("  repeat(3)             : {}", "ab".repeat(3));
    println!(
        "  eq_ignore_ascii_case  : {}",
        "Rust".eq_ignore_ascii_case("rUST")
    );
    // 首字母大写:std 没有现成方法,常见写法
    fn capitalize(s: &str) -> String {
        let mut cs = s.chars();
        match cs.next() {
            Some(f) => f.to_uppercase().chain(cs).collect(),
            None => String::new(),
        }
    }
    println!("  capitalize(\"rust\")    : {}", capitalize("rust"));
    println!(
        "  escape_debug          : {}",
        "tab\there \"q\"".escape_debug()
    );
    println!("  escape_default        : {}", "你\n".escape_default());
    println!(
        "  is_ascii              : {} {}",
        "abc".is_ascii(),
        "你".is_ascii()
    );
}

fn step_parse() {
    println!("【步骤 5】parse:字符串 -> 其他类型(返回 Result)");
    let n: i32 = "42".parse().unwrap(); // 目标类型由标注决定
    let f = "3.14".parse::<f64>().unwrap(); // 或者 turbofish
    let b = "true".parse::<bool>().unwrap();
    let c = "x".parse::<char>().unwrap();
    println!("  42 -> {n},3.14 -> {f},true -> {b},x -> {c}");
    println!("  \"4x2\".parse::<i32>() = {:?}", "4x2".parse::<i32>());
    println!("  \"\".parse::<i32>()    = {:?}", "".parse::<i32>());
    println!("  \"999\".parse::<u8>()  = {:?}", "999".parse::<u8>());
    println!("  \"-1\".parse::<u32>()  = {:?}", "-1".parse::<u32>());
    println!(
        "  \" 7\".parse::<i32>()  = {:?}  <- 不会自动 trim",
        " 7".parse::<i32>()
    );
    println!(
        "  \" 7\".trim().parse()  = {:?}",
        " 7".trim().parse::<i32>()
    );
    println!("  \"+5\".parse::<i32>()  = {:?}", "+5".parse::<i32>());
    println!("  \"1e3\".parse::<f64>() = {:?}", "1e3".parse::<f64>());
    println!(
        "  i64::from_str_radix(\"ff\",16) = {:?}",
        i64::from_str_radix("ff", 16)
    );
    println!(
        "  \"abc\".parse::<f64>() = {:?}",
        "abc".parse::<f64>().map_err(|e| e.to_string())
    );
}

fn step_mutate_string() {
    println!("【步骤 6】原地修改 String 的方法");
    let mut s = String::from("hello world");
    s.retain(|c| c != 'l'); // 保留满足条件的字符
    println!("  retain(去掉 l)        : {s}");
    let drained: String = s.drain(..2).collect(); // 抽走前 2 字节
    println!("  drain(..2)            : 抽走 {drained:?},剩 {s:?}");
    s.replace_range(0..1, "O"); // 用新串替换一段字节范围
    println!("  replace_range(0..1)   : {s}");
    let tail = s.split_off(3);
    println!("  split_off(3)          : {s:?} + {tail:?}");
    s.extend(['a', 'b']);
    s.extend(["cd", "ef"]);
    println!("  extend                : {s}");
    // 容量
    let mut t = String::with_capacity(32);
    t.push_str("abc");
    println!("  len={} cap>=32? {}", t.len(), t.capacity() >= 32);
    // 转成字节 Vec(消耗 String,不拷贝)
    let bytes: Vec<u8> = String::from("hi").into_bytes();
    println!("  into_bytes            : {bytes:?}");
    // 转成 Box<str>:去掉 capacity 字段,不可再增长
    let boxed: Box<str> = String::from("fixed").into_boxed_str();
    println!("  into_boxed_str        : {boxed}");
}

fn step_char() {
    println!("【步骤 7】char 的方法");
    let cs = ['a', 'Z', '7', ' ', '你', '_', '\n'];
    for c in cs {
        println!(
            "  {:>4?} alpha={:<5} num={:<5} alnum={:<5} ws={:<5} upper={:<5} ascii_punct={:<5} digit10={:?}",
            c,
            c.is_alphabetic(),
            c.is_numeric(),
            c.is_alphanumeric(),
            c.is_whitespace(),
            c.is_uppercase(),
            c.is_ascii_punctuation(),
            c.to_digit(10),
        );
    }
    println!(
        "  'a' as u32 = {},'a' as u8 = {}",
        'a' as u32,
        u8::try_from('a').unwrap()
    );
    println!("  char::from_u32(0x4F60) = {:?}", char::from_u32(0x4F60));
    println!(
        "  char::from_u32(0xD800) = {:?}  <- 代理区,不是合法 char",
        char::from_u32(0xD800)
    );
    println!("  char::from_digit(7,10) = {:?}", char::from_digit(7, 10));
    println!("  char::from(65u8)       = {:?}", char::from(65u8));
    println!("  'ß'.to_uppercase()     = {}", 'ß'.to_uppercase()); // 返回迭代器,Display 可直接打印
    println!(
        "  ('a'..='e')            = {:?}",
        ('a'..='e').collect::<String>()
    );
    // u8 -> char:只有 ASCII 范围才"安全",u8 as char 总是把字节当作 Latin-1 码点
    println!(
        "  0xE9u8 as char         = {:?}(Latin-1,不是 UTF-8!)",
        0xE9u8 as char
    );
    // 凯撒位移小例子
    let shifted: String = "abcxyz"
        .chars()
        .map(|c| (((c as u8 - b'a' + 3) % 26) + b'a') as char)
        .collect();
    println!("  凯撒位移 3: {shifted}");
}

fn step_literals() {
    println!("【步骤 8】字符串字面量的各种写法");
    // 转义
    println!("  转义: 换行\\n 制表\\t 引号\\\" 反斜杠\\\\ 空字符\\0");
    println!("  \\x41 = \x41(只能到 \\x7F);\\u{{4F60}} = \u{4F60};\\u{{1F980}} = \u{1F980}");
    // 行尾 \ 吞掉换行和下一行的缩进 —— 写长字符串很有用
    let long = "第一段 \
                第二段(上一行末尾的反斜杠吞掉了换行和缩进)";
    println!("  {long}");
    // 原始字符串:没有转义,适合正则/路径/JSON
    let raw = r"C:\Users\rust\n 不转义";
    let raw2 = r#"他说:"你好" ——里面可以放双引号"#;
    let raw3 = r##"里面还能放 "# 这种"##;
    println!("  {raw}\n  {raw2}\n  {raw3}");
    // 字节字符串:&[u8; N],只能放 ASCII(和 \x 转义)
    let bytes = b"GET /\r\n";
    let braw = br"raw\bytes";
    println!("  b\"..\"  = {bytes:?}\n  br\"..\" = {braw:?}");
    // C 字符串字面量(Rust 1.77+):以 \0 结尾的 &CStr,用于 FFI
    let c = c"hello";
    println!(
        "  c\"..\"  = {c:?},to_bytes_with_nul 长度 {}",
        c.to_bytes_with_nul().len()
    );
    // 多行字符串:字面量里的真实换行就是换行
    let multi = "line1
line2";
    println!("  多行: {:?}", multi);
    // char / u8 字面量
    println!("  'a'={:?} b'a'={:?} '\\''={:?}", 'a', b'a', '\'');
}

fn step_compare_sort() {
    println!("【步骤 9】比较与排序");
    // 字符串比较是"字节字典序"(= 按码点序),不是按拼音/字母表
    println!("  \"apple\" < \"banana\" : {}", "apple" < "banana");
    println!(
        "  \"Zebra\" < \"apple\"  : {}  <- 大写字母码点更小",
        "Zebra" < "apple"
    );
    let mut words = vec!["banana", "Apple", "cherry", "apple", "Zebra"];
    words.sort();
    println!("  sort                : {words:?}");
    words.sort_by_key(|w| w.to_lowercase());
    println!("  不分大小写           : {words:?}");
    // 本地化排序(中文拼音、笔画)需要 ICU,std 不提供:见 icu_collator / pinyin 等 crate
    let mut zh = vec!["张", "李", "王", "刘"];
    zh.sort();
    println!("  中文按码点排序      : {zh:?}  <- 不是拼音序!");
}
