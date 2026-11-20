//! # c04_slices_strings：切片、&str / String / &String / Box<str>、UTF-8 初探
//!
//! 运行：`cargo run -p lab --bin c04_slices_strings`
//!
//! ## 观察什么
//! - 字符串切片 `&s[a..b]` 的下标是「字节」下标，且必须落在字符边界上。
//! - 中文每个字 3 字节：`"你好".len() == 6`，`chars().count() == 2`。
//! - `&str` 是「胖指针」（指针 + 长度）：`size_of::<&str>() == 16`。
//! - `first_word` 返回切片后，原 String 被「冻结」——切片存活期间不能 `clear()`。
//! - 数组切片 `&[T]` / `&mut [T]` 与字符串切片是同一个概念。
//!
//! ## 试着改改
//! 1. 步骤 3：把 `&s[0..1]` 的 `s` 换成 "你好"，运行会 panic（byte index 1 is not a char boundary）。
//! 2. 步骤 4：写 `let c = s[0];`（s 是 String）→ E0277（the type `str` cannot be indexed by `{integer}`）。
//! 3. 步骤 2：在 `let word = first_word(&s);` 之后 `s.clear();` 再 `println!("{word}")` → E0502。
//! 4. 步骤 7：把 `&mut arr[1..3]` 之后再读 `arr` 并同时用切片 → E0502。
//! 5. 步骤 1：尝试 `let x: &str = String::from("a");`（缺 &）→ E0308（mismatched types）。

use std::rc::Rc;

fn step(n: u32, title: &str) {
    println!("\n── 步骤 {n}：{title} ──");
}

/// 返回第一个单词。参数用 &str（而不是 &String）：更通用，既能传 &String 也能传字面量/切片。
fn first_word(s: &str) -> &str {
    // as_bytes 拿到字节视图；遇到空格（字节 b' '）就截断
    for (i, &b) in s.as_bytes().iter().enumerate() {
        if b == b' ' {
            return &s[..i];
        }
    }
    s
}

/// 对数组切片求和：参数写 &[i32]，Vec / 数组 / 子切片 都能传进来。
fn sum(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

/// 原地修改：参数是 &mut [i32]。
fn double_all(xs: &mut [i32]) {
    for x in xs.iter_mut() {
        *x *= 2;
    }
}

fn main() {
    println!("=== 切片与字符串 ===");

    step(1, "String、&str、&String、Box<str> 一次看清");
    let literal: &'static str = "字面量"; // 存放在可执行文件的只读数据段，是 &'static str
    let owned: String = String::from("拥有所有权的字符串"); // 堆上，可增长
    let borrowed_string: &String = &owned; // 对 String 的引用
    let slice: &str = &owned[..]; // 对堆数据的「视图」；&String 会自动转成 &str
    let boxed: Box<str> = owned.clone().into_boxed_str(); // 堆上、不可增长、没有 capacity 字段
    let rc_str: Rc<str> = Rc::from("多个所有者共享的只读字符串");
    println!("  &'static str    : {literal}");
    println!("  String          : {owned}");
    println!("  &String         : {borrowed_string}");
    println!("  &str(切片)       : {slice}");
    println!("  Box<str>        : {boxed}");
    println!("  Rc<str>         : {rc_str}");
    println!(
        "  size_of: &str={} String={} &String={} Box<str>={} Rc<str>={}",
        size_of::<&str>(),
        size_of::<String>(),
        size_of::<&String>(),
        size_of::<Box<str>>(),
        size_of::<Rc<str>>()
    );
    println!(
        "  → &str / Box<str> / Rc<str> 都是 16 字节「胖指针」（地址+长度）；String 是 24（地址+长度+容量）；&String 只是 8 字节普通指针"
    );

    step(2, "first_word：返回切片，原 String 被冻结");
    let mut s = String::from("hello world");
    let word = first_word(&s);
    // s.clear(); // ← 取消注释 → E0502：下一行还要用 word，此时不能可变借用 s
    println!(
        "  第一个单词 = {word:?}（切片存活期间 s 被「冻结」，Rust 帮你避免了「索引失效」类 bug）"
    );
    s.clear(); // word 已经用完（NLL），现在可以清空
    println!("  清空后 s = {s:?}，长度 {}", s.len());
    println!("  传字面量也行：{:?}", first_word("rust is fun"));

    step(3, "字符串切片：字节下标，必须在字符边界");
    let en = String::from("hello world");
    println!(
        "  &en[0..5] = {:?}, &en[6..] = {:?}, &en[..5] = {:?}, &en[..] = {:?}",
        &en[0..5],
        &en[6..],
        &en[..5],
        &en[..]
    );
    let zh = "你好，世界";
    println!(
        "  {zh:?}: len(字节) = {}, chars().count() = {}",
        zh.len(),
        zh.chars().count()
    );
    println!("  &zh[0..3] = {:?}（正好一个汉字 3 字节）", &zh[0..3]);
    // println!("{}", &zh[0..1]); // ← panic: byte index 1 is not a char boundary
    println!(
        "  zh.get(0..1) = {:?}（get 是不会 panic 的版本，返回 Option）",
        zh.get(0..1)
    );
    println!("  zh.get(0..3) = {:?}", zh.get(0..3));
    println!(
        "  is_char_boundary(1) = {}, is_char_boundary(3) = {}",
        zh.is_char_boundary(1),
        zh.is_char_boundary(3)
    );

    step(4, "为什么 String 不能用 s[0] 索引？");
    println!("  原因 1：下标是字节还是字符？UTF-8 变长（1~4 字节），s[i] 的含义有歧义；");
    println!(
        "  原因 2：O(1) 下标无法保证拿到「一个字符」；原因 3：「字」还可能由多个 char 组合（如 emoji 家庭）。"
    );
    let word = "Нет"; // 西里尔字母，每个 2 字节
    println!("  \"{word}\" bytes = {:?}", word.as_bytes());
    println!(
        "  \"{word}\" chars = {:?}",
        word.chars().collect::<Vec<_>>()
    );
    for (i, c) in "a你b".char_indices() {
        print!("  字节偏移 {i} → {c}");
    }
    println!();
    println!(
        "  取第 n 个字符：zh.chars().nth(1) = {:?}",
        zh.chars().nth(1)
    );
    println!("  要「用户感知的字符」（grapheme）需要社区库 unicode-segmentation，标准库不含");
    println!(
        "  find 返回的是字节偏移：zh.find('世') = {:?}",
        zh.find('世')
    );

    step(5, "各种转换（背下来比查表快）");
    let from_lit: String = "abc".to_string(); // 最常见
    let _a: String = "abc".to_owned(); // 语义「拿到拥有的版本」
    let _b: String = String::from("abc");
    let _c: String = "abc".into(); // 需要类型标注才能推断目标类型
    let d: String = format!("{}-{}", "a", 1);
    println!("  to_string/to_owned/from/into/format! 都能得到 String：{from_lit} {d}");
    let as_str1: &str = &from_lit; // deref coercion
    let as_str2: &str = from_lit.as_str(); // 显式
    println!("  String → &str：{as_str1} {as_str2}");
    let bytes = from_lit.clone().into_bytes();
    println!(
        "  String → Vec<u8>：{bytes:?}；Vec<u8> → String：{:?}",
        String::from_utf8(bytes.clone())
    );
    println!(
        "  非法 UTF-8：{:?}",
        String::from_utf8(vec![0xff, 0xfe]).is_err()
    );
    println!(
        "  from_utf8_lossy 替换成 �：{}",
        String::from_utf8_lossy(&[b'h', 0xff, b'i'])
    );

    step(6, "数组切片 &[T]：和字符串切片同一个概念");
    let a = [1, 2, 3, 4, 5];
    let v = vec![10, 20, 30, 40];
    println!(
        "  a = {a:?}, &a[1..3] = {:?}, &a[..2] = {:?}, &a[3..] = {:?}",
        &a[1..3],
        &a[..2],
        &a[3..]
    );
    println!(
        "  sum(&a) = {}, sum(&v) = {}, sum(&a[1..4]) = {}（数组/Vec/子切片通吃）",
        sum(&a),
        sum(&v),
        sum(&a[1..4])
    );
    println!("  &[i32] 大小 = {} 字节（指针+长度）", size_of::<&[i32]>());
    println!(
        "  常用方法：first={:?} last={:?} len={} v.is_empty()={} contains(3)={}",
        a.first(),
        a.last(),
        a.len(),
        v.is_empty(),
        a.contains(&3)
    );
    println!(
        "  get 越界返回 None：a.get(10) = {:?}；a[10] 会 panic",
        a.get(10)
    );
    if let [first, .., last] = &a[..] {
        println!("  切片模式匹配：first = {first}, last = {last}");
    }
    println!("  split_at(2) = {:?}", a.split_at(2));
    println!("  windows(2) = {:?}", a.windows(2).collect::<Vec<_>>());
    println!("  chunks(2)  = {:?}", a.chunks(2).collect::<Vec<_>>());

    step(7, "可变切片 &mut [T]");
    let mut arr = [1, 2, 3, 4, 5];
    double_all(&mut arr[1..4]); // 只改中间三个
    println!("  只翻倍 [1..4]：{arr:?}");
    arr.reverse();
    println!("  reverse：{arr:?}");
    arr[..3].sort();
    println!("  前三个排序：{arr:?}");
    arr.swap(0, 4);
    println!("  swap(0,4)：{arr:?}");
    let (l, r) = arr.split_at_mut(2);
    l[0] += r[0];
    println!("  split_at_mut 后互相读写：{arr:?}");

    step(
        8,
        "切片的最大价值：函数参数应该用 &str / &[T]，而不是 &String / &Vec<T>",
    );
    let owned_vec = vec![1, 2, 3];
    println!(
        "  clippy 有一条 ptr_arg 警告就是提醒这件事。&Vec<i32> 参数只能接 Vec，&[i32] 能接数组、Vec、切片。"
    );
    println!("  sum(&owned_vec) = {}", sum(&owned_vec));

    println!("\n=== 结束 ===");
}
