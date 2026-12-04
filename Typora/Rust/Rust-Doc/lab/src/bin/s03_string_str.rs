//! s03 String 与 &str 全方法巡礼: 创建/修改/拆分/修剪/查找/替换/大小写/UTF-8/转义
//!
//! 运行: `cargo run -p lab --bin s03_string_str`
//!
//! 观察输出:
//! - `len()` 是字节数, `chars().count()` 才是字符数; 中文 3 字节、emoji 4 字节;
//! - split 家族每个成员对同一输入的结果差异(split / splitn / rsplit / split_terminator / split_inclusive / split_once ...);
//! - trim 家族: trim / trim_matches / strip_prefix 的区别(strip_* 返回 Option);
//! - 切片 `&s[a..b]` 落在字符中间会 panic, 用 `is_char_boundary` / `get` 安全检查;
//! - from_utf8 失败时的 `Utf8Error`, from_utf8_lossy 的替换字符 U+FFFD。
//!
//! 试着改改:
//! 1. 把 `&word[0..3]`(取"你")改成 `&word[0..2]`, 运行时 panic:
//!    `byte index 2 is not a char boundary; it is inside '你' (bytes 0..3) of `你好``。
//! 2. 把 `let t = s1 + &s2;` 改成 `let t = s1 + s2;`, 得到 `E0308`: expected `&str`, found `String`
//!    (`+` 的右边必须是 &str)。
//! 3. 在 `main` 里加一行 `let ch = "abc"[0];`, 得到 `E0277`: the type `str` cannot be indexed by `{integer}`
//!    (Rust 不允许按整数下标取字符; 用 `chars().nth(0)` 或 `as_bytes()[0]`)。
//! 4. 把 `"300".parse::<u8>()` 改成 `"300".parse::<u16>()`, 观察 `PosOverflow` 消失、变成 `Ok(300)`。
//! 5. 把 `s.truncate(7)` 之前插入 `let mut zh = String::from("你好"); zh.truncate(1);`, 运行时 panic:
//!    `assertion failed: self.is_char_boundary(new_len)`。

fn main() {
    println!("== 1. 创建 ==");
    let a = String::new();
    let b = String::from("hello");
    let c = "hello".to_string(); // ToString(基于 Display)
    let d = "hello".to_owned(); // ToOwned, 语义最直白
    let e: String = "hello".into(); // From<&str>
    let f = format!("{b}-{}", 1);
    let g: String = ['h', 'i'].iter().collect();
    let h = "ab".repeat(3);
    let i = String::with_capacity(32);
    println!(
        "{a:?} {b} {c} {d} {e} {f} {g} {h} cap={}",
        i.capacity() >= 32
    );
    println!(
        "concat={} join={}",
        ["a", "b", "c"].concat(),
        ["a", "b", "c"].join("-")
    );

    println!("\n== 2. 字节数 vs 字符数 ==");
    for s in ["abc", "é", "你好", "😀", "e\u{301}"] {
        println!(
            "{s:?}: len={} chars={} is_ascii={} bytes={:?}",
            s.len(),
            s.chars().count(),
            s.is_ascii(),
            s.as_bytes()
        );
    }
    let word = "你好";
    println!("&word[0..3] = {}", &word[0..3]);
    println!(
        "is_char_boundary(1)={} (2)={} (3)={}",
        word.is_char_boundary(1),
        word.is_char_boundary(2),
        word.is_char_boundary(3)
    );
    println!("get(0..2) = {:?} (不 panic, 返回 None)", word.get(0..2));
    println!(
        "floor_char_boundary(2)={} ceil_char_boundary(2)={}",
        word.floor_char_boundary(2),
        word.ceil_char_boundary(2)
    );
    println!(
        "split_at_checked(3) = {:?}; split_at_checked(2) = {:?}",
        word.split_at_checked(3),
        word.split_at_checked(2)
    );
    for (i, ch) in "a你b".char_indices() {
        print!("({i},{ch}) ");
    }
    println!();

    println!("\n== 3. 增删改(String) ==");
    let mut s = String::from("hello");
    s.push(' ');
    s.push_str("world");
    s.insert(0, '>');
    s.insert_str(1, "> ");
    println!("{s}");
    println!(
        "pop -> {:?}, remove(0) -> {:?}, 现在 {s:?}",
        s.pop(),
        s.remove(0)
    );
    s.truncate(7);
    println!("truncate(7) -> {s:?}");
    s.replace_range(1..2, "[X]");
    println!("replace_range -> {s:?}");
    let drained: String = s.drain(..3).collect();
    println!("drain(..3) 取走 {drained:?}, 剩 {s:?}");
    s.retain(|c| c != 'l');
    println!("retain(!=l) -> {s:?}");
    let tail = s.split_off(2);
    println!("split_off(2) -> {s:?} + {tail:?}");
    s.extend(['a', 'b']);
    s.extend(["cd", "ef"]);
    s.extend_from_within(..2);
    println!("extend -> {s:?}");
    s.clear();
    println!(
        "clear -> {s:?} len={} (容量保留 {})",
        s.len(),
        s.capacity() > 0
    );
    let s1 = String::from("foo");
    let s2 = String::from("bar");
    let t = s1 + &s2; // s1 被移动; &String 自动 deref 成 &str
    let mut t2 = t.clone();
    t2 += "!";
    t2 += &s2;
    println!("{t} {t2} (s2 仍可用: {s2})");

    println!("\n== 4. 拆分家族 ==");
    let csv = "a,b,,c,";
    println!(
        "split(',')              = {:?}",
        csv.split(',').collect::<Vec<_>>()
    );
    println!(
        "split_terminator(',')   = {:?}",
        csv.split_terminator(',').collect::<Vec<_>>()
    );
    println!(
        "split_inclusive(',')    = {:?}",
        csv.split_inclusive(',').collect::<Vec<_>>()
    );
    println!(
        "rsplit(',')             = {:?}",
        csv.rsplit(',').collect::<Vec<_>>()
    );
    println!(
        "splitn(2, ',')          = {:?}",
        csv.splitn(2, ',').collect::<Vec<_>>()
    );
    println!(
        "rsplitn(2, ',')         = {:?}",
        csv.rsplitn(2, ',').collect::<Vec<_>>()
    );
    println!("split_once(',')         = {:?}", csv.split_once(','));
    println!("rsplit_once(',')        = {:?}", csv.rsplit_once(','));
    println!(
        "split([',', 'b'])      = {:?}",
        csv.split([',', 'b']).collect::<Vec<_>>()
    );
    println!(
        "split(闭包)            = {:?}",
        csv.split(|c: char| c.is_ascii_punctuation()).count()
    );
    println!(
        "split(\", \") 多字符分隔 = {:?}",
        "a, b, c".split(", ").collect::<Vec<_>>()
    );
    let text = "  hello \t world\n\n foo  ";
    println!(
        "split_whitespace        = {:?}",
        text.split_whitespace().collect::<Vec<_>>()
    );
    println!(
        "split(' ') 对照         = {:?}",
        "a  b".split(' ').collect::<Vec<_>>()
    );
    println!(
        "split_ascii_whitespace  = {:?}",
        "x\u{3000}y z".split_ascii_whitespace().collect::<Vec<_>>()
    );
    println!(
        "lines                   = {:?}",
        "l1\nl2\r\nl3\n".lines().collect::<Vec<_>>()
    );
    println!("lines(无末尾换行)       = {:?}", "l1\nl2".lines().count());
    println!("split_at(2)             = {:?}", "abcdef".split_at(2));
    println!(
        "chars().rev()           = {}",
        "abc".chars().rev().collect::<String>()
    );
    println!(
        "bytes().sum             = {}",
        "abc".bytes().map(u32::from).sum::<u32>()
    );

    println!("\n== 5. 修剪 trim 家族 ==");
    let t = "  \t xx--yy \n";
    println!(
        "trim={:?} trim_start={:?} trim_end={:?}",
        t.trim(),
        t.trim_start(),
        t.trim_end()
    );
    println!("trim_matches('x')   = {:?}", "xxabcxx".trim_matches('x'));
    println!(
        "trim_start_matches  = {:?}",
        "xxabcxx".trim_start_matches('x')
    );
    println!(
        "trim_end_matches    = {:?}",
        "xxabcxx".trim_end_matches("xx")
    );
    println!(
        "trim_matches(数字)   = {:?}",
        "123abc456".trim_matches(|c: char| c.is_ascii_digit())
    );
    println!("trim_ascii          = {:?}", " \u{3000}ab ".trim_ascii());
    println!(
        "strip_prefix(\"http://\") = {:?} / {:?}",
        "http://a.com".strip_prefix("http://"),
        "ftp://a".strip_prefix("http://")
    );
    println!(
        "strip_suffix(\".rs\")      = {:?}",
        "main.rs".strip_suffix(".rs")
    );
    println!(
        "trim_end_matches 会连续剥多次: {:?}  strip_suffix 只剥一次: {:?}",
        "a.rs.rs".trim_end_matches(".rs"),
        "a.rs.rs".strip_suffix(".rs")
    );

    println!("\n== 6. 查找 ==");
    let hay = "abcabcabc";
    println!("contains(\"ca\")  = {}", hay.contains("ca"));
    println!(
        "starts_with('a') = {} ends_with(\"bc\") = {}",
        hay.starts_with('a'),
        hay.ends_with("bc")
    );
    println!(
        "find(\"bc\")      = {:?} rfind(\"bc\") = {:?} find('z') = {:?}",
        hay.find("bc"),
        hay.rfind("bc"),
        hay.find('z')
    );
    println!("find(|c| c>'b')  = {:?}", hay.find(|c: char| c > 'b'));
    println!("matches(\"bc\").count() = {}", hay.matches("bc").count());
    println!(
        "match_indices(\"bc\")   = {:?}",
        hay.match_indices("bc").collect::<Vec<_>>()
    );
    println!(
        "rmatch_indices(\"bc\")  = {:?}",
        hay.rmatch_indices("bc").collect::<Vec<_>>()
    );
    println!(
        "contains(char::is_numeric) = {}",
        "ab1".contains(char::is_numeric)
    );
    println!("contains(&['x','b'][..]) = {}", hay.contains(['x', 'b']));
    println!(
        "== 比较: {} {} {:?}",
        "a" < "b",
        "Z" < "a",
        "apple".cmp("banana")
    );
    println!(
        "eq_ignore_ascii_case = {}",
        "Hello".eq_ignore_ascii_case("hELLO")
    );

    println!("\n== 7. 替换与大小写 ==");
    println!("replace         = {}", "aaa".replace("a", "bb"));
    println!("replacen(…, 2)  = {}", "aaa".replacen('a', "b", 2));
    println!("replace(char→&str) = {}", "a-b-c".replace('-', "::"));
    println!(
        "to_lowercase    = {} to_uppercase = {}",
        "HeLLo".to_lowercase(),
        "HeLLo".to_uppercase()
    );
    println!(
        "德语 ß 大写     = {} (一个字符变两个)",
        "straße".to_uppercase()
    );
    println!(
        "to_ascii_uppercase = {} (只动 ASCII)",
        "héllo".to_ascii_uppercase()
    );
    let mut m = String::from("Hello");
    m.make_ascii_lowercase();
    println!("make_ascii_lowercase 原地: {m}");
    let title: String = "hello world"
        .split(' ')
        .map(|w| {
            let mut cs = w.chars();
            match cs.next() {
                Some(f) => f.to_uppercase().chain(cs).collect::<String>(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    println!("首字母大写      = {title}");

    println!("\n== 8. parse 与 FromStr ==");
    println!(
        "{:?} {:?} {:?}",
        "42".parse::<i32>(),
        " 42".parse::<i32>(),
        "+7".parse::<i32>()
    );
    println!("{:?}", "300".parse::<u8>());
    println!("{:?}", "".parse::<i32>());
    println!("{:?} {:?}", "3.5".parse::<f64>(), "abc".parse::<f64>());
    println!(
        "{:?} {:?} {:?}",
        "1e3".parse::<f64>(),
        "inf".parse::<f64>(),
        "NaN".parse::<f64>()
    );
    println!("{:?} {:?}", "true".parse::<bool>(), "True".parse::<bool>());
    println!("{:?} {:?}", "x".parse::<char>(), "xy".parse::<char>());
    println!("{:?}", i64::from_str_radix("-ff", 16));
    println!("{:?}", u8::from_str_radix("101", 2));
    println!("{:?}", "42".trim().parse::<u64>().map(|n| n * 2));

    println!("\n== 9. UTF-8 与字节 ==");
    let bytes = vec![0xe4, 0xbd, 0xa0, 0xe5, 0xa5, 0xbd];
    println!("from_utf8 ok  = {:?}", String::from_utf8(bytes.clone()));
    let bad = vec![b'a', 0xff, b'b'];
    println!("from_utf8 err = {:?}", String::from_utf8(bad.clone()));
    match str::from_utf8(&bad) {
        Err(e) => println!(
            "valid_up_to={} error_len={:?} 消息: {e}",
            e.valid_up_to(),
            e.error_len()
        ),
        Ok(_) => unreachable!(),
    }
    println!("from_utf8_lossy = {}", String::from_utf8_lossy(&bad));
    let owned = String::from("hi");
    let raw: Vec<u8> = owned.into_bytes(); // 零拷贝取回 Vec<u8>
    println!("into_bytes = {raw:?}");
    println!(
        "encode_utf16 = {:?}",
        "a😀".encode_utf16().collect::<Vec<_>>()
    );
    println!(
        "as_bytes()[0] = {} ('a' as u8 = {})",
        "abc".as_bytes()[0],
        b'a'
    );

    println!("\n== 10. 转义与调试 ==");
    let raw_str = r#"C:\path "quoted""#;
    println!("原始字符串 r#\"..\"#: {raw_str}");
    println!("escape_debug   = {}", "tab\t\"q\" é\n".escape_debug());
    println!("escape_default = {}", "tab\t\"q\" é\n".escape_default());
    println!("escape_unicode = {}", "aé".escape_unicode());
    let multi = "line1 \
                 line2";
    println!("多行字面量(行尾 \\ 吃掉换行与缩进): {multi}");
    println!("字节串 b\"..\" 类型是 &[u8; N]: {:?}", b"hi");

    println!("\n== 11. Cow / &String / &str 参数 ==");
    fn shout(s: &str) -> usize {
        s.len()
    }
    let owned = String::from("owned");
    println!(
        "&String 自动 deref 到 &str: {} {}",
        shout(&owned),
        shout("lit")
    );
    let lossy = String::from_utf8_lossy(b"ok"); // 合法时借用(Cow::Borrowed), 不分配
    println!(
        "lossy 是借用? {}",
        matches!(lossy, std::borrow::Cow::Borrowed(_))
    );
}
