//! # c10_lifetime_impl_trait_object：`dyn Trait + 'a`、`impl Trait + '_`、`T: 'a`、`T: 'static`、`'a: 'b`
//!
//! 运行：`cargo run -p lab --bin c10_lifetime_impl_trait_object`
//!
//! 观察：trait 对象和泛型参数也有“寿命”，写法是 `+ 'a` 或 `T: 'a`。
//!
//! ## 试着改改
//! 1. 把 `Logger<'a>` 里的 `Box<dyn Fn(&str) + 'a>` 改成 `Box<dyn Fn(&str)>`，再放进借用局部变量的闭包：E0597（`Box<dyn ..>` 默认 `+ 'static`，编译器会明说 object lifetime defaults）。
//! 2. 去掉 `Holder<'a, T>` 里的 `T: 'a`：仍能编译（现代编译器自动推断 `&'a T` 蕴含 `T: 'a`，RFC 2093）；E0309/E0310 现在只在别的场景出现，见 ch10-lifetimes.md。
//! 3. 把 `needs_static::<String>` 的实参换成 `&String`（借用局部变量）：E0597。
//! 4. 去掉 `longer_than` 里的 `where 'a: 'b`：`lifetime may not live long enough`（返回 a 需要 'a 比 'b 长）。
//!

use std::fmt::Debug;

// ---------- Box<dyn Trait + 'a> ----------
trait Handler {
    fn handle(&self, msg: &str) -> String;
}
struct Prefix<'a>(&'a str); // 借用外部字符串的 handler
impl Handler for Prefix<'_> {
    fn handle(&self, msg: &str) -> String {
        format!("{}{}", self.0, msg)
    }
}

/// 没写生命周期时 `Box<dyn Handler>` == `Box<dyn Handler + 'static>`：里面不能有短命借用。
fn make_static() -> Box<dyn Handler> {
    struct Plain;
    impl Handler for Plain {
        fn handle(&self, m: &str) -> String {
            m.to_uppercase()
        }
    }
    Box::new(Plain)
}

/// 想装带借用的实现者，要显式写 `+ 'a`。
fn make_borrowing<'a>(p: &'a str) -> Box<dyn Handler + 'a> {
    Box::new(Prefix(p))
}

/// 带有借用闭包的结构体：`Box<dyn Fn + 'a>`。
struct Logger<'a> {
    sink: Box<dyn Fn(&str) + 'a>,
}
impl<'a> Logger<'a> {
    fn new(f: impl Fn(&str) + 'a) -> Self {
        Logger { sink: Box::new(f) }
    }
    fn log(&self, m: &str) {
        (self.sink)(m)
    }
}

// ---------- impl Trait + '_ （返回借用 self 的迭代器）----------
struct Bag {
    items: Vec<String>,
}
impl Bag {
    /// 返回的迭代器借用 self，所以必须说明：`+ '_`（2024 版里对“参数里出现的生命周期”会自动捕获，
    /// 但写上 '_ 更清楚，也兼容旧版本）。
    fn long_items(&self, min: usize) -> impl Iterator<Item = &String> + '_ {
        self.items.iter().filter(move |s| s.len() >= min)
    }
}

// ---------- T: 'a  与  T: 'static ----------
/// “T 里面如果有引用，这些引用至少活 'a”。
struct Holder<'a, T: 'a> {
    value: &'a T,
}

/// `T: 'static` 的意思是：T 不含任何短命借用——**不是**“T 必须永远活着”。
fn needs_static<T: 'static + Debug>(t: T) -> Box<dyn Debug> {
    Box::new(t) // Box<dyn Debug> 默认 + 'static，所以需要 T: 'static
}

fn assert_static<T: 'static>() {}

// ---------- 'a: 'b ----------
/// `'a: 'b` 读作“'a 至少和 'b 一样长”（'a outlives 'b）。
/// 当一个泛型结构里同时有 `&'a T` 和 `&'b U`，并要把前者放进后者时，才需要把关系写出来。
fn store<'long: 'short, 'short>(sink: &mut Vec<&'short str>, s: &'long str) {
    sink.push(s); // 'long 可以缩成 'short，所以能放进 Vec<&'short str>
}

fn longer_than<'a, 'b>(a: &'a str, b: &'b str) -> &'b str
where
    'a: 'b,
{
    if a.len() > b.len() { a } else { b }
}

fn main() {
    println!("[步骤1] Box<dyn Handler> 默认 'static");
    let h = make_static();
    println!("  {}", h.handle("abc"));

    println!("[步骤2] Box<dyn Handler + 'a>：装下借用局部数据的实现");
    let prefix = String::from("[log] ");
    let bh = make_borrowing(&prefix);
    println!("  {}", bh.handle("启动"));
    drop(bh); // 必须先丢掉 bh，才能丢掉 prefix（否则 E0505）
    drop(prefix);

    println!("[步骤3] 结构体里的 Box<dyn Fn + 'a>");
    let tag = String::from("⚡");
    let counter = std::cell::Cell::new(0);
    {
        let logger = Logger::new(|m| {
            counter.set(counter.get() + 1);
            println!("  {tag} {m}");
        });
        logger.log("一");
        logger.log("二");
    }
    println!("  闭包调用次数 = {}", counter.get());

    println!("[步骤4] impl Iterator + '_");
    let bag = Bag {
        items: vec!["a".into(), "abcd".into(), "xyz".into()],
    };
    println!("  长度>=3 的 = {:?}", bag.long_items(3).collect::<Vec<_>>());

    println!("[步骤5] T: 'a / T: 'static");
    let n = 5;
    let hld = Holder { value: &n };
    println!("  Holder.value = {}", hld.value);
    println!(
        "  needs_static(String)  = {:?}",
        needs_static(String::from("owned"))
    );
    println!(
        "  needs_static(&'static str) = {:?}",
        needs_static("literal")
    );
    assert_static::<String>();
    assert_static::<&'static str>();
    assert_static::<Vec<Box<dyn Fn()>>>();
    println!("  String / &'static str / Vec<Box<dyn Fn()>> 都满足 'static");
    // assert_static::<&String>() 在局部变量上用 => 不满足

    println!("[步骤6] 'a: 'b");
    let base = String::from("base-long-lived");
    let mut sink: Vec<&str> = Vec::new();
    store(&mut sink, &base);
    store(&mut sink, "字面量 'static");
    println!("  sink = {sink:?}");
    let outer = String::from("outer-string");
    {
        let inner = String::from("in");
        println!("  longer_than = {}", longer_than(&outer, &inner));
    }
}
