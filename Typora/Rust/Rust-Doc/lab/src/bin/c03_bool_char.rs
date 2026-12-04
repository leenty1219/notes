//! # c03_bool_char:布尔与字符
//!
//! 运行:`cargo run -p lab --bin c03_bool_char`
//!
//! 对应文档:docs/ch03-common-concepts.md(布尔类型 / 字符类型)
//!
//! ## 观察什么
//! - `bool` 只有 `true` / `false`,占 1 字节;**没有**“非零即真”,`if 1 {}` 是编译错误。
//! - `&&` `||` 短路,`&` `|` `^` 在 bool 上不短路。
//! - `char` 占 **4 字节**,是一个 Unicode 标量值(Unicode scalar value),可以是汉字、emoji;
//!   但 `String` / `&str` 是 UTF-8,里面的字符占 1~4 字节不等。
//! - “看起来是一个字”不等于一个 `char`:带肤色的 emoji、带组合符号的字母是**多个** char。
//!
//! ## 试着改改
//! 1. 写 `if 1 { }`。预期:`error[E0308]: mismatched types`(expected `bool`, found integer)。
//! 2. 写 `let c = 'ab';`。预期:`error: character literal may only contain one codepoint`。
//! 3. 写 `let c: char = "a";`。预期:`error[E0308]: mismatched types`(expected `char`, found `&str`)。
//! 4. 把 `'🇨🇳'`(国旗 emoji)当 char 字面量。预期:同第 2 条的错误——国旗是两个 codepoint。
//! 5. 往 [步骤7] 的数组里加 `"é"` 的两种写法(`"\u{e9}"` 与 `"e\u{301}"`),比较 `==` 的结果和 `chars().count()`。

fn side_effect(label: &str, value: bool) -> bool {
    println!("    (调用了 {label},返回 {value})");
    value
}

fn main() {
    println!("[步骤1] bool 基础");
    let t = true;
    let f: bool = false; // 显式类型标注
    println!(
        "  t = {t}, f = {f}, !t = {}, size_of::<bool>() = {} 字节",
        !t,
        size_of::<bool>()
    );
    let (word_a, word_b) = ("a", "a");
    println!(
        "  比较运算产生 bool:3 > 2 = {},\"a\" == \"a\" = {}",
        3 > 2,
        word_a == word_b
    );
    println!(
        "  true as i32 = {}, false as i32 = {}",
        true as i32, false as i32
    );
    println!("  bool 也能比大小:false < true = {}", false < true);

    println!("[步骤2] 短路:&& 和 ||;不短路:& 和 |");
    println!("  false && side_effect(...):");
    let r = f && side_effect("右边", true); // 左边已是 false,右边不会执行
    println!("  结果 {r}");
    println!("  false & side_effect(...):");
    let r = f & side_effect("右边", true); // & 在 bool 上不短路,右边一定执行
    println!("  结果 {r}");
    println!("  true ^ false = {}(异或)", t ^ f);

    println!("[步骤3] bool 转 Option:then / then_some");
    let n = 7;
    println!(
        "  (n > 5).then_some(\"大\") = {:?}",
        (n > 5).then_some("大")
    );
    println!(
        "  (n > 9).then_some(\"大\") = {:?}",
        (n > 9).then_some("大")
    );
    println!(
        "  (n > 5).then(|| n * 2)  = {:?}(闭包惰性求值)",
        (n > 5).then(|| n * 2)
    );

    println!("[步骤4] char:单引号;4 字节;Unicode 标量值");
    let c = 'z';
    let z: char = 'ℤ';
    let heart_eyed_cat = '😻';
    let han = '中';
    println!("  {c} {z} {heart_eyed_cat} {han}");
    println!("  size_of::<char>() = {} 字节", size_of::<char>());
    println!(
        "  'a' as u32 = {}, '中' as u32 = {:#x}, '😻' as u32 = {:#x}",
        'a' as u32, '中' as u32, '😻' as u32
    );
    let han_by_code = '\u{4E2D}';
    println!("  '\\u{{4E2D}}' = {han_by_code}(用码点写字符)");
    println!(
        "  转义:'\\n'={:?}  '\\t'={:?}  '\\''={:?}  '\\\\'={:?}  '\\0'={:?}",
        '\n', '\t', '\'', '\\', '\0'
    );
    println!("  char::MAX = {:?}(U+10FFFF)", char::MAX);

    println!("[步骤5] char 的 UTF-8 长度与字符分类");
    for ch in ['a', 'é', '中', '😻'] {
        println!(
            "  {ch}  UTF-8 {} 字节  UTF-16 {} 个单元  alphabetic={} numeric={} ascii={}",
            ch.len_utf8(),
            ch.len_utf16(),
            ch.is_alphabetic(),
            ch.is_numeric(),
            ch.is_ascii()
        );
    }
    println!(
        "  'A'.is_uppercase() = {},'a'.to_ascii_uppercase() = {:?}",
        'A'.is_uppercase(),
        'a'.to_ascii_uppercase()
    );
    println!(
        "  'ß'.to_uppercase() = {}(大小写转换返回迭代器,因为 ß 变成 SS)",
        'ß'.to_uppercase()
    );
    println!(
        "  '9'.to_digit(10) = {:?}  'f'.to_digit(16) = {:?}  'g'.to_digit(16) = {:?}",
        '9'.to_digit(10),
        'f'.to_digit(16),
        'g'.to_digit(16)
    );
    println!(
        "  char::from_digit(11, 16) = {:?}",
        char::from_digit(11, 16)
    );
    println!(
        "  ' '.is_whitespace() = {}  '　'(全角空格).is_whitespace() = {}",
        ' '.is_whitespace(),
        '　'.is_whitespace()
    );
    println!(
        "  'a'.is_alphanumeric() = {}  '_'.is_alphanumeric() = {}",
        'a'.is_alphanumeric(),
        '_'.is_alphanumeric()
    );

    println!("[步骤6] char 范围:'a'..='e' 可以迭代");
    let letters: String = ('a'..='e').collect();
    println!("  ('a'..='e') 收集成 String = {letters}");
    let next = char::from_u32('a' as u32 + 3).unwrap();
    println!("  'a' 往后数 3 个 = {next}");
    // 凯撒位移一个小例子
    let word = "hello";
    let shifted: String = word
        .chars()
        .map(|c| (((c as u8 - b'a' + 3) % 26) + b'a') as char)
        .collect();
    println!("  凯撒密码 {word} 位移 +3 = {shifted}");

    println!("[步骤7] “一个字”不一定是一个 char");
    let samples = [
        ("é(预组合)", "\u{e9}"),
        ("é(e + 组合符)", "e\u{301}"),
        ("🧑🏽(人 + 肤色)", "🧑🏽"),
        ("🇨🇳(国旗)", "🇨🇳"),
    ];
    for (name, s) in samples {
        println!(
            "  {name:<16} 字节数={:>2}  char 数={}",
            s.len(),
            s.chars().count()
        );
    }
    println!(
        "  \"\\u{{e9}}\" == \"e\\u{{301}}\" ? {}(显示一样,字节不同)",
        "\u{e9}" == "e\u{301}"
    );
    println!("  想按“用户眼里的字”切分,要用 unicode-segmentation 这个 crate(见 x03)");

    println!("[步骤8] char 与 String / &str");
    let mut s = String::new();
    s.push('H'); // push 追加一个 char
    s.push_str("ello"); // push_str 追加一个 &str
    s.extend(['!', '!']);
    println!("  s = {s}");
    println!(
        "  s.chars().rev() = {}",
        s.chars().rev().collect::<String>()
    );
    println!(
        "  'x'.to_string() = {:?}   String::from('x') = {:?}",
        'x'.to_string(),
        String::from('x')
    );
    println!(
        "  \"héllo\".chars().nth(1) = {:?}   \"héllo\".len() = {}   chars().count() = {}",
        "héllo".chars().nth(1),
        "héllo".len(),
        "héllo".chars().count()
    );
}
