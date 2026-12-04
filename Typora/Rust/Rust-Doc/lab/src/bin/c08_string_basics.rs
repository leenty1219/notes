//! # c08_string_basics —— String 与 &str:创建、拼接、format!、容量
//!
//! 运行:`cargo run -p lab --bin c08_string_basics`
//!
//! 对应官方:ch08-02 Storing UTF-8 Encoded Text with Strings(Defining / Creating / Updating)。
//! 对应文档:docs/ch08-collections.md 的「String」一节。
//!
//! ## 观察什么
//! - `String`(拥有、可增长、堆上)与 `&str`(借用的视图)的关系。
//! - `s1 + &s2` 之后 `s1` 被 move 走了,`s2` 还在;`format!` 则谁都不 move。
//! - 在循环里 `push_str` 与 `format!` 重复拼接的差别(容量复用)。
//!
//! ## 试着改改
//! 1. 在 `step_plus` 里 `let s3 = s1 + &s2;` 之后再 `println!("{s1}")`,
//!    编译器报 **E0382**(borrow of moved value)。
//! 2. 把 `s1 + &s2` 改成 `s1 + s2`,报 **E0308**(期望 `&str`,得到 `String`)。
//! 3. 写 `"hello" + "world"`,报 **E0369**(两个 &str 不能相加,`+` 的左边必须是 String)。
//! 4. 把 `String::with_capacity(5)` 的容量改成 0 或 100,观察 `capacity()` 的变化轨迹。

fn main() {
    step_create();
    step_update();
    step_plus();
    step_format();
    step_capacity();
    step_str_vs_string();
}

fn step_create() {
    println!("【步骤 1】创建 String");
    let a = String::new(); // 空的
    let b = "initial contents".to_string(); // 任何实现 Display 的类型都有 to_string
    let c = String::from("initial contents"); // 和上面等价,风格不同
    let d: String = "slice".into(); // Into<String>,常用于函数参数转换
    let e = 42.to_string();
    let f = 2.5_f64.to_string();
    println!("  new={a:?} to_string={b:?} from={c:?} into={d:?} 数字={e} 浮点={f}");

    // 字符串字面量本身是 &'static str,硬编码在二进制里
    let lit: &'static str = "我是字面量";
    println!("  字面量 {lit},len(字节)={}", lit.len());

    // 多语言都能直接放:String 是 UTF-8
    let hello = [
        "السلام عليكم",
        "Dobrý den",
        "Hello",
        "שלום",
        "नमस्ते",
        "こんにちは",
        "안녕하세요",
        "你好",
        "Olá",
        "Здравствуйте",
    ];
    println!("  {}", hello.join(" | "));
}

fn step_update() {
    println!("【步骤 2】增长:push_str / push / += / insert");
    let mut s = String::from("foo");
    s.push_str("bar"); // 追加 &str,不拿走所有权
    s.push('!'); // 追加单个 char
    println!("  push_str + push: {s}");

    let tail = String::from("-tail");
    s.push_str(&tail); // &String 自动 deref 成 &str
    println!("  tail 仍可用: {tail}");

    s += "?"; // += 等价于 push_str
    println!("  +=: {s}");

    s.insert(0, '>'); // 在字节位置插入 char
    s.insert_str(1, "> "); // 插入 &str
    println!("  insert / insert_str: {s}");

    // 缩短
    let popped = s.pop(); // 弹出最后一个 char
    let removed = s.remove(0); // 删掉指定字节位置的 char 并返回
    s.truncate(8); // 截断到 8 字节(必须在字符边界上,否则 panic)
    println!("  pop={popped:?} remove={removed:?} truncate(8)={s:?}");
    s.clear();
    println!("  clear 后: {s:?} is_empty={}", s.is_empty());
}

fn step_plus() {
    println!("【步骤 3】用 + 拼接(以及它为什么会 move 左边)");
    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    // 签名近似 fn add(self, other: &str) -> String
    // - 左边按值传入(move):复用 s1 的缓冲区,追加 s2 的内容,再原样交回,省一次分配
    // - 右边必须是 &str:&s2 是 &String,靠 deref 强制转换自动变成 &str
    let s3 = s1 + &s2;
    // println!("{s1}"); // E0382:s1 已被 move
    println!("  s3 = {s3},s2 仍可用 = {s2}");

    // 多个 + 连起来很难看:"a" + "-" + ... 左边必须是 String
    let t1 = String::from("tic");
    let t2 = String::from("tac");
    let t3 = String::from("toe");
    let s = t1 + "-" + &t2 + "-" + &t3; // t1 被 move,t2、t3 仍可用
    println!("  链式 +: {s}");
}

fn step_format() {
    println!("【步骤 4】format! 与 push_str 的取舍");
    let t1 = String::from("tic");
    let t2 = String::from("tac");
    let t3 = String::from("toe");
    // format! 与 println! 用同样的格式化语法,但返回 String,且不拿走任何参数所有权
    let s = format!("{t1}-{t2}-{t3}");
    println!("  format!: {s}(t1 仍可用:{t1})");

    // 循环拼接:反复 format! 会每次新分配;更好的是一个 String 反复 push_str / write!
    let mut out = String::new();
    for i in 1..=5 {
        use std::fmt::Write; // 让 String 支持 write!/writeln!(注意:不是 std::io::Write)
        write!(out, "[{i}]").unwrap(); // 写入 String 不会失败,但 API 返回 Result
    }
    println!("  write! 到 String: {out}");

    // 数量已知时可以 collect / join:一次分配
    let joined: String = (1..=5).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
    println!("  join: {joined}");
    let concat: String = ["a", "b", "c"].concat();
    println!("  concat: {concat}");
    let from_chars: String = ['R', 'u', 's', 't'].iter().collect();
    println!("  collect chars: {from_chars}");
    let rep = "ab".repeat(3);
    println!("  repeat: {rep}");
}

fn step_capacity() {
    println!("【步骤 5】String 的 len / capacity(和 Vec<u8> 一样)");
    let mut s = String::with_capacity(5);
    println!("  with_capacity(5): len={} cap={}", s.len(), s.capacity());
    s.push_str("12345");
    println!("  塞满 5 字节     : len={} cap={}", s.len(), s.capacity());
    s.push('6'); // 超出容量 => 重新分配
    println!(
        "  再放 1 字节     : len={} cap={}(扩容了)",
        s.len(),
        s.capacity()
    );
    s.shrink_to_fit();
    println!("  shrink_to_fit   : len={} cap={}", s.len(), s.capacity());

    // len() 是"字节数",不是"字符数"
    let zh = String::from("你好");
    println!(
        "  \"你好\" len={}(字节) chars().count()={}",
        zh.len(),
        zh.chars().count()
    );
}

fn step_str_vs_string() {
    println!("【步骤 6】&str 与 String 的互转、函数参数怎么写");
    fn shout(s: &str) -> String {
        // 参数写 &str:既能传 &String,也能传字面量,也能传切片
        s.to_uppercase()
    }
    let owned = String::from("hello");
    let lit = "world";
    println!("  {} {} {}", shout(&owned), shout(lit), shout(&owned[1..3]));

    // &str -> String:to_string() / to_owned() / String::from() / into()
    // String -> &str:&s / s.as_str() / &s[..]
    let s: String = lit.to_owned();
    let r: &str = s.as_str();
    println!("  往返: {r}");

    // 需要"拿走所有权"的函数,参数写 impl Into<String> 让调用者省事
    fn greet(name: impl Into<String>) -> String {
        let mut n: String = name.into();
        n.insert_str(0, "Hi, ");
        n
    }
    println!("  {} / {}", greet("Ann"), greet(String::from("Bob")));

    // 比较:String 与 &str 可以直接 == 比较
    println!("  String == &str ? {}", owned == "hello");
}
