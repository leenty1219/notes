//! # c10_lifetime_struct：结构体 / 枚举 / impl / trait / 迭代器里的生命周期
//!
//! 运行：`cargo run -p lab --bin c10_lifetime_struct`
//!
//! 观察：含引用的结构体不能比它借用的数据活得更久；`impl<'a> Foo<'a>` 里 `'a` 要写两遍（声明 + 使用）。
//!
//! ## 试着改改
//! 1. 在 `[步骤1]` 里把 `novel` 提前 `drop(novel)` 再使用 `excerpt`：E0505（借用期间不能 move）。
//! 2. 去掉 `struct Excerpt<'a>` 中的 `<'a>`：E0261（未声明的生命周期）。
//! 3. 写 `struct Bad { s: &str }`：E0106（缺少生命周期说明符）。
//! 4. 把 `impl Iterator for Tokens` 里的 `type Item = Token<'a>` 改成借用 `&str`（不写 `'a`）：报错 `associated type Iterator::Item is declared without lifetime parameters`，说明“迭代器不能借用自己”。
//!

use std::fmt;

// ---------- 结构体 ----------
#[derive(Debug)]
struct Excerpt<'a> {
    part: &'a str, // 只借不拥有；Excerpt 不能活得比 part 指向的数据久
}

// impl 头：<'a> 是声明，Excerpt<'a> 是使用。
impl<'a> Excerpt<'a> {
    /// 省略规则 3：有 &self，返回值的生命周期 = self 的借用生命周期（不是 'a！）。
    fn level(&self) -> i32 {
        3
    }
    /// 省略规则 3 的结果：返回值绑定到 &self 的借用上。
    fn announce(&self, announcement: &str) -> &str {
        println!("  请注意：{announcement}");
        self.part
    }
    /// 想让返回值活得和原始数据一样久（而不是只和 &self 一样久）：显式写 'a。
    fn part_long(&self) -> &'a str {
        self.part
    }
}

/// 不想写 'a 时可以用匿名生命周期 `'_`：表示“这里有个生命周期，但我不想起名”。
impl fmt::Display for Excerpt<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "「{}」", self.part)
    }
}

// ---------- 枚举 ----------
#[derive(Debug)]
enum Token<'a> {
    Word(&'a str),
    Number(i64),
    End,
}

// ---------- 迭代器：返回的元素借自源字符串，而不是借自迭代器 ----------
struct Tokens<'a> {
    rest: &'a str,
}
impl<'a> Tokens<'a> {
    fn new(src: &'a str) -> Self {
        Tokens { rest: src }
    }
}
impl<'a> Iterator for Tokens<'a> {
    type Item = Token<'a>; // 必须写出 'a：Item 借自 src，与 &mut self 无关
    fn next(&mut self) -> Option<Token<'a>> {
        let s = self.rest.trim_start();
        if s.is_empty() {
            self.rest = s;
            return None;
        }
        let end = s.find(char::is_whitespace).unwrap_or(s.len());
        let (tok, rest) = s.split_at(end);
        self.rest = rest;
        Some(match tok.parse::<i64>() {
            Ok(n) => Token::Number(n),
            Err(_) if tok == "." => Token::End,
            Err(_) => Token::Word(tok),
        })
    }
}

// ---------- 带生命周期参数的 trait ----------
trait Parse<'a>: Sized {
    fn parse(src: &'a str) -> Option<Self>;
}
#[derive(Debug)]
struct KeyValue<'a> {
    key: &'a str,
    value: &'a str,
}
impl<'a> Parse<'a> for KeyValue<'a> {
    fn parse(src: &'a str) -> Option<Self> {
        let (key, value) = src.split_once('=')?;
        Some(KeyValue {
            key: key.trim(),
            value: value.trim(),
        })
    }
}

// ---------- 多个生命周期的结构体 ----------
/// 两个引用来自不同来源时，用两个生命周期，才允许它们各自独立结束。
struct Pair<'a, 'b> {
    left: &'a str,
    right: &'b str,
}
impl<'a, 'b> Pair<'a, 'b> {
    fn left(&self) -> &'a str {
        self.left
    }
}

fn main() {
    println!("[步骤1] 结构体借用一段字符串");
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect("找不到 '.'");
    let excerpt = Excerpt {
        part: first_sentence,
    };
    println!("  excerpt = {excerpt}  level = {}", excerpt.level());
    println!("  announce 返回 {}", excerpt.announce("开始朗读"));

    println!("[步骤2] part_long 返回的引用可以比 excerpt 本身活得久");
    let long_lived: &str;
    {
        let tmp_excerpt = Excerpt { part: &novel[..4] };
        long_lived = tmp_excerpt.part_long(); // 'a = novel 的借用
    } // tmp_excerpt 没了，但 long_lived 借自 novel，仍有效
    println!("  long_lived = {long_lived}");
    // 如果 part_long 返回的是 &self.part（绑定 &self），上面这段会 E0597。

    println!("[步骤3] 枚举里的引用 + 自定义迭代器");
    let src = String::from("add 12 apples and 3 pears .");
    let tokens: Vec<Token> = Tokens::new(&src).collect();
    println!("  tokens = {tokens:?}");
    let words: Vec<&str> = Tokens::new(&src)
        .filter_map(|t| {
            if let Token::Word(w) = t {
                Some(w)
            } else {
                None
            }
        })
        .collect();
    println!("  只取单词 = {words:?}（collect 之后迭代器已销毁，引用仍有效）");
    let total: i64 = Tokens::new(&src)
        .map(|t| if let Token::Number(n) = t { n } else { 0 })
        .sum();
    println!(
        "  数字之和 = {total}，是否出现结束符 = {}",
        Tokens::new(&src).any(|t| matches!(t, Token::End))
    );

    println!("[步骤4] trait Parse<'a>");
    let kv = KeyValue::parse("name = Ferris").unwrap();
    println!("  {kv:?} -> key={} value={}", kv.key, kv.value);

    println!("[步骤5] 两个独立生命周期");
    let a = String::from("A-long-lived");
    let left;
    {
        let b = String::from("B-short");
        let p = Pair {
            left: &a,
            right: &b,
        };
        left = p.left(); // 返回 &'a str，与 b 无关
        println!("  内部 right = {}", p.right);
    }
    println!("  外部仍可用 left = {left}");
}
