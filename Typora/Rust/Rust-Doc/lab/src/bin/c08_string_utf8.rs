//! # c08_string_utf8 —— 为什么 String 不能按下标索引?UTF-8、字节、字符、字形簇
//!
//! 运行:`cargo run -p lab --bin c08_string_utf8`
//!
//! 对应官方:ch08-02 的 Indexing into Strings / Slicing Strings / Iterating over Strings。
//! 对应文档:docs/ch08-collections.md 的「String 与 UTF-8」一节。
//!
//! ## 观察什么
//! - 同一个字符串的三种"长度":字节数 `len()`、码点数 `chars().count()`、字形簇数(std 不提供)。
//! - `&s[a..b]` 的 a、b 必须落在字符边界上,否则 panic。
//! - `String::from_utf8` 对非法字节返回 Err;`from_utf8_lossy` 用 U+FFFD 顶替。
//!
//! ## 试着改改
//! 1. 写 `let c = s[0];`(s 是 String),看 **E0277**:the type `str` cannot be indexed by `{integer}`(`String` 同理)。
//! 2. 把 `&hello[0..3]` 改成 `&hello[0..2]`,运行时 panic:`byte index 2 is not a char boundary`。
//! 3. 把 `from_utf8` 的输入换成合法 UTF-8(去掉 `0xff`),看 `Ok`。
//! 4. 给 `step_graphemes` 再加一个 emoji 家族 "👨‍👩‍👧"(用 ZWJ 连接),数数它有几个 char。

use std::panic::{self, AssertUnwindSafe};

fn main() {
    panic::set_hook(Box::new(|info| {
        println!("   (panic 钩子){}", info.payload_as_str().unwrap_or("?"));
    }));
    step_lengths();
    step_no_index();
    step_slicing();
    step_iterate();
    step_graphemes();
    step_from_utf8();
    step_boundary();
}

fn step_lengths() {
    println!("【步骤 1】同一个字符串的不同「长度」");
    for s in ["Hello", "Здравствуйте", "नमस्ते", "你好"] {
        println!(
            "  {s:<14} 字节 len={:>2}  char 数={:>2}",
            s.len(),
            s.chars().count()
        );
    }
    // 每个 char 占 1~4 字节
    for c in ['a', 'é', '你', '🦀'] {
        println!("  {c} => U+{:04X},UTF-8 占 {} 字节", c as u32, c.len_utf8());
    }
}

fn step_no_index() {
    println!("【步骤 2】为什么不允许 s[0]");
    let hello = String::from("Здравствуйте");
    // let c = hello[0]; // E0277: the type `str` cannot be indexed by `{integer}`
    //
    // 原因 1:s[0] 该返回什么?字节?char?字形簇?—— 语义不明确;
    // 原因 2:Rust 保证索引是 O(1),但"第 n 个字符"在 UTF-8 里需要从头扫描,O(n);
    // 原因 3:'З' 占 2 字节,hello.as_bytes()[0] 只是 'З' 的前半个字节,没有意义。
    println!("  as_bytes()[0..4] = {:?}", &hello.as_bytes()[0..4]);
    println!("  chars().next()  = {:?}", hello.chars().next());
    println!(
        "  chars().nth(3)  = {:?}(第 4 个字符,O(n))",
        hello.chars().nth(3)
    );
    println!("  chars().last()  = {:?}", hello.chars().last());

    // 想要"第 n 个字符起的子串",自己算字节偏移
    let (byte_idx, ch) = hello.char_indices().nth(3).unwrap();
    println!("  第 4 个字符 {ch:?} 的字节偏移 = {byte_idx}");
    println!("  从那里往后切: {}", &hello[byte_idx..]);
}

fn step_slicing() {
    println!("【步骤 3】切片 &s[a..b]:按「字节」范围,边界必须合法");
    let hello = "Здравствуйте";
    println!("  &hello[0..4] = {}", &hello[0..4]); // 每个西里尔字母 2 字节,0..4 恰好 2 个字母
    let r = panic::catch_unwind(AssertUnwindSafe(|| hello[0..1].to_string()));
    println!("  &hello[0..1] => is_err={}", r.is_err());

    // 不想 panic:get 返回 Option;或先 is_char_boundary 检查
    println!("  hello.get(0..1) = {:?}", hello.get(0..1));
    println!("  hello.get(0..2) = {:?}", hello.get(0..2));
    println!(
        "  is_char_boundary(1)={} is_char_boundary(2)={}",
        hello.is_char_boundary(1),
        hello.is_char_boundary(2)
    );

    // 实用:按字符数截断(安全版)
    fn truncate_chars(s: &str, max: usize) -> &str {
        match s.char_indices().nth(max) {
            Some((idx, _)) => &s[..idx],
            None => s,
        }
    }
    println!("  按 3 个字符截断: {}", truncate_chars("你好世界和平", 3));
}

fn step_iterate() {
    println!("【步骤 4】遍历:chars / bytes / char_indices");
    let namaste = "नमस्ते";
    print!("  chars    : ");
    for c in namaste.chars() {
        print!("{c} ");
    }
    println!();
    print!("  bytes    : ");
    for b in namaste.bytes() {
        print!("{b} ");
    }
    println!();
    print!("  char_indices: ");
    for (i, c) in namaste.char_indices() {
        print!("{i}:{c} ");
    }
    println!();
    // 注意第一行:6 个 char(含 4 个"组合记号"),但人眼看到只有 4 个"字"(字形簇)
}

fn step_graphemes() {
    println!("【步骤 5】字形簇(grapheme cluster):std 不提供,要用 unicode-segmentation 等 crate");
    // 'é' 可以是 1 个码点(U+00E9),也可以是 'e' + 组合重音符(U+0065 U+0301)
    let precomposed = "\u{00E9}";
    let decomposed = "e\u{0301}";
    println!(
        "  预组合 {precomposed} len={} chars={};分解 {decomposed} len={} chars={}",
        precomposed.len(),
        precomposed.chars().count(),
        decomposed.len(),
        decomposed.chars().count()
    );
    println!("  它们看起来一样,但 == 比较: {}", precomposed == decomposed);
    println!(
        "  (想按「用户感知的字符」处理:unicode-segmentation;想做规范化比较:unicode-normalization)"
    );
    // 一个"国旗" emoji = 两个区域指示符码点
    let flag = "🇨🇳";
    println!(
        "  国旗 {flag}:chars={} len={}",
        flag.chars().count(),
        flag.len()
    );
}

fn step_from_utf8() {
    println!("【步骤 6】字节 <-> 字符串");
    // 字节转 String:校验 UTF-8
    let ok = String::from_utf8(vec![228, 189, 160, 229, 165, 189]); // "你好"
    println!("  from_utf8(合法)   = {ok:?}");

    let bad = vec![b'h', b'i', 0xff, b'!'];
    match String::from_utf8(bad.clone()) {
        Ok(s) => println!("  意外成功 {s}"),
        Err(e) => {
            // 出错时 e 里还保留着原来的字节,可以 into_bytes() 拿回来
            println!("  from_utf8(非法)   = Err({e})");
            println!(
                "  e.utf8_error().valid_up_to() = {}",
                e.utf8_error().valid_up_to()
            );
        }
    }
    // from_utf8_lossy:非法字节 => U+FFFD,返回 Cow<str>
    println!("  from_utf8_lossy   = {}", String::from_utf8_lossy(&bad));

    // 借用版:std::str::from_utf8 不分配,返回 &str
    let slice: &[u8] = b"hello";
    println!("  str::from_utf8    = {:?}", std::str::from_utf8(slice));

    // 字节字符串字面量 b"..." 的类型是 &[u8; N]
    let bs = b"rust\n";
    println!("  b\"rust\\n\" = {bs:?}");
    println!("  b'A' = {} (u8 字面量)", b'A');
}

fn step_boundary() {
    println!("【步骤 7】安全地「向下取整到字符边界」");
    let s = "a你b";
    // 手写:往前找最近的边界
    fn floor_boundary(s: &str, mut i: usize) -> usize {
        if i >= s.len() {
            return s.len();
        }
        while !s.is_char_boundary(i) {
            i -= 1;
        }
        i
    }
    for i in 0..=5 {
        println!("  floor_boundary({i}) = {}", floor_boundary(s, i));
    }
    // 标准库新版本里有 str::floor_char_boundary,见 docs 里的说明
    println!(
        "  std 版 floor_char_boundary(2) = {}",
        s.floor_char_boundary(2)
    );
}
