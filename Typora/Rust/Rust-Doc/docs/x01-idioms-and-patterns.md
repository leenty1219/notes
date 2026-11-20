# x01 · 社区惯用法与反模式（Idioms & Anti-patterns）

> 对应官方：[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) ｜ [Rust Design Patterns](https://rust-unofficial.github.io/patterns/) ｜ [Clippy lint 索引](https://rust-lang.github.io/rust-clippy/master/index.html)
>
> 配套演示（每节末尾都标了对应的 bin）：
> - `cargo run -p lab --bin i21_antipatterns`（反模式陈列馆，反例和正例并排输出）
> - `cargo run -p lab --bin i09_naming_conventions`（命名约定一次看全）
> - `cargo run -p lab --bin p08_todo_cli`（一个完整小程序，同时用到 trait 注入和错误枚举）
>
> 难度：进阶　阅读时间：约 90 分钟（当"查字典"用，不用从头读到尾）

这一章回答三个问题：

1. **社区里大家怎么写 Rust？** 命名、构造、转换、参数这些地方有约定俗成的写法。
2. **哪些写法看起来没错、实际是坑？** 每个反模式都给出它对应的 clippy lint，能让编译器或 `cargo clippy` 替你发现。
3. **什么时候不该套用这个模式？** 每个惯用法后面都写了"别用的时候"，避免为了模式而模式。

> 版本说明：本机是 `rustc 1.97.1` 和 `clippy 0.1.97`（Homebrew，没有 rustup）。本章所有 Rust 代码块都用 `rustdoc --edition 2024 --test` 验证能编译。lint 名称、组别、默认级别取自 `clippy-driver -W help`；"某段代码会触发某 lint"这类说法，是把代码放进单独的 scratch crate 跑 `cargo clippy` 看到的。

## 本章你会学到

- 标准库和 `api-guidelines` 里的命名前缀：`as_` / `to_` / `into_` / `is_` / `with_` / `try_` / `from_` 各自的代价约定
- 十几个常用惯用法：newtype、builder、typestate、RAII 守卫、转换 trait、参数类型选择、`Cow`、`mem::take`、`let-else`、`#[must_use]`
- 状态机、回调、依赖注入、错误类型这些"设计层"的写法
- 常见反模式：`clone` 应付借用检查、`Rc<RefCell<_>>` 满天飞、`Deref` 假装继承、stringly typed、布尔参数、库里的 `unwrap`
- 每个反模式对应的 clippy lint，以及它默认是否开启
- 半年后会踩的坑：`#[non_exhaustive]`、sealed trait、semver 的破坏性变更

## 怎么读这一章

每个惯用法固定四个部分：

- **问题**：什么场景下会遇到这件事
- **惯用写法**：社区通用的做法，代码可编译
- **反模式**：常见的错误写法，标明哪个 clippy lint 会抓它
- **别用的时候**：这个模式会带来什么代价

> 🧠 对比：C++ 里"命名约定"靠团队文档，Rust 靠 API Guidelines 和标准库统一。你读一个 crate 的方法名，就能大致猜到它的开销：`as_` 是免费的借用，`to_` 会分配，`into_` 会吃掉 `self`。

---

## 1. 命名约定（Naming）

**问题**：一个方法叫 `to_vec` 还是 `into_vec`，区别是什么？调用方要不要担心开销和所有权？

**惯用写法**：方法前缀表达了它的代价和所有权行为（见 API Guidelines 的 C-CONV、C-GETTER、C-CTOR）。

| 前缀 / 形式 | 含义 | 签名形状 | 标准库例子 |
|---|---|---|---|
| `new` | 普通构造，不做可能失败的事 | `fn new(..) -> Self` | `Vec::new` |
| `with_*` | 带一个配置的构造；在消耗式 builder 上是"链式设置" | `fn with_x(self, ..) -> Self` | `Vec::with_capacity`、`HashMap::with_hasher` |
| `from_*` | 从别的类型构造，没有 `self` | `fn from_x(x: X) -> Self` | `String::from_utf8`、`Duration::from_secs` |
| `as_*` | 廉价的借用视图，零分配 | `fn as_x(&self) -> &X` | `String::as_str`、`Vec::as_slice` |
| `to_*` | 有开销，产生新值，借用输入 | `fn to_x(&self) -> X` | `str::to_uppercase`、`slice::to_vec` |
| `into_*` | 消耗 `self`，把内部数据交出去 | `fn into_x(self) -> X` | `String::into_bytes`、`Box::into_raw` |
| `is_*` / `has_*` | 返回 `bool` | `fn is_x(&self) -> bool` | `str::is_empty`、`Option::is_some` |
| `get` / `get_mut` | 按下标或键取借用，失败返回 `None`，不 panic | `fn get(&self, k) -> Option<&V>` | `slice::get`、`HashMap::get` |
| `iter` / `iter_mut` / `into_iter` | 借用迭代 / 可变借用迭代 / 消耗迭代 | `&self` / `&mut self` / `self` | `Vec::iter`、`Vec::iter_mut`、`Vec::into_iter` |
| `try_*` | 可能失败，返回 `Result`（或 `Option`） | `fn try_x(..) -> Result<..>` | `u8::try_from`、`Vec::try_reserve` |
| `*_unchecked` | 跳过检查，调用方承担安全责任，通常是 `unsafe fn` | `unsafe fn get_unchecked(..)` | `slice::get_unchecked` |
| `default` | `Default::default()` 的等价构造 | `fn default() -> Self` | `Vec::default` |

字段访问器通常不写 `get_` 前缀，写成 `fn name(&self) -> &str`。`get` 只在"按键或下标取值，且可能没有"的集合方法上用。

**反模式**：下面这段代码每一行都违反了上面的约定。clippy 能抓住其中的大部分（注意：`pub` 方法上 `wrong_self_convention` 不报，见下面的说明）。

```rust
pub struct Bag {
    items: Vec<i32>,
}

impl Bag {
    pub fn new() -> Self {                                  // new_without_default：pub 且无 Default
        Bag { items: Vec::new() }
    }

    fn into_vec(&self) -> Vec<i32> {                        // wrong_self_convention：into_ 应取 self
        self.items.clone()
    }

    fn as_slice(self) -> Vec<i32> {                         // wrong_self_convention：as_ 应借用
        self.items
    }

    pub fn to_string(&self) -> String {                     // inherent_to_string：应实现 Display
        format!("{:?}", self.items)
    }

    pub fn first(&self) -> Option<&i32> {
        self.items.get(0)                                   // get_first：应写 self.items.first()
    }

    pub fn add(mut self, other: Bag) -> Bag {               // should_implement_trait：应实现 ops::Add
        self.items.extend(other.items);
        self
    }
}

fn main() {
    let b = Bag::new();
    let _ = b.first();
    let _ = Bag { items: vec![1] }.add(Bag::new()).to_string();
}
```

> ⚠️ 坑：`wrong_self_convention` 只检查**非 `pub`** 方法。把上面的 `into_vec` 改成 `pub` 后 clippy 默认不报。原因是它默认开着 `avoid-breaking-exported-api`，不想逼你改已经导出的 API。`new_without_default`、`inherent_to_string`、`get_first`、`should_implement_trait` 对 `pub` 方法都会报（scratch crate 里验证过）。

**别用的时候**：如果方法名已经是社区其他 crate 的标准用法（比如 `to_string` 在 `Display` 之后就不该再写 inherent 版本），就跟随既有名字。约定是为了让调用方猜得准，不是为了形式统一。

> 配套演示：`cargo run -p lab --bin i09_naming_conventions`

---

## 2. Newtype：用单字段结构体区分"看起来一样的值"

**问题**：`f64` 同时表示米和英尺，`u64` 同时表示用户 id 和订单 id。编译器没法帮你区分，传错了不报错。

**惯用写法**：用单字段元组结构体包一层，给它自己的运算和构造规则。新类型在运行时零开销（`size_of` 相同）。

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Meters(f64);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Feet(f64);

impl Add for Meters {
    type Output = Meters;
    fn add(self, rhs: Meters) -> Meters {
        Meters(self.0 + rhs.0)
    }
}

impl From<Feet> for Meters {
    fn from(f: Feet) -> Meters {
        Meters(f.0 * 0.3048)
    }
}

// "parse, don't validate"：校验只在构造处做一次，拿到 UserId 的地方不用再检查。
#[derive(Debug, PartialEq)]
pub struct UserId(u64);

impl UserId {
    pub fn new(n: u64) -> Option<Self> {
        (n > 0).then_some(UserId(n))
    }
    pub fn get(&self) -> u64 {
        self.0
    }
}

fn main() {
    let total = Meters(1.0) + Meters::from(Feet(10.0));
    assert!((total.0 - 4.048).abs() < 1e-9);
    assert_eq!(UserId::new(0), None);
    assert_eq!(UserId::new(7).map(|u| u.get()), Some(7));
}
```

编译器不让你混用两种单位：

```rust,compile_fail,E0308
use std::ops::Add;
struct Meters(f64);
struct Feet(f64);
impl Add for Meters {
    type Output = Meters;
    fn add(self, rhs: Meters) -> Meters {
        Meters(self.0 + rhs.0)
    }
}
fn main() {
    let _ = Meters(1.0) + Feet(1.0);
}
```

```text
error[E0308]: mismatched types
  expected `Meters`, found `Feet`
```

**反模式**：`fn total(meters: f64, feet: f64) -> f64 { meters + feet }`。编译通过，单位错了也不报错。clippy 没有针对它的 lint，这类问题靠类型设计来防。

> ⚠️ 坑：如果给 newtype 的内部字段都写成 `pub`，那它就只是换了个名字。调用方可以随便构造非法值，"parse, don't validate" 也就失效了。

**别用的时候**：只在一个函数里用一次、不会被传错的临时值，用原始类型就够了。newtype 的成本是样板代码（运算符、`Display`、`From` 等要自己写），值得为它买单的场景是：跨模块传递、单位或 id 容易混、需要不变量。

> 配套演示：`cargo run -p lab --bin i01_newtype`

---

## 3. Builder：参数多、可选项多时的构造方式

**问题**：构造函数参数超过几个，而且大部分有默认值。位置参数容易传错，调用处读不懂。

**惯用写法**：消耗式 builder（`fn x(mut self, ..) -> Self`），最后 `build()` 返回 `Result`。校验放在 `build()` 里。方法加 `#[must_use]`，防止只调用不接收结果。

```rust
#[derive(Debug)]
pub struct Request {
    url: String,
    retries: u32,
    timeout_ms: u64,
}

#[derive(Debug, Default)]
pub struct RequestBuilder {
    url: Option<String>,
    retries: u32,
    timeout_ms: Option<u64>,
}

impl RequestBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    #[must_use]
    pub fn retries(mut self, n: u32) -> Self {
        self.retries = n;
        self
    }

    #[must_use]
    pub fn timeout_ms(mut self, ms: u64) -> Self {
        self.timeout_ms = Some(ms);
        self
    }

    pub fn build(self) -> Result<Request, String> {
        Ok(Request {
            url: self.url.ok_or("url is required")?,
            retries: self.retries,
            timeout_ms: self.timeout_ms.unwrap_or(5_000),
        })
    }
}

fn main() {
    let r = RequestBuilder::new()
        .url("https://example.com")
        .retries(3)
        .build()
        .unwrap();
    assert_eq!(r.retries, 3);
    assert_eq!(r.timeout_ms, 5_000);
    assert!(RequestBuilder::new().build().is_err());
}
```

**反模式**：参数一长串，还夹着几个布尔值。

```rust
pub fn make_request(
    url: &str,
    retries: u32,
    timeout_ms: u64,
    follow_redirects: bool,
    verify_tls: bool,
    http2: bool,
    gzip: bool,
    proxy: Option<&str>,
) -> String {
    format!("{url} {retries} {timeout_ms} {follow_redirects} {verify_tls} {http2} {gzip} {proxy:?}")
}

fn main() {
    let _ = make_request("https://x", 3, 5000, true, false, true, true, None);
}
```

- `too_many_arguments`（complexity，默认 warn）：8 个参数超过上限 7。
- `fn_params_excessive_bools`（pedantic，默认 allow）：4 个布尔参数超过 3。

调用处 `true, false, true, true` 没人读得懂。builder 或者配置结构体（见下面的 `Default` 一节）能解决。

**别用的时候**：只有两三个必填参数、没有可选项时，直接写普通函数。builder 的代价是多一个类型、多一层方法。另外，`#[must_use]` 之外，`return_self_not_must_use`（pedantic）会建议给返回 `Self` 的方法都加上它。

> 🧠 对比：Swift 的 builder 多靠 `init` 的命名参数和默认值；Rust 没有默认参数，所以 builder 或 `..Default::default()` 更常见。

> 配套演示：`cargo run -p lab --bin i02_builder`

---

## 4. Typestate：把状态编进类型

**问题**：对象有几个状态，只有特定状态下才能调某个方法。用运行时检查（`if !self.open { panic!() }`），错误要到运行时才暴露。

**惯用写法**：状态用零大小类型表示，对象带一个类型参数。只在合法状态上实现方法。状态转换消耗旧值、返回新状态的值。

```rust
use std::marker::PhantomData;

pub struct Closed;
pub struct Open;
pub struct Authenticated;

pub struct Connection<S> {
    addr: String,
    _state: PhantomData<S>,
}

impl Connection<Closed> {
    pub fn new(addr: &str) -> Self {
        Connection { addr: addr.to_string(), _state: PhantomData }
    }
    pub fn open(self) -> Connection<Open> {
        Connection { addr: self.addr, _state: PhantomData }
    }
}

impl Connection<Open> {
    pub fn authenticate(self, token: &str) -> Result<Connection<Authenticated>, Connection<Open>> {
        if token == "secret" {
            Ok(Connection { addr: self.addr, _state: PhantomData })
        } else {
            Err(self)
        }
    }
}

impl Connection<Authenticated> {
    pub fn send(&self, msg: &str) -> usize {
        msg.len() + self.addr.len()
    }
}

fn main() {
    let conn = Connection::new("db:5432").open();
    let conn = match conn.authenticate("wrong") {
        Ok(_) => unreachable!(),
        Err(still_open) => still_open,
    };
    let auth = conn.authenticate("secret").ok().unwrap();
    assert_eq!(auth.send("hi"), 2 + 7);
}
```

在未认证的连接上调用 `send`，编译器直接拒绝：

```rust,compile_fail,E0599
use std::marker::PhantomData;
pub struct Closed;
pub struct Authenticated;
pub struct Connection<S> { _state: PhantomData<S> }
impl Connection<Authenticated> {
    pub fn send(&self) {}
}
fn main() {
    let c: Connection<Closed> = Connection { _state: PhantomData };
    c.send();
}
```

**反模式**：运行时状态字段加断言。

```rust
pub struct Conn {
    open: bool,
    authed: bool,
    addr: String,
}

impl Conn {
    pub fn send(&self, msg: &str) -> usize {
        assert!(self.open && self.authed, "not ready");   // 运行时才发现
        msg.len() + self.addr.len()
    }
}
```

没有默认开启的 clippy lint 能抓它。`clippy::panic` 和 `clippy::expect_used` 都在 restriction 组，默认关闭。

**别用的时候**：状态很多、转换很复杂，或者状态要从外部数据（比如数据库或网络消息）动态决定时，类型状态会变成泛型的迷宫。这时候用下一节 §10 的 `enum` 状态机更直接。

> 配套演示：`cargo run -p lab --bin i03_typestate`

---

## 5. RAII 守卫：析构时自动收尾

**问题**：开始了一件事，必须在任何退出路径（正常返回、`?` 提前返回、panic）都结束它。手动配对的 `lock/unlock`、`begin/end` 很容易漏。

**惯用写法**：一个持有资源的结构体，在 `Drop` 里收尾。调用方把它绑定到一个变量名上，离开作用域时自动执行。

```rust
use std::cell::RefCell;

struct Timer<'a> {
    label: &'static str,
    log: &'a RefCell<Vec<String>>,
}

impl Drop for Timer<'_> {
    fn drop(&mut self) {
        self.log.borrow_mut().push(format!("{} done", self.label));
    }
}

fn work(log: &RefCell<Vec<String>>, fail: bool) -> Result<(), String> {
    let _t = Timer { label: "work", log };   // 必须绑定名字
    if fail {
        return Err("boom".to_string());      // 提前返回时 _t 仍然会 drop
    }
    Ok(())
}

fn main() {
    let log = RefCell::new(Vec::new());
    assert!(work(&log, true).is_err());
    assert!(work(&log, false).is_ok());
    assert_eq!(log.borrow().len(), 2);
    assert_eq!(log.borrow()[0], "work done");
}
```

**反模式**：用 `_` 作为变量名，或者用 `mem::forget` 跳过析构。

```rust
use std::cell::RefCell;
struct Timer<'a> { label: &'static str, log: &'a RefCell<Vec<String>> }
impl Drop for Timer<'_> {
    fn drop(&mut self) { self.log.borrow_mut().push(format!("{} done", self.label)); }
}

fn work_bad(log: &RefCell<Vec<String>>) {
    let _ = Timer { label: "bad", log };    // 立刻 drop，守卫没有覆盖后面的工作
    // ... 真正的工作在这里，计时已经结束了
}

fn work_forget(log: &RefCell<Vec<String>>) {
    std::mem::forget(Timer { label: "leak", log });  // 析构永远不会执行
}

fn main() {
    let log = RefCell::new(Vec::new());
    work_bad(&log);
    work_forget(&log);
    assert_eq!(log.borrow().len(), 1);   // 只有 "bad done"
}
```

- `let _ = expr;` 不绑定变量，值在语句结束时就 drop。编译器不报错，这是最容易误用的写法。
- `clippy::mem_forget`（restriction，默认 allow）：对有 `Drop` 的值调用 `mem::forget`。

**别用的时候**：资源只有一次、而且要求调用方显式处理成功或失败时（比如要返回 `Result` 给调用方看），`Drop` 里做不了错误处理。`Drop` 不能返回错误，失败只能吞掉或 panic。这种情况要提供显式的 `close()` 或 `commit()` 方法，让 `Drop` 只做兜底。

> 🧠 对比：Go 的 `defer`、Swift 的 `defer {}` 和 Python 的 `with` 做的是同一件事，但 Rust 把它绑在值的生命周期上，编译器能保证不会漏。

> 配套演示：`cargo run -p lab --bin i04_raii_guard`

---

## 6. 转换 trait：From / Into / TryFrom / FromStr / Display / AsRef / Borrow

**问题**：一个类型要能从别的类型来、能变成字符串、能从字符串解析。每种转换该用哪个 trait，是有约定的。

**惯用写法**：

- 实现 `From<X>` 而不是 `Into<X>`。`Into` 通过 blanket impl 自动获得。
- 可能失败的转换实现 `TryFrom`，错误类型自定义。
- 从字符串解析实现 `FromStr`，这样才能用 `"..".parse::<T>()`。
- 人类可读的输出实现 `Display`，`to_string()` 自动可用。
- 只读借用用 `AsRef<T>`，要求能按 `Borrow` 在 `HashMap` 里查找时用 `Borrow<T>`。

```rust
use std::fmt;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
pub struct Port(u16);

impl TryFrom<i64> for Port {
    type Error = String;
    fn try_from(n: i64) -> Result<Self, Self::Error> {
        u16::try_from(n)
            .ok()
            .filter(|&p| p != 0)
            .map(Port)
            .ok_or_else(|| format!("bad port {n}"))
    }
}

impl FromStr for Port {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let n: i64 = s.parse().map_err(|e| format!("{e}"))?;
        Port::try_from(n)
    }
}

impl fmt::Display for Port {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, ":{}", self.0)
    }
}

impl From<Port> for u16 {
    fn from(p: Port) -> u16 {
        p.0
    }
}

fn main() {
    assert_eq!("8080".parse::<Port>(), Ok(Port(8080)));
    assert!("0".parse::<Port>().is_err());
    assert_eq!(Port::try_from(443i64).unwrap().to_string(), ":443");
    let n: u16 = Port(80).into();
    assert_eq!(n, 80);
    assert!(Port::try_from(70_000i64).is_err());
}
```

**反模式**：直接实现 `Into`。clippy 会要求改成 `From`。

```rust
pub struct Celsius(pub f64);
pub struct Kelvin(pub f64);

impl Into<Celsius> for Kelvin {               // from_over_into：应实现 From<Kelvin> for Celsius
    fn into(self) -> Celsius {
        Celsius(self.0 - 273.15)
    }
}

fn main() {
    let c: Celsius = Kelvin(300.0).into();
    assert!((c.0 - 26.85).abs() < 1e-9);
}
```

- `from_over_into`（style，默认 warn）：`From` 会自动给你 `Into`，反过来不成立。

另一个常见坑是 `as` 截断。`x as u8` 不会报错，超出范围的高位直接丢掉。

```rust
pub fn low_byte(x: u32) -> u8 {
    x as u8                       // cast_possible_truncation（pedantic，默认 allow）
}
```

要显式处理越界，用 `u8::try_from(x)`。

> ⚠️ 坑：`impl From<Port> for u16` 合法，因为孤儿规则只要求 trait 或类型里至少有一个是本地的，这里 `Port` 是本地类型。反过来 `impl From<u16> for Vec<String>` 不行，两边都不是本地的。

```rust,compile_fail,E0117
impl std::fmt::Display for Vec<String> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.len())
    }
}
fn main() {}
```

**别用的时候**：转换不是"同一个值的另一种表示"，而是有信息丢失时（比如 `Kelvin → Celsius` 没问题，但 `f64 → i32` 会丢小数），不要用 `From`，要么用 `TryFrom` 显式返回错误，要么起一个有语义的方法名（`round_to_int()`）。

> 配套演示：`cargo run -p lab --bin i05_conversions`

---

## 7. 参数与返回值：收最宽的，返回最具体的

**问题**：函数签名选什么类型，决定了调用方要不要先转换、要不要多分配一次。

**惯用写法**：

- 字符串参数用 `&str`，不用 `&String`；切片参数用 `&[T]`，不用 `&Vec<T>`。调用方传 `&String` 或 `Vec` 依然能用（自动解引用）。
- 需要拥有字符串就收 `impl Into<String>`；需要路径就收 `impl AsRef<Path>`；需要一串元素就收 `impl IntoIterator<Item = T>`。
- 返回迭代器用 `impl Iterator<Item = _>`，零分配。只有运行时要在几种迭代器之间选时，才用 `Box<dyn Iterator>`。

```rust
use std::path::Path;

pub fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

pub fn total(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

pub fn greet(name: impl Into<String>) -> String {
    let mut s: String = name.into();
    s.insert_str(0, "hi, ");
    s
}

pub fn file_len(p: impl AsRef<Path>) -> std::io::Result<u64> {
    Ok(std::fs::metadata(p)?.len())
}

pub fn sum_all(xs: impl IntoIterator<Item = i32>) -> i32 {
    xs.into_iter().sum()
}

// edition 2024 里，返回位置的 impl Trait 会自动捕获所有出现在参数里的生命周期。
pub fn evens(xs: &[i32]) -> impl Iterator<Item = &i32> + '_ {
    xs.iter().filter(|x| *x % 2 == 0)
}

fn main() {
    assert_eq!(first_word("hello world"), "hello");
    assert_eq!(total(&[1, 2, 3]), 6);
    assert_eq!(greet("bob"), "hi, bob");
    assert_eq!(greet(String::from("amy")), "hi, amy");
    assert_eq!(sum_all(vec![1, 2]), 3);
    assert_eq!(sum_all([3, 4]), 7);
    assert_eq!(evens(&[1, 2, 3, 4]).count(), 2);
    let _ = file_len("/definitely/not/here/x");   // 这里只验证能编译，不关心结果
}
```

**反模式**：参数用拥有者类型的借用。

```rust
pub fn first_word_bad(s: &String) -> &str {       // ptr_arg
    s.split_whitespace().next().unwrap_or("")
}

pub fn sum_vec(v: &Vec<i32>) -> i32 {             // ptr_arg
    v.iter().sum()
}

fn main() {
    let owned = String::from("a b");
    assert_eq!(first_word_bad(&owned), "a");
    assert_eq!(sum_vec(&vec![1, 2]), 3);
}
```

`clippy::ptr_arg`（style，默认 warn）。它会建议写成 `&str` 或 `&[_]`。在 `pub` 函数上它也会报（scratch crate 验证过）。

> 💡 小知识：`&String` 能传给 `&str` 参数，是因为 `String: Deref<Target = str>`。所以把参数放宽到 `&str`，调用方的代码一行都不用改。

**别用的时候**：`impl Into<String>` 会让每个调用点都单态化一份代码，在热路径上或者要做成 trait 对象时，改用 `&str` 加 `to_string()` 更清楚。返回值用 `Box<dyn Iterator>` 时要付一次堆分配和一次虚调用，只在确实需要运行时选择的时候才值得。

> 配套演示：`cargo run -p lab --bin i07_params_and_returns`

---

## 8. Cow 与 mem::take / mem::replace

**问题 A**：函数大多数时候原样返回输入，少数时候需要修改。每次都分配一个新 `String` 太浪费。

**惯用写法 A**：返回 `Cow<'_, str>`。没修改就 `Borrowed`，零分配；修改了就 `Owned`。

```rust
use std::borrow::Cow;

pub fn escape_newlines(s: &str) -> Cow<'_, str> {
    if s.contains('\n') {
        Cow::Owned(s.replace('\n', "\\n"))
    } else {
        Cow::Borrowed(s)
    }
}

fn main() {
    let a = escape_newlines("plain");
    assert!(matches!(a, Cow::Borrowed(_)));
    let b = escape_newlines("a\nb");
    assert_eq!(b, "a\\nb");
    let owned: String = b.into_owned();
    assert_eq!(owned.len(), 4);
}
```

**问题 B**：`&mut self` 方法里想把字段的值拿出来，然后放一个新值回去。直接 `self.items` 会因为借用规则被拒绝。

**惯用写法 B**：`mem::take`（要求 `Default`）或 `mem::replace`（给出替换值）。

```rust
use std::mem;

#[derive(Default)]
struct Buffer {
    pending: Vec<String>,
}

impl Buffer {
    fn flush(&mut self) -> Vec<String> {
        mem::take(&mut self.pending)          // 拿走旧值，留下 Vec::default()
    }
}

enum State {
    Idle,
    Running(Vec<u8>),
}

impl State {
    fn finish(&mut self) -> Vec<u8> {
        match mem::replace(self, State::Idle) {   // 原地换成 Idle，并拿到旧值
            State::Running(buf) => buf,
            State::Idle => Vec::new(),
        }
    }
}

fn main() {
    let mut b = Buffer { pending: vec!["x".to_string()] };
    assert_eq!(b.flush(), vec!["x".to_string()]);
    assert!(b.pending.is_empty());

    let mut s = State::Running(vec![1, 2]);
    assert_eq!(s.finish(), vec![1, 2]);
    assert!(matches!(s, State::Idle));
}
```

**反模式**：`mem::replace(v, Vec::new())`，或者为了拿走字段先 `clone()`。

```rust
pub fn drain_all(v: &mut Vec<i32>) -> Vec<i32> {
    std::mem::replace(v, Vec::new())          // mem_replace_with_default
}

fn main() {
    let mut v = vec![1, 2];
    assert_eq!(drain_all(&mut v), vec![1, 2]);
}
```

`clippy::mem_replace_with_default`（style，默认 warn）：替换值是 `T::default()` 时应该写 `mem::take`。

**别用的时候**：`Cow` 的 `Borrowed` 和 `Owned` 会让返回类型暴露出生命周期，调用方要处理两种情况。如果函数几乎总是要分配，直接返回 `String` 更简单。`mem::take` 要求类型有有意义的 `Default`；没有的话用 `mem::replace` 显式给值。

> 配套演示：`cargo run -p lab --bin i08_cow`，`cargo run -p lab --bin i10_mem_take_state`

---

## 9. 语法惯用法：let-else、#[must_use]、Default、unwrap_or_default

**问题**：一些小写法能让代码少一层缩进，或者让编译器替你检查"忘了调用"。

**惯用写法 A：let-else**。模式不匹配时必须发散（`return`、`break`、`continue` 或 `panic!`）。

```rust
fn port_of(s: &str) -> Option<u16> {
    let Some((_, port)) = s.split_once(':') else {
        return None;
    };
    port.parse().ok()
}

fn main() {
    assert_eq!(port_of("host:80"), Some(80));
    assert_eq!(port_of("nope"), None);
}
```

**惯用写法 B：#[must_use]**。给"不调用就没意义"的类型或函数加上它。

```rust
#[must_use = "调用 commit() 才会提交；丢弃它等于回滚"]
pub struct Tx {
    committed: bool,
}

impl Tx {
    pub fn begin() -> Self {
        Tx { committed: false }
    }
    pub fn commit(mut self) -> bool {
        self.committed = true;
        self.committed
    }
}

fn main() {
    assert!(Tx::begin().commit());
}
```

**惯用写法 C：能派生的就派生**。`Default` 字段全是默认值时，用 `#[derive(Default)]`。

```rust
#[derive(Default, Debug, PartialEq)]
pub struct Opts {
    pub retries: u32,
    pub verbose: bool,
}

fn main() {
    assert_eq!(Opts::default(), Opts { retries: 0, verbose: false });
}
```

**惯用写法 D：`unwrap_or_default`**。

```rust
pub fn items_or_empty(o: Option<Vec<i32>>) -> Vec<i32> {
    o.unwrap_or_default()
}

fn main() {
    assert_eq!(items_or_empty(None), Vec::<i32>::new());
}
```

**反模式**：手写和 derive 完全一样的 `Default`，或者 `unwrap_or_else(Vec::new)`。

```rust
#[derive(Debug, PartialEq)]
pub struct Opts {
    pub retries: u32,
    pub verbose: bool,
}

impl Default for Opts {                        // derivable_impls
    fn default() -> Self {
        Opts { retries: 0, verbose: false }
    }
}

pub fn items_or_empty(o: Option<Vec<i32>>) -> Vec<i32> {
    o.unwrap_or_else(Vec::new)                 // unwrap_or_default
}

fn main() {
    assert_eq!(Opts::default(), Opts { retries: 0, verbose: false });
    assert!(items_or_empty(None).is_empty());
}
```

- `clippy::derivable_impls`（complexity，默认 warn）。
- `clippy::unwrap_or_default`（style，默认 warn）。

**别用的时候**：`let-else` 只适合"失败就立即退出"的分支。两个分支都要做事时，用 `match` 更清楚。`#[must_use]` 不要加在所有返回值上，只加在"忘了用就是 bug"的地方。`clippy::must_use_candidate`（pedantic）会建议给很多函数加它，默认关闭，别为了消除它而乱加。

> 配套演示：`cargo run -p lab --bin i06_default_struct_update`，`cargo run -p lab --bin i10_mem_take_state`

---

## 10. 状态机与回调

**问题**：一个对象在不同阶段（草稿、已付款、已发货）接受不同的事件，非法的组合要拒绝。

**惯用写法 A：enum 状态机**。每个状态带自己专属的数据。转换消耗 `self`。非法转换返回 `Err` 并把原状态还给调用方，数据不丢。

```rust
#[derive(Debug, PartialEq)]
pub enum Order {
    Draft { items: u32 },
    Paid { items: u32, amount: u64 },
    Shipped { items: u32 },
}

#[derive(Debug)]
pub enum Event {
    Pay(u64),
    Ship,
}

impl Order {
    pub fn apply(self, ev: Event) -> Result<Order, (Order, &'static str)> {
        match (self, ev) {
            (Order::Draft { items }, Event::Pay(amount)) => Ok(Order::Paid { items, amount }),
            (Order::Paid { items, .. }, Event::Ship) => Ok(Order::Shipped { items }),
            (state, _) => Err((state, "非法转换")),
        }
    }
}

fn main() {
    let o = Order::Draft { items: 2 };
    let o = o.apply(Event::Pay(900)).unwrap();
    let o = o.apply(Event::Ship).unwrap();
    assert_eq!(o, Order::Shipped { items: 2 });

    let (back, why) = Order::Draft { items: 1 }.apply(Event::Ship).unwrap_err();
    assert_eq!(why, "非法转换");
    assert_eq!(back, Order::Draft { items: 1 });
}
```

> ⚠️ 坑：上面的 `(state, _) => ...` 是兜底分支。新增一个状态或事件时，编译器不会提醒你这里需要处理。想要编译器逐个指出遗漏，就把非法组合一条条列出来，代价是代码更长。

**惯用写法 B：回调用 `Box<dyn FnMut>` 存起来**。回调需要改外部状态时，用 `Rc<Cell<_>>` 或 `Rc<RefCell<_>>` 共享。

```rust
use std::cell::Cell;
use std::rc::Rc;

pub struct Button {
    on_click: Vec<Box<dyn FnMut(u32)>>,
}

impl Button {
    pub fn click(&mut self, n: u32) {
        for cb in self.on_click.iter_mut() {
            cb(n);
        }
    }
}

fn main() {
    let mut b = Button { on_click: Vec::new() };
    let hits = Rc::new(Cell::new(0));
    let h = Rc::clone(&hits);
    b.on_click.push(Box::new(move |n| h.set(h.get() + n)));
    b.click(2);
    b.click(3);
    assert_eq!(hits.get(), 5);
}
```

**别用的时候**：状态转换只有两三种、不带数据时，一个 `bool` 或一个小 `enum` 就够，不需要消耗式转换。回调如果只在一处调用，直接传闭包（`impl FnMut`）比存进 `Vec` 更简单。存进 `Box<dyn FnMut>` 的闭包必须是 `'static`，借用的局部变量会报 E0373 或 E0597。

> 配套演示：`cargo run -p lab --bin i22_state_machine_enum`，`cargo run -p lab --bin i18_closure_strategy`

---

## 11. Trait 设计：扩展 trait、blanket impl、依赖注入

**问题 A**：想给标准库或别的 crate 的类型加方法。直接写 `impl str { .. }` 不行，因为 `str` 不是本地类型。

**惯用写法 A：扩展 trait**。定义一个本地 trait，为外部类型实现它。

```rust
pub trait StrExt {
    fn shout(&self) -> String;
}

impl StrExt for str {
    fn shout(&self) -> String {
        self.to_uppercase() + "!"
    }
}

fn main() {
    assert_eq!("hi".shout(), "HI!");
}
```

**问题 B**：业务逻辑依赖外部存储（数据库、文件、网络）。测试时要能替换成内存版本。

**惯用写法 B：trait 加泛型参数做依赖注入**。业务结构体对 trait 泛型，生产代码和测试代码分别传入不同的实现。

```rust
use std::collections::HashMap;

pub trait Store {
    fn put(&mut self, k: &str, v: &str);
    fn fetch(&self, k: &str) -> Option<String>;
}

pub struct App<S: Store> {
    store: S,
}

impl<S: Store> App<S> {
    pub fn save(&mut self, name: &str) {
        self.store.put("last", name);
    }
    pub fn last(&self) -> Option<String> {
        self.store.fetch("last")
    }
}

#[derive(Default)]
pub struct MemStore(HashMap<String, String>);

impl Store for MemStore {
    fn put(&mut self, k: &str, v: &str) {
        self.0.insert(k.into(), v.into());
    }
    fn fetch(&self, k: &str) -> Option<String> {
        self.0.get(k).cloned()
    }
}

fn main() {
    let mut app = App { store: MemStore::default() };
    app.save("alice");
    assert_eq!(app.last().as_deref(), Some("alice"));
}
```

**问题 C**：想为一大类类型统一加行为，比如"所有能 `Debug` 的类型"。

**惯用写法 C：blanket impl**。

```rust
pub trait Describe {
    fn describe(&self) -> String;
}

impl<T: std::fmt::Debug> Describe for T {
    fn describe(&self) -> String {
        format!("<{self:?}>")
    }
}

fn main() {
    assert_eq!(5i32.describe(), "<5>");
    assert_eq!(vec![1].describe(), "<[1]>");
}
```

**反模式**：为外部类型实现外部 trait。

```rust,compile_fail,E0117
impl std::fmt::Display for Vec<String> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.len())
    }
}
fn main() {}
```

`Display` 和 `Vec` 都不是本地定义的，孤儿规则拒绝（E0117）。用 newtype 包一层（见 §2）就能绕过。

**别用的时候**：只有一个实现、将来也不会有第二个时，trait 和泛型只是增加样板代码，直接用具体类型。依赖注入的泛型版本会让每个调用点单态化；如果要在运行时切换实现或存进同一个集合，就用 `Box<dyn Store>`。blanket impl 很强大，但它会和下游 crate 的 impl 冲突，所以只在标准库风格的通用行为（比如 `Into` 由 `From` 派生）上用。

> 🛠️ 社区实践：`p08_todo_cli` 里的 `Store` trait 和 `App<S: Store>` 就是这一节的写法，测试时传内存实现，不碰磁盘。

> 配套演示：`cargo run -p lab --bin i11_extension_traits`，`cargo run -p lab --bin p08_todo_cli`

---

## 12. 错误类型与 unwrap

**问题**：库里的函数怎么报错？什么时候能 `unwrap`？

**惯用写法**：库里每个模块或 crate 定义一个错误枚举，实现 `Display` 和 `std::error::Error`，用 `source()` 暴露底层错误，用 `From` 让 `?` 自动转换。

```rust
use std::fmt;

#[derive(Debug)]
pub enum ConfigError {
    Missing(&'static str),
    BadPort(std::num::ParseIntError),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Missing(k) => write!(f, "missing `{k}`"),
            ConfigError::BadPort(e) => write!(f, "bad port: {e}"),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConfigError::BadPort(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::num::ParseIntError> for ConfigError {
    fn from(e: std::num::ParseIntError) -> Self {
        ConfigError::BadPort(e)
    }
}

pub fn port(s: Option<&str>) -> Result<u16, ConfigError> {
    let s = s.ok_or(ConfigError::Missing("port"))?;
    Ok(s.parse::<u16>()?)
}

fn main() {
    assert!(matches!(port(None), Err(ConfigError::Missing("port"))));
    assert!(port(Some("x")).is_err());
    assert_eq!(port(Some("80")).unwrap(), 80);
}
```

**反模式**：库函数里 `unwrap` / `expect`，或者用 `Result<T, String>` 把错误变成字符串。

```rust
pub fn port_unchecked(s: &str) -> u16 {
    s.parse().unwrap()                       // unwrap_used（restriction，默认 allow）
}

pub fn port_expect(s: &str) -> u16 {
    s.parse().expect("port")                 // expect_used（restriction，默认 allow）
}

pub fn port_string_err(s: &str) -> Result<u16, String> {
    s.parse().map_err(|e| format!("{e}"))    // 调用方只能拿到字符串，无法 match
}

fn main() {
    assert_eq!(port_unchecked("1"), 1);
    assert_eq!(port_expect("2"), 2);
    assert_eq!(port_string_err("3"), Ok(3));
}
```

`unwrap_used` 和 `expect_used` 都在 restriction 组，默认关闭。要在项目里检查它们，写 `cargo clippy -- -W clippy::unwrap_used -W clippy::expect_used`。

**别用的时候**：应用程序的 `main` 或者测试里，`unwrap` 和 `expect` 是可以接受的。`Box<dyn Error + Send + Sync>` 适合应用层快速汇总错误，但它会抹掉具体类型，库的公开 API 里尽量不用。`clippy::missing_errors_doc`（pedantic）要求返回 `Result` 的公开函数写 `# Errors` 文档段。

> 配套演示：`cargo run -p lab --bin i16_error_enums`，`cargo run -p lab --bin p08_todo_cli`

---

## 13. 借用与所有权反模式

这一节讲三种常见的"为了让代码编译而写坏代码"。

### 13.1 为了让借用检查器闭嘴而 `clone`

**反模式**：遍历 `self.lines` 时想修改 `self.total_len`，于是先 `clone` 一份。

```rust
#[derive(Clone)]
struct Report {
    lines: Vec<String>,
    total_len: usize,
}

impl Report {
    fn tally(&mut self) {
        let lines = self.lines.clone();          // 为了让借用检查器闭嘴
        for l in &lines {
            self.total_len += l.len();
        }
    }
}

fn main() {
    let mut r = Report { lines: vec!["ab".into(), "c".into()], total_len: 0 };
    r.tally();
    assert_eq!(r.total_len, 3);
}
```

**惯用写法**：直接访问字段。Rust 允许同时借用**不同字段**，`self.lines` 和 `self.total_len` 是不相交的。

```rust
#[derive(Clone)]
struct Report {
    lines: Vec<String>,
    total_len: usize,
}

impl Report {
    fn tally(&mut self) {
        for l in &self.lines {
            self.total_len += l.len();           // 不相交字段，合法
        }
    }
}

fn main() {
    let mut r = Report { lines: vec!["ab".into(), "c".into()], total_len: 0 };
    r.tally();
    assert_eq!(r.total_len, 3);
}
```

如果改用 `self.add_len(l.len())` 这种方法调用，借用会变成对整个 `*self` 的可变借用，编译器会报 E0502。这时才需要把数据先搬出来（`mem::take`，见 §8）。

没有默认开启的 clippy lint 能抓这种 `clone`。`clippy::redundant_clone` 在 nursery 组，默认关闭，本文没有验证它对这个例子是否报告。

### 13.2 `Rc<RefCell<_>>` 满天飞

**反模式**：把所有对象都包成 `Rc<RefCell<_>>`，函数之间到处传。

```rust
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Default)]
struct Counter {
    n: u32,
}

fn bump_bad(counter: Rc<RefCell<Counter>>) {
    counter.borrow_mut().n += 1;            // 借用检查推迟到运行时，重复借用会 panic
}

fn main() {
    let c = Rc::new(RefCell::new(Counter::default()));
    bump_bad(Rc::clone(&c));
    assert_eq!(c.borrow().n, 1);
}
```

**惯用写法**：只有确实需要多个所有者时才用 `Rc`。否则传 `&mut`。

```rust
#[derive(Default)]
struct Counter {
    n: u32,
}

fn bump(counter: &mut Counter) {
    counter.n += 1;
}

fn main() {
    let mut c = Counter::default();
    bump(&mut c);
    assert_eq!(c.n, 1);
}
```

没有默认 lint 会抓 `Rc<RefCell<_>>`。如果换成 `Arc<RefCell<_>>` 放进线程里，`clippy::arc_with_non_send_sync`（suspicious 组，默认 warn）会报，因为 `RefCell` 不是 `Sync`。

> ⚠️ 坑：`RefCell` 的借用冲突是运行时 panic，不是编译错误。编译器对 `c.borrow_mut()` 同时出现两次没有意见。

**别用的时候**：图、树的父子关系，或者观察者模式里多个对象确实共享同一份可变状态。这时 `Rc<RefCell<_>>` 是对的，但要用 `Weak` 打破环（见 `c15_ref_cycle_weak`），或者换成 §14 的 arena。

### 13.3 用 `Deref` 假装继承

**反模式**：给 `Dog` 实现 `Deref<Target = Animal>`，希望它"继承" `Animal` 的所有方法。

```rust
use std::ops::Deref;

struct Animal {
    name: String,
}

impl Animal {
    fn name(&self) -> &str {
        &self.name
    }
}

struct Dog(Animal);

impl Deref for Dog {
    type Target = Animal;
    fn deref(&self) -> &Animal {
        &self.0
    }
}

fn main() {
    let d = Dog(Animal { name: "Rex".into() });
    assert_eq!(d.name(), "Rex");        // 方法调用能用，但这不是继承
}
```

`Deref` 只影响方法调用和 `&Dog` 到 `&Animal` 的强制转换，不影响 trait 约束。下面这段会失败：

```rust,compile_fail,E0277
use std::ops::Deref;
trait Named {
    fn label(&self) -> String;
}
struct Animal;
impl Named for Animal {
    fn label(&self) -> String {
        "animal".into()
    }
}
struct Dog(Animal);
impl Deref for Dog {
    type Target = Animal;
    fn deref(&self) -> &Animal {
        &self.0
    }
}
fn show<T: Named>(t: &T) -> String {
    t.label()
}
fn main() {
    let d = Dog(Animal);
    let _ = show(&d);                  // E0277：Dog 没有实现 Named
}
```

**惯用写法**：要复用方法就显式转发，要多态就实现 trait。

```rust
struct Animal {
    name: String,
}

impl Animal {
    fn name(&self) -> &str {
        &self.name
    }
}

struct Dog(Animal);

impl Dog {
    fn name(&self) -> &str {         // 显式转发，每个方法自己决定要不要暴露
        self.0.name()
    }
}

fn main() {
    let d = Dog(Animal { name: "Rex".into() });
    assert_eq!(d.name(), "Rex");
}
```

> ⚠️ 坑：`DerefMut` 还会破坏不变量。给 `Sorted(Vec<i32>)` 实现 `DerefMut` 后，调用方可以 `push` 一个小数进去，结果不再有序。应该只暴露保持不变量的方法，比如 `insert`。

没有默认 clippy lint 检查 `Deref` 滥用。

**别用的时候**：智能指针（`Box`、`Rc`、`MyBox<T>`）和"只读视图"（`String` 到 `str`）是 `Deref` 的正当用途。把它用在业务类型之间，就是在伪造继承。

> 配套演示：`cargo run -p lab --bin i19_deref_newtype`，`cargo run -p lab --bin i14_interior_mutability`

---

## 14. 数据建模：stringly typed、布尔参数、arena 与索引图

### 14.1 Stringly typed：用字符串表示有限的选项

**反模式**：`mode` 只有几个合法值，却用 `&str` 传。拼错了运行时才发现，还会悄悄走到默认分支。

```rust
pub fn cost_str(mode: &str) -> u32 {
    match mode {
        "fast" => 1,
        "slow" => 10,
        _ => 0,                  // "sloww" 悄悄变成 0
    }
}

fn main() {
    assert_eq!(cost_str("sloww"), 0);
}
```

**惯用写法**：用 enum。拼错在编译期就报错。

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    Fast,
    Slow,
}

pub fn cost(mode: Mode) -> u32 {
    match mode {
        Mode::Fast => 1,
        Mode::Slow => 10,
    }
}

fn main() {
    assert_eq!(cost(Mode::Slow), 10);
    // cost(Mode::Slowww) 编译失败：E0599，no variant named `Slowww`
}
```

stringly typed 没有对应的 clippy lint，靠类型设计来防。

### 14.2 布尔参数

**反模式**：多个布尔参数，调用处全是 `true, false`。

```rust
pub fn draw(fill: bool, border: bool, shadow: bool, round: bool) -> String {   // fn_params_excessive_bools
    format!("{fill} {border} {shadow} {round}")
}

fn main() {
    let _ = draw(true, false, true, false);
}
```

`clippy::fn_params_excessive_bools`（pedantic，默认 allow）：超过 3 个布尔参数时报。

**惯用写法**：每个选项用自己的 enum，调用处自带含义。

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fill {
    Solid,
    Hollow,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Border {
    None,
    Thin,
}

pub fn draw(fill: Fill, border: Border) -> String {
    format!("{fill:?} {border:?}")
}

fn main() {
    assert_eq!(draw(Fill::Solid, Border::Thin), "Solid Thin");
}
```

### 14.3 Arena 与索引图

**问题**：图里节点互相引用（有环）。用 `Rc<RefCell<Node>>` 会得到大量的 `borrow_mut` 和 `Weak`。

**惯用写法**：所有节点放在一个 `Vec` 里，引用用整数索引（新类型包一层）。借用检查器完全不碍事。

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeId(usize);

#[derive(Default)]
pub struct Graph {
    names: Vec<String>,
    edges: Vec<Vec<NodeId>>,
}

impl Graph {
    pub fn add(&mut self, name: &str) -> NodeId {
        self.names.push(name.to_string());
        self.edges.push(Vec::new());
        NodeId(self.names.len() - 1)
    }

    pub fn link(&mut self, a: NodeId, b: NodeId) {
        self.edges[a.0].push(b);
    }

    pub fn neighbors(&self, a: NodeId) -> &[NodeId] {
        &self.edges[a.0]
    }
}

fn main() {
    let mut g = Graph::default();
    let a = g.add("a");
    let b = g.add("b");
    g.link(a, b);
    g.link(b, a);                        // 有环，没问题
    assert_eq!(g.neighbors(a), &[b]);
}
```

> ⚠️ 坑：索引会失效。`Vec::swap_remove` 把最后一个元素挪到洞里，原来指向它的索引就指错了。删除频繁时要用 generational index（索引里带代数），或者用 `Option<T>` 做墓碑槽位。`i20_arena_graph` 演示了两种做法。

**别用的时候**：树状结构、没有环、生命周期清楚时，直接用 `Box` 或 `Vec<Child>` 嵌套就行。arena 的代价是句柄和容器绑定，换一个 arena 用同一个 id 会串号。

> 配套演示：`cargo run -p lab --bin i13_visitor_enum`，`cargo run -p lab --bin i20_arena_graph`，`cargo run -p lab --bin i21_antipatterns`

---

## 15. Clippy lint 对照表

用法：`cargo clippy -p lab --bin i21_antipatterns -- -W clippy::pedantic -W clippy::restriction`。

默认级别列的含义：`warn` 表示 `cargo clippy` 默认就报；`allow` 表示默认不报，要显式打开。`clippy::all` 包含 correctness、suspicious、style、complexity、perf 五组，`pedantic`、`restriction`、`nursery` 三组默认都不在 `all` 里。

| lint | 组 | 默认 | 抓什么 | 见本章 |
|---|---|---|---|---|
| `ptr_arg` | style | warn | `&Vec<T>`、`&String` 参数 | §7 |
| `from_over_into` | style | warn | 实现 `Into` 而不是 `From` | §6 |
| `new_without_default` | style | warn | `pub fn new()` 没有 `Default` | §1 |
| `should_implement_trait` | style | warn | 方法名和标准 trait 方法冲突（如 `add`） | §1 |
| `wrong_self_convention` | style | warn | `into_` / `as_` / `to_` 的 `self` 形式不对（仅非 `pub`） | §1 |
| `inherent_to_string` | style | warn | 写了 inherent 的 `to_string(&self)` | §1 |
| `get_first` | style | warn | `v.get(0)` 应写 `v.first()` | §1 |
| `manual_non_exhaustive` | style | warn | 手写 `#[doc(hidden)] __NonExhaustive` 变体 | §16 |
| `mem_replace_with_default` | style | warn | `mem::replace(x, T::default())` 应写 `mem::take` | §8 |
| `needless_range_loop` | style | warn | `for i in 0..v.len()` 只为了下标访问 | i21 §4 |
| `len_zero` | style | warn | `v.len() == 0` 应写 `is_empty()` | i21 §9 |
| `derivable_impls` | complexity | warn | 手写的 `Default` 和 derive 等价 | §9 |
| `unwrap_or_default` | style | warn | `unwrap_or_else(Vec::new)` | §9 |
| `too_many_arguments` | complexity | warn | 参数超过 7 个 | §3 |
| `clone_on_copy` | complexity | warn | 对 `Copy` 类型调用 `.clone()` | i21 §9 |
| `needless_lifetimes` | complexity | warn | 生命周期可以省略（仅非 `pub`） | §7 |
| `arc_with_non_send_sync` | suspicious | warn | `Arc<RefCell<_>>` 等不是 `Send + Sync` 的类型 | §13 |
| `vec_box` | complexity | warn | `Vec<Box<T>>`（仅非 `pub`） | §14 |
| `box_collection` | perf | warn | `Box<Vec<T>>`（仅非 `pub`） | §14 |
| `redundant_allocation` | perf | warn | `Rc<Box<T>>`（仅非 `pub`） | §14 |
| `large_enum_variant` | perf | warn | enum 变体大小相差太多 | §14 |
| `result_large_err` | perf | warn | `Err` 类型太大 | §12 |
| `unwrap_used` | restriction | allow | 使用 `unwrap()` | §12 |
| `expect_used` | restriction | allow | 使用 `expect()` | §12 |
| `mem_forget` | restriction | allow | 对有 `Drop` 的值调用 `mem::forget` | §5 |
| `clone_on_ref_ptr` | restriction | allow | 写 `rc.clone()` 而不是 `Rc::clone(&rc)` | §13 |
| `exhaustive_enums` | restriction | allow | `pub enum` 没有 `#[non_exhaustive]` | §16 |
| `exhaustive_structs` | restriction | allow | `pub struct` 没有 `#[non_exhaustive]` | §16 |
| `undocumented_unsafe_blocks` | restriction | allow | `unsafe` 块没有 `SAFETY` 注释 | §16 |
| `fn_params_excessive_bools` | pedantic | allow | 超过 3 个布尔参数 | §14 |
| `cast_possible_truncation` | pedantic | allow | `as` 可能截断 | §6 |
| `must_use_candidate` | pedantic | allow | 返回值的函数没有 `#[must_use]` | §9 |
| `return_self_not_must_use` | pedantic | allow | 返回 `Self` 的方法没有 `#[must_use]` | §3 |
| `missing_errors_doc` | pedantic | allow | 返回 `Result` 的 `pub` 函数缺 `# Errors` | §12 |
| `missing_panics_doc` | pedantic | allow | 可能 panic 的 `pub` 函数缺 `# Panics` | §12 |
| `missing_safety_doc` | style | warn | `unsafe fn` 缺 `# Safety` 文档段 | §16 |
| `needless_collect` | nursery | allow | 收集后马上只用来求长度等，不需要 `collect` | i21 §10 |

scratch crate 验证的结论（同一段代码，`pub` 与非 `pub` 的差别）：

- `new_without_default`、`inherent_to_string`、`get_first`、`should_implement_trait`、`ptr_arg`、`unwrap_used` 在 `pub` 方法上照常报。
- `wrong_self_convention`、`vec_box`、`box_collection`、`redundant_allocation`、`needless_lifetimes` 在 `pub` 项上不报，移到非 `pub` 才报。

> 🔍 想不起名字时：clippy 的 lint 名字可以直接从 `cargo clippy` 的警告里复制，或者用 `clippy-driver -W help` 列出全部。组别在 `clippy-driver -W help` 的 `clippy::all` 等行里。

---

## 16. Sealed trait、#[non_exhaustive] 与 semver 陷阱

**问题**：库的作者想让用户能调用 trait 的方法，但不允许用户自己实现它。如果允许，将来加方法就会破坏别人的代码。

**惯用写法 A：sealed trait**。trait 的超 trait 是一个私有模块里的 trait。外部 crate 看不到这个私有 trait，无法实现它，因此也无法实现外层 trait。

```rust
mod private {
    pub trait Sealed {}
}

pub trait Backend: private::Sealed {
    fn name(&self) -> &'static str;
}

pub struct Memory;

impl private::Sealed for Memory {}
impl Backend for Memory {
    fn name(&self) -> &'static str {
        "memory"
    }
}

fn main() {
    assert_eq!(Memory.name(), "memory");
}
```

下游的类型试图实现 `Sealed` 会失败。这里用 `mod library` 模拟另一个 crate：

```rust,compile_fail,E0603
mod library {
    mod private {
        pub trait Sealed {}
    }
    pub trait Backend: private::Sealed {}
}

struct Mine;
impl library::private::Sealed for Mine {}   // E0603：module `private` is private

fn main() {}
```

**惯用写法 B：`#[non_exhaustive]`**。给 `pub` 的 enum 或 struct 加上它，将来加变体或字段不算破坏性变更。

```rust
#[non_exhaustive]
#[derive(Debug, PartialEq)]
pub enum LoadError {
    NotFound,
    Denied,
}

fn main() {
    let e = LoadError::NotFound;
    assert_eq!(e, LoadError::NotFound);
}
```

> ⚠️ 坑：`#[non_exhaustive]` 只在**其他 crate** 里生效。同一个 crate 里 `match` 依然不需要 `_` 分支。本文的 doctest 是单 crate，无法在这里验证下游行为，这一点来自 Rust Reference 的描述，[未验证]（本仓库没有建第二个 crate 来跑）。

**反模式**：用文档隐藏的变体手写 `non_exhaustive`。

```rust
pub enum LoadError {
    NotFound,
    Denied,
    #[doc(hidden)]
    __NonExhaustive,                       // manual_non_exhaustive
}

fn main() {
    let _ = LoadError::NotFound;
}
```

`clippy::manual_non_exhaustive`（style，默认 warn）。标准做法就是 `#[non_exhaustive]` 属性。

**semver 陷阱**：下面这些变更通常算破坏性（breaking），以 API Guidelines 的 SemVer 章节为准。

- 给 `pub` trait 加一个没有默认实现的方法。下游的实现会编译失败。
- 给没有 `#[non_exhaustive]` 的 `pub` enum 加变体。下游的穷尽 `match` 会失败。
- 给 `pub` struct 加 `pub` 字段，或者删掉 `pub` 字段。下游的结构体字面量构造会失败。
- 把 `pub` 函数的参数从 `&str` 改成 `String`。下游的调用会失败。
- 删掉某个 trait 实现，比如 `Clone`、`Send`。下游依赖它的代码会失败。

[未验证]：这些条目来自文档描述，本仓库没有运行 `cargo-semver-checks` 来逐条验证。

**别用的时候**：内部 crate（不发布）不需要 sealed 或 `non_exhaustive`，这些只对被别人依赖的公开 API 有意义。sealed trait 不能让下游实现，也就拒绝了所有"自己扩展"的可能，只在你确定不需要外部实现时用。

> 配套演示：`cargo run -p lab --bin i12_sealed_traits`，`cargo run -p lab --bin i21_antipatterns`

---

## 速查表

| 想做什么 | 写法 | 见哪一节 |
|---|---|---|
| 区分两个语义不同的同类型值 | `struct Meters(f64);` | §2 |
| 构造参数多、大部分可选 | 消耗式 builder，`build() -> Result` | §3 |
| 状态决定能调哪些方法 | `Connection<Open>` 等零大小标记 | §4 |
| 退出作用域时自动收尾 | 实现 `Drop`，绑定到具名变量 | §5 |
| 类型之间互相转换 | `From` / `TryFrom` / `FromStr` / `Display` | §6 |
| 函数收字符串或路径 | `&str`；`impl Into<String>`；`impl AsRef<Path>` | §7 |
| 大多数时候不修改，偶尔修改 | `Cow<'_, str>` | §8 |
| 从 `&mut self` 里拿走字段 | `mem::take` / `mem::replace` | §8 |
| 模式不匹配就提前返回 | `let Some(x) = e else { return .. };` | §9 |
| 返回值忘了用就是 bug | `#[must_use]` | §9 |
| 为外部类型加方法 | 扩展 trait：`trait StrExt`，`impl StrExt for str` | §11 |
| 测试时替换依赖 | 泛型 `App<S: Store>`，测试传内存实现 | §11 |
| 库里报错 | 错误枚举 + `Display` + `Error` + `From` | §12 |
| 状态机的非法转换 | enum 状态机，`Err((state, ..))` 把状态还回去 | §10 |
| 图里有环 | `Vec` 加 `NodeId` 索引（arena） | §14 |
| 只允许库的用户使用、不允许实现 | sealed trait | §16 |
| 将来加变体不破坏下游 | `#[non_exhaustive]` | §16 |

## 常见编译错误

| 错误码 | 典型信息 | 通常是哪一节的问题 |
|---|---|---|
| E0117 | only traits defined in the current crate can be implemented for types defined outside | §6、§11：为外部类型实现外部 trait |
| E0277 | the trait bound `Dog: Named` is not satisfied | §13.3：`Deref` 不影响 trait 约束 |
| E0308 | mismatched types, expected `Meters`, found `Feet` | §2：newtype 在起作用，不是 bug |
| E0382 | borrow of moved value | §3、§4：消耗式 builder 或状态转换之后又用了旧值 |
| E0502 | cannot borrow `*self` as mutable because it is also borrowed as immutable | §13.1：用方法调用代替字段访问 |
| E0599 | no method named `send` found for struct `Connection<Closed>` | §4：在错误的状态上调方法 |
| E0603 | module `private` is private | §16：sealed trait 的私有模块 |
| E0373 / E0597 | closure may outlive the current function；`x` does not live long enough | §10：存进 `Box<dyn FnMut>` 的闭包需要 `move` 或 `'static` |

## 动手实验

1. `cargo run -p lab --bin i21_antipatterns`。对照每一节反例和正例的输出。
2. 打开 `lab/src/bin/i21_antipatterns.rs`，删掉 `bad_ptr_arg` 上的 `#[allow(clippy::ptr_arg)]`，运行 `cargo clippy -p lab --bin i21_antipatterns`，看到警告。
3. 把 `i09_naming_conventions.rs` 里的 `into_vec` 改成 `&self`，观察 `into_vec` 之后原变量还能不能用。
4. 在 `i22_state_machine_enum.rs` 里删掉 `Order::apply` 的兜底分支，逐个列出非法组合，体会穷尽检查的价值。
5. 自己写一个 newtype `UserId(u64)`，只通过 `UserId::new` 构造，然后在别的模块里尝试 `UserId(0)`，观察 E0423。

## 自测题

<details>
<summary>1. <code>as_slice</code> 和 <code>to_vec</code> 有什么区别？</summary>

`as_slice(&self) -> &[T]` 是借用视图，零分配。`to_vec(&self) -> Vec<T>` 会复制数据，产生新的拥有者。前缀表达了代价。

</details>

<details>
<summary>2. 为什么应该实现 <code>From</code> 而不是 <code>Into</code>？</summary>

`From<X> for Y` 会通过 blanket impl 自动给出 `Into<Y> for X`。反过来不行。直接实现 `Into` 会触发 `clippy::from_over_into`。

</details>

<details>
<summary>3. 为什么 <code>let _ = Timer { .. };</code> 不是守卫？</summary>

`_` 模式不绑定变量，值在语句结束时立即 drop。守卫要在整个作用域内有效，必须绑定到具名变量，例如 `let _t = ...`。

</details>

<details>
<summary>4. 下面这段代码能编译吗？为什么？</summary>

```rust
pub struct Bag { items: Vec<i32> }
impl Bag {
    fn into_vec(&self) -> Vec<i32> { self.items.clone() }
}
```

能编译。但 `cargo clippy` 会对非 `pub` 的 `into_vec` 报 `wrong_self_convention`，因为 `into_` 应该消耗 `self`。`pub` 时默认不报，这是 `avoid-breaking-exported-api` 的效果。

</details>

<details>
<summary>5. 为什么 <code>impl Display for Vec&lt;String&gt;</code> 不能写在你的 crate 里？</summary>

孤儿规则要求 trait 或类型中至少有一个是本地定义的。`Display` 和 `Vec` 都不是。编译器报 E0117。用 newtype 包一层可以绕开（§2、§11）。

</details>

<details>
<summary>6. <code>Deref</code> 能让 <code>Dog</code> 通过 <code>T: Named</code> 约束吗？</summary>

不能。`Deref` 只影响方法调用和引用的强制转换。trait 约束检查只看 `Dog` 本身有没有实现 `Named`。

</details>

<details>
<summary>7. 为什么 <code>&amp;String</code> 参数会触发 <code>ptr_arg</code>？</summary>

`&String` 能自动解引用成 `&str`，调用方传 `&String` 或 `&str` 都行。把参数写成 `&str` 更宽，且不需要调用方额外转换。`&Vec<T>` 同理，写成 `&[T]`。

</details>

<details>
<summary>8. 状态机里 <code>(state, _) =&gt; Err(..)</code> 有什么代价？</summary>

兜底分支会吞掉所有未列出的组合。新增状态或事件时编译器不会提醒你检查这里。想要穷尽检查，就逐个列出非法组合。

</details>

<details>
<summary>9. <code>#[non_exhaustive]</code> 在同一个 crate 里有效吗？</summary>

不生效。它只影响其他 crate 对该类型的使用。同一 crate 里 `match` 依然不需要 `_` 分支。本文没有用两个 crate 验证这一点，来自 Rust Reference 的描述，[未验证]。

</details>

## 关键词索引

- **arena**：§14.3
- **AsRef**：§6、§7
- **blanket impl**：§11
- **Borrow**：§6
- **Builder**：§3
- **Cow**：§8
- **Deref**：§13.3
- **Display**：§6
- **FromStr**：§6
- **From / Into**：§6
- **#[must_use]**：§9
- **mem::replace**：§8
- **mem::take**：§8
- **newtype**：§2
- **#[non_exhaustive]**：§16
- **orphan rule（孤儿规则）**：§6、§11
- **RAII**：§5
- **Rc<RefCell<_>>**：§13.2
- **sealed trait**：§16
- **semver**：§16
- **stringly typed**：§14.1
- **TryFrom**：§6
- **typestate**：§4
- **unwrap**：§12

## 扩展阅读

- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)：命名（C-CONV、C-GETTER、C-CTOR）、互操作（C-COMMON-TRAITS、C-CONV-TRAITS）、SemVer 兼容性。
- [Rust Design Patterns](https://rust-unofficial.github.io/patterns/)：RAII guard、newtype、typestate、builder 等，每章有例子。
- [Clippy lint 索引](https://rust-lang.github.io/rust-clippy/master/index.html)：每个 lint 的说明、错误和正确的写法。
- [The Rust Programming Language 第 15 章](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html)、[第 17 章](https://doc.rust-lang.org/book/ch18-00-oop.html)：`Drop`、状态模式。
- 本仓库：`docs/ch15-smart-pointers.md`、`docs/ch18-oop.md`、`docs/ch19-patterns.md`，以及 `docs/x06-error-museum.md`（更多编译错误）。
