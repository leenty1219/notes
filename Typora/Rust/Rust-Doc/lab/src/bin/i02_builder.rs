//! # i02_builder：Builder 模式的三种写法
//!
//! 运行：`cargo run -p lab --bin i02_builder`
//!
//! 观察输出：
//! - 第 1 节：非消耗式 builder（`&mut self -> &mut Self`）：可以先配好一半，循环里继续加，
//!   还能 `build()` 多次得到多个产品；
//! - 第 2 节：消耗式 builder（`self -> Self`）：一条链走到底，适合"一次性"配置；
//!   `build()` 返回 `Result`，把校验放在最后；
//! - 第 3 节：用 `Option` 字段 + `ok_or` 实现"必填项"；
//! - 第 4 节：非消耗式 builder 的"临时值"陷阱（用 `let` 绑定修复）。
//!
//! ## 试着改改
//! 1. 把第 2 节开头的 `let ok = ...` 改成 `let ok: Request = ...` 并删掉最后的 `.build()`
//!    → 编译错误 E0308（expected `Request`, found `RequestBuilder`）；
//!    另外试试单独写一行 `RequestBuilder::new("x").retries(1);`（不接收结果）
//!    → 警告 `unused_must_use`：unused `RequestBuilder` that must be used，并显示 `#[must_use = "..."]` 里写的那句话。
//! 2. 在第 2 节之前加 `let rb = RequestBuilder::new("x"); let _a = rb.retries(1); let _b = rb.retries(2);`
//!    → 编译错误 E0382（use of moved value: `rb`；消耗式 builder 的 `self` 已被 move）。
//! 3. 在第 1 节把 `let mut b = PizzaBuilder::new();` 的 `mut` 去掉
//!    → 编译错误 E0596（cannot borrow `b` as mutable, as it is not declared as mutable）。
//! 4. 在第 4 节写 `let p: &mut PizzaBuilder = PizzaBuilder::new().size(10); println!("{:?}", p.build());`
//!    → 编译错误 E0716（temporary value dropped while borrowed）。

use std::fmt;

// ============ 1. 非消耗式 builder：&mut self -> &mut Self ============
// std::process::Command 就是这种风格：cmd.arg("a").arg("b").status()
#[derive(Debug, Clone, PartialEq)]
struct Pizza {
    size: u8,
    toppings: Vec<String>,
    extra_cheese: bool,
}

#[derive(Debug, Default)]
struct PizzaBuilder {
    size: Option<u8>,
    toppings: Vec<String>,
    extra_cheese: bool,
}

impl PizzaBuilder {
    fn new() -> Self {
        Self::default()
    }

    fn size(&mut self, s: u8) -> &mut Self {
        self.size = Some(s);
        self
    }

    // impl Into<String>：调用者可以传 &str 也可以传 String
    fn topping(&mut self, t: impl Into<String>) -> &mut Self {
        self.toppings.push(t.into());
        self
    }

    fn extra_cheese(&mut self, yes: bool) -> &mut Self {
        self.extra_cheese = yes;
        self
    }

    // &self：不消耗 builder，可以反复 build
    fn build(&self) -> Pizza {
        Pizza {
            size: self.size.unwrap_or(9),
            toppings: self.toppings.clone(),
            extra_cheese: self.extra_cheese,
        }
    }
}

// ============ 2. 消耗式 builder：self -> Self，build 返回 Result ============
// 字段只通过 derive(Debug) 打印：编译器的 dead_code 分析故意忽略 Debug 对字段的读取，所以要 allow
#[allow(dead_code)]
#[derive(Debug)]
struct Request {
    url: String,
    retries: u32,
    timeout_ms: u64,
}

#[derive(Debug, PartialEq)]
enum BuildError {
    EmptyUrl,
    TimeoutTooLarge(u64),
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::EmptyUrl => write!(f, "url 不能为空"),
            BuildError::TimeoutTooLarge(ms) => write!(f, "超时 {ms}ms 太大（上限 60000）"),
        }
    }
}

// #[must_use]：忘了接收返回值（比如写成 `b.retries(3);`）会收到编译器警告，
// 因为消耗式 builder 的方法返回的是"新值"，丢掉就白配了。
#[must_use = "builder 方法返回新的 builder，别忘了继续链或调用 build()"]
struct RequestBuilder {
    url: String,
    retries: u32,
    timeout_ms: u64,
}

impl RequestBuilder {
    fn new(url: impl Into<String>) -> Self {
        RequestBuilder {
            url: url.into(),
            retries: 0,
            timeout_ms: 1000,
        }
    }

    fn retries(mut self, n: u32) -> Self {
        self.retries = n;
        self
    }

    fn timeout_ms(mut self, ms: u64) -> Self {
        self.timeout_ms = ms;
        self
    }

    // 校验集中放在 build：这样每个 setter 都能保持简单
    fn build(self) -> Result<Request, BuildError> {
        if self.url.is_empty() {
            return Err(BuildError::EmptyUrl);
        }
        if self.timeout_ms > 60_000 {
            return Err(BuildError::TimeoutTooLarge(self.timeout_ms));
        }
        Ok(Request {
            url: self.url,
            retries: self.retries,
            timeout_ms: self.timeout_ms,
        })
    }
}

// ============ 3. 必填项：Option + ok_or ============
#[allow(dead_code)] // 同上：字段只被 Debug 读取
#[derive(Debug)]
struct Server {
    host: String,
    port: u16,
}

#[derive(Default)]
struct ServerBuilder {
    host: Option<String>,
    port: Option<u16>,
}

impl ServerBuilder {
    fn host(mut self, h: &str) -> Self {
        self.host = Some(h.to_string());
        self
    }
    fn port(mut self, p: u16) -> Self {
        self.port = Some(p);
        self
    }
    fn build(self) -> Result<Server, &'static str> {
        Ok(Server {
            host: self.host.ok_or("缺少必填项 host")?,
            port: self.port.ok_or("缺少必填项 port")?,
        })
    }
}

fn main() {
    println!("== 1. 非消耗式 builder ==");
    let mut b = PizzaBuilder::new();
    b.size(12).topping("蘑菇");
    // 可以在循环/条件里继续配置——这是 &mut self 链的优势
    for t in ["香肠", "青椒"] {
        b.topping(t);
    }
    if true {
        b.extra_cheese(true);
    }
    let p1 = b.build();
    // 同一个 builder 再 build 一次，得到另一个产品
    let p2 = b.size(16).build();
    println!("p1 = {p1:?}");
    println!("p2 = {p2:?}");
    // 也可以一条链走到底，再 build
    let p3 = PizzaBuilder::new().topping("火腿").build();
    println!("p3 = {p3:?}");

    println!("\n== 2. 消耗式 builder + Result ==");
    let ok = RequestBuilder::new("https://example.com")
        .retries(3)
        .timeout_ms(500)
        .build();
    println!("ok  = {ok:?}");
    let bad = RequestBuilder::new("https://example.com")
        .timeout_ms(90_000)
        .build();
    match bad {
        Ok(_) => unreachable!(),
        Err(e) => println!("bad = Err({e})"),
    }
    let empty = RequestBuilder::new("").build();
    println!("empty = {empty:?}");

    println!("\n== 3. 必填项 ==");
    let s = ServerBuilder::default()
        .host("localhost")
        .port(8080)
        .build();
    println!("{s:?}");
    let missing = ServerBuilder::default().host("localhost").build();
    println!("{missing:?}");

    println!("\n== 4. 非消耗式 builder 的临时值陷阱 ==");
    // 错误写法（编译不过，E0716）：
    //   let p: &mut PizzaBuilder = PizzaBuilder::new().size(10);
    //   p.build();
    // 因为 PizzaBuilder::new() 是临时值，语句结束就被丢弃，p 悬空了。
    //
    // 正确写法一：先 let 绑定 builder 本身
    let mut builder = PizzaBuilder::new();
    builder.size(10);
    println!("{:?}", builder.build());
    // 正确写法二：整条链在同一个表达式里 build（临时值活到语句末尾）
    println!("{:?}", PizzaBuilder::new().size(10).build());
}
