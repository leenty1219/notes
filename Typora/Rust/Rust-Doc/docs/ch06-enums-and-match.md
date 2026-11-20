# 第 6 章 枚举与模式匹配（Enums and Pattern Matching）

> 对应官方：[Enums and Pattern Matching](https://doc.rust-lang.org/book/ch06-00-enums.html)（6.1 [Defining an Enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html)、6.2 [The match Control Flow Construct](https://doc.rust-lang.org/book/ch06-02-match.html)、6.3 [Concise Control Flow with if let and let...else](https://doc.rust-lang.org/book/ch06-03-if-let.html)）
>
> 配套演示（在仓库根目录运行）：
> - `cargo run -p lab --bin c06_enum_basics`：三种变体风格、C 风格枚举与 `as`、`TryFrom`
> - `cargo run -p lab --bin c06_option_combinators`：`Option` 组合子大全
> - `cargo run -p lab --bin c06_match_patterns`：`match` 全家桶（守卫、`@`、范围、嵌套、引用）
> - `cargo run -p lab --bin c06_if_let_let_else`：`if let` / `let else` / `while let` / let 链
> - `cargo run -p lab --bin c06_enum_size_niche`：枚举大小与空位优化
> - `cargo run -p lab --bin c06_recursive_enum`：`Box` 与递归枚举（链表、表达式树）
> - `cargo run -p lab --bin p06_state_machine`：**旗舰程序**：订单生命周期 + 红绿灯状态机（`cargo test -p lab --bin p06_state_machine` 跑测试）
>
> 难度：入门 → 进阶｜阅读时间：约 100 分钟

Swift 的 `enum` + `switch` 已经让你尝过「带关联值的枚举」的甜头——Rust 的枚举就是同一个东西（学术上叫**代数数据类型 ADT / 和类型 sum type / tagged union**），只是更彻底：
`Option<T>` 和 `Result<T, E>` 这两个标准库里最重要的类型都是枚举，语言里**没有 `null`**，「可能没有值」必须写进类型里，编译器强制你处理。

## 本章你会学到

- 定义枚举：单元 / 元组 / 结构体三种变体、变体携带数据、枚举的 `impl`
- `Option<T>`：Rust 怎么替代 `null`，以及一整套组合子（`map`、`and_then`、`ok_or`、`take`、`?` …）
- `match`：模式、绑定、穷尽性检查、`_` 兜底、守卫 `if`、`@` 绑定、范围、嵌套
- `if let`、`let ... else`、`while let`、let 链（edition 2024）与 `matches!`
- 枚举的内存大小、空位优化（Option 为什么不占额外空间）、递归枚举与 `Box`
- C 风格枚举、判别值与 `as`、`TryFrom`

---

## 6.1 定义枚举（Defining an Enum）

结构体表达「**且**」（这个东西同时有 A、B、C 字段）；枚举表达「**或**」（这个值是 A、B、C **之一**）。

### 最简单的枚举

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum IpAddrKind {
    V4,
    V6,
}

fn route(kind: IpAddrKind) -> &'static str {
    match kind {
        IpAddrKind::V4 => "走 v4 路由",
        IpAddrKind::V6 => "走 v6 路由",
    }
}

fn main() {
    let four = IpAddrKind::V4; // 变体被「命名空间」在枚举名下：用 :: 访问
    let six = IpAddrKind::V6;
    println!("{}, {}", route(four), route(six)); // 输出: 走 v4 路由, 走 v6 路由
}
```

变体（variant）**属于枚举的命名空间**，所以写 `IpAddrKind::V4`，同名变体在不同枚举里互不冲突。

### 枚举值（Enum Values）：变体可以携带数据

假设要同时存 IP 地址的「种类」与「地址」。用结构体可以这样：

```rust
enum IpAddrKind {
    V4,
    V6,
}

struct IpAddr {
    kind: IpAddrKind,
    address: String,
}

fn main() {
    let home = IpAddr { kind: IpAddrKind::V4, address: String::from("127.0.0.1") };
    let loopback = IpAddr { kind: IpAddrKind::V6, address: String::from("::1") };
    println!("{} {}", home.address, loopback.address);
}
```

但枚举可以更简洁：**直接把数据放进变体里**：

```rust
#[derive(Debug)]
enum IpAddr {
    V4(String),
    V6(String),
}

fn main() {
    let home = IpAddr::V4(String::from("127.0.0.1"));
    let loopback = IpAddr::V6(String::from("::1"));
    println!("{home:?} {loopback:?}"); // 输出: V4("127.0.0.1") V6("::1")
}
```

每个变体还能携带**不同类型、不同数量**的数据——这是结构体做不到的：

```rust
#[derive(Debug)]
enum IpAddr {
    V4(u8, u8, u8, u8), // 四个 u8
    V6(String),         // 一个 String
}

fn main() {
    let home = IpAddr::V4(127, 0, 0, 1);
    let loopback = IpAddr::V6(String::from("::1"));
    println!("{home:?} {loopback:?}"); // 输出: V4(127, 0, 0, 1) V6("::1")
}
```

> 💡 小知识：标准库里真正的 `std::net::IpAddr` 是 `enum IpAddr { V4(Ipv4Addr), V6(Ipv6Addr) }`——变体里装的是**独立的结构体**。变体可以装任何类型：字符串、数字、结构体，甚至另一个枚举。

#### 三种变体风格

```rust
#[derive(Debug)]
enum Message {
    Quit,                       // 单元变体：没有数据
    Move { x: i32, y: i32 },    // 结构体风格变体：具名字段
    Write(String),              // 元组风格变体：一个 String
    ChangeColor(u8, u8, u8),    // 元组风格变体：三个 u8
}

fn main() {
    let msgs = [
        Message::Quit,
        Message::Move { x: 3, y: -1 },
        Message::Write("hi".to_string()),
        Message::ChangeColor(255, 128, 0),
    ];
    for m in &msgs {
        println!("{m:?}");
    }
}
// 输出:
// Quit
// Move { x: 3, y: -1 }
// Write("hi")
// ChangeColor(255, 128, 0)
```

等价的「用结构体来写」要定义四个结构体：`QuitMessage`（单元）、`MoveMessage`（具名）、`WriteMessage(String)`、`ChangeColorMessage(i32, i32, i32)`，而它们是**四个不同的类型**，没法写出一个「接收任意消息」的函数。枚举把它们统一成**一个类型**，一个函数 `fn handle(m: Message)` 就能处理全部。

用错风格会报 E0533（`Move` 是结构体风格，不能当元组调用）：

```rust,compile_fail,E0533
enum Message {
    Move { x: i32, y: i32 },
}

fn main() {
    let m = Message::Move(1, 2);
}
```

```text
error[E0533]: expected value, found struct variant `Message::Move`
 --> ch06_e0533.rs:6:13
  |
6 |     let m = Message::Move(1, 2);
  |             ^^^^^^^^^^^^^ not a value
  |
help: you might have meant to create a new value of the struct
  |
6 -     let m = Message::Move(1, 2);
6 +     let m = Message::Move { x: /* value */, y: /* value */ };
  |
```

#### 枚举也有 `impl`

和结构体一样，用 `impl` 给枚举定义方法，方法里通常 `match self`：

```rust
#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}

impl Message {
    fn call(&self) -> String {
        match self {
            Message::Quit => "退出".to_string(),
            Message::Move { x, y } => format!("移动到 ({x}, {y})"),
            Message::Write(text) => format!("写入 {text:?}"),
            Message::ChangeColor(r, g, b) => format!("变色 #{r:02x}{g:02x}{b:02x}"),
        }
    }

    fn is_quit(&self) -> bool {
        matches!(self, Self::Quit) // 在 impl 内部可以写 Self::变体
    }
}

fn main() {
    let m = Message::ChangeColor(255, 128, 0);
    println!("{} {}", m.call(), m.is_quit()); // 输出: 变色 #ff8000 false
}
```

#### 变体构造器本身就是函数

`Message::Write` 的类型是 `fn(String) -> Message`，可以直接当函数传给 `map`：

```rust
#[derive(Debug)]
enum Shape {
    Circle(f64),
    Square(f64),
}

fn main() {
    let radii = [1.0, 2.5];
    let circles: Vec<Shape> = radii.iter().copied().map(Shape::Circle).collect();
    println!("{circles:?}"); // 输出: [Circle(1.0), Circle(2.5)]
    let _ = Shape::Square(1.0);
}
```

#### `use Enum::*`：把变体引入作用域

```rust
#[derive(Debug)]
enum Kind {
    V4,
    V6,
}

fn main() {
    {
        use Kind::*; // 局部引入：块内可以直接写 V4
        let k = V4;
        println!("{k:?}");
    }
    let _ = Kind::V6;
}
// 输出: V4
```

> ⚠️ 坑：对没有 `use` 的变体名写 `match`，编译器会把它当成**新变量绑定**，匹配任何值！
> 好在这个陷阱被 deny-by-default 的 lint 拦住了（E0170）：

```rust,compile_fail,E0170
enum Level {
    Low,
    High,
}

fn main() {
    let l = Level::Low;
    match l {
        Low => println!("low"),
        High => println!("high"),
    }
}
```

```text
error[E0170]: pattern binding `Low` is named the same as one of the variants of the type `Level`
 --> ch06_e0170.rs:9:9
  |
9 |         Low => println!("low"),
  |         ^^^ help: to match on the variant, qualify the path: `Level::Low`
  |
  = note: `#[deny(bindings_with_variant_name)]` on by default
```

> 🧠 对比：
> - **Swift**：`enum Message { case quit; case move(x: Int, y: Int); case write(String) }`——几乎一模一样，`switch` 对应 `match`。Swift 用 `indirect enum` 声明递归枚举，Rust 用 `Box`。
> - **C/C++/Java**：传统 `enum` 只是整数常量（Rust 里对应「C 风格枚举」，后面讲）。带数据的枚举在 C++ 里要用 `std::variant`，Java 里要用 `sealed interface` + `record`，Kotlin 里是 `sealed class`。
> - **TypeScript**：可辨识联合（discriminated union）`type Msg = {kind:'quit'} | {kind:'move', x:number, y:number}`。
> - **Python**：`dataclass` + `match`（3.10+），但没有穷尽性检查。

> 🔍 想不起名字时：「带数据的枚举」→ **代数数据类型 / sum type / tagged union / sealed class**；「关联值」→ variant 里的数据（payload）；「`switch` 的 Rust 版」→ `match`。

### `Option` 枚举：替代 `null`

`Option<T>` 编码了「一个值要么存在要么不存在」这个极常见的场景。标准库的定义：

```rust,ignore
enum Option<T> {
    None,
    Some(T),
}
```

`Option` 太常用，已经包含在 **prelude**（每个程序自动引入）里，`Some` 和 `None` 可以**不加 `Option::` 前缀**直接写。`<T>` 是**泛型参数**（第 10 章）：`Option<i32>` 是「可能有 `i32`」，`Option<String>` 是「可能有 `String`」。

```rust
fn main() {
    let some_number = Some(5);          // 推断为 Option<i32>
    let some_char = Some('e');          // Option<char>
    let absent_number: Option<i32> = None; // None 必须标注类型：编译器不知道这个 None 是「什么的 None」
    println!("{some_number:?} {some_char:?} {absent_number:?}"); // 输出: Some(5) Some('e') None
}
```

忘了标注类型会报 E0282：

```rust,compile_fail,E0282
fn main() {
    let x = None;
    println!("{}", x.is_none());
}
```

```text
error[E0282]: type annotations needed for `Option<_>`
 --> ch06_e0282.rs:2:9
  |
2 |     let x = None;
  |         ^   ---- type must be known at this point
  |
help: consider giving `x` an explicit type, where the type for type parameter `T` is specified
  |
2 |     let x: Option<T> = None;
  |          +++++++++++
```

**为什么 `Option<T>` 比 `null` 好？** 因为 `Option<i8>` 和 `i8` 是**不同的类型**，编译器不会让你把「可能没有的值」当「一定有的值」用：

```rust,compile_fail,E0277
fn main() {
    let x: i8 = 5;
    let y: Option<i8> = Some(5);

    let sum = x + y;
}
```

```text
error[E0277]: cannot add `Option<i8>` to `i8`
   --> ch06_e0277_add.rs:5:17
    |
  5 |     let sum = x + y;
    |                 ^ no implementation for `i8 + Option<i8>`
    |
    = help: the trait `Add<Option<i8>>` is not implemented for `i8`
```

（后面还有一长串「实现了 `Add` 的其他类型」列表，这里省略。）

同样，对 `Option<String>` 直接调 `String` 的方法也不行，编译器还会提示 `expect`：

```rust,compile_fail,E0599
fn main() {
    let name: Option<String> = Some(String::from("a"));
    println!("{}", name.to_uppercase());
}
```

```text
error[E0599]: no method named `to_uppercase` found for enum `Option<T>` in the current scope
   --> ch06_e0599_opt.rs:3:25
    |
  3 |     println!("{}", name.to_uppercase());
    |                         ^^^^^^^^^^^^ method not found in `Option<String>`
    |
note: the method `to_uppercase` exists on the type `String`
help: consider using `Option::expect` to unwrap the `String` value, panicking if the value is an `Option::None`
    |
  3 |     println!("{}", name.expect("REASON").to_uppercase());
    |                        +++++++++++++++++
```

你**必须先显式处理 `None` 的情况**，才能拿到里面的 `T`。这就消灭了「十亿美元的错误」——null 引用（托尼·霍尔语）导致的空指针崩溃：
**只要类型不是 `Option<T>`，你就可以放心地假定它不是空**。

> 🧠 对比：
> - **Swift**：`Optional<T>` 正是同一个东西，`T?` 是语法糖；`if let x = opt`、`guard let`、`??`、`?.`、`!` 在 Rust 里分别对应 `if let`、`let else`、`unwrap_or`、`map`/`and_then`/`?`、`unwrap()`。
> - **Kotlin**：`T?`；**Java**：`Optional<T>`（但引用类型仍然可以是 `null`，不强制）；**Go**：返回 `(T, bool)` 或 `nil`；**C/ObjC**：`NULL`/`nil`（ObjC 给 `nil` 发消息返回 0，会悄悄吞掉 bug）。

> 💡 小知识：`Option<T>` **不是**自动解包成 `T` 的——这是故意的。Rust 里没有「隐式 `!`」。`unwrap()` 是最直接的取值方式，`None` 时 **panic**；正式代码尽量用 `match`/`if let`/组合子。
> 完整的 `Option<T>` 方法见 [`std::option::Option`](https://doc.rust-lang.org/std/option/enum.Option.html)，下面「Option 组合子」一节整理了最常用的。

### Option 组合子（Option Combinators）

`Option` 的大部分方法都是「接收一个函数或默认值，返回新的 `Option`」，写起来比 `match` 短。最常用的：

| 想做什么 | 写法 | 结果 |
|---|---|---|
| 有值时变换，`None` 原样返回 | `map(f)` | `Option<U>` |
| 变换函数自己返回 `Option`（避免 `Option<Option<T>>`） | `and_then(f)` | `Option<U>` |
| 条件不满足就变成 `None` | `filter(p)` | `Option<T>` |
| 给 `None` 一个兜底值 | `unwrap_or(v)` / `unwrap_or_else(f)` / `unwrap_or_default()` | `T` |
| 转成 `Result` | `ok_or(e)` / `ok_or_else(f)` | `Result<T, E>` |
| `None` 时换一个 `Option` | `or(o)` / `or_else(f)` / `xor(o)` | `Option<T>` |
| 两个都有值时合成元组 | `zip(o)` | `Option<(T, U)>` |
| 借用内部而不搬走 | `as_ref()` / `as_mut()` / `as_deref()` | 引用形式的 `Option` |
| 拿出值，原地留下 `None` | `take()` | `Option<T>` |
| `None` 时先填入再借出可变引用 | `get_or_insert_with(f)` | `&mut T` |
| 判断内部值是否满足条件 | `is_some_and(p)` | `bool` |
| `Option<&T>` 变 `Option<T>` | `copied()` / `cloned()` | `Option<T>` |

```rust
fn half_of_first(v: &[i32]) -> Option<i32> {
    let first = v.first()?; // 空切片时 ? 直接返回 None
    Some(first / 2)
}

fn main() {
    let a: Option<i32> = Some(4);
    let b: Option<i32> = None;

    assert_eq!(a.map(|x| x * 2), Some(8));
    assert_eq!(b.map(|x| x * 2), None);

    let half = |x: i32| if x % 2 == 0 { Some(x / 2) } else { None };
    assert_eq!(a.and_then(half), Some(2));
    assert_eq!(Some(3).and_then(half), None);

    assert_eq!(b.unwrap_or(0), 0);
    assert_eq!(b.unwrap_or_else(|| -1), -1); // 闭包只在 None 时才执行
    assert_eq!(b.unwrap_or_default(), 0);

    assert_eq!(b.ok_or("没有值"), Err("没有值"));
    assert_eq!(a.ok_or("没有值"), Ok(4));

    assert_eq!(a.filter(|x| *x > 10), None);
    assert_eq!(b.or(Some(9)), Some(9));
    assert_eq!(a.xor(b), Some(4)); // 只有一边有值
    assert_eq!(a.zip(Some('x')), Some((4, 'x')));

    let mut c = Some(String::from("hi"));
    let got = c.take();
    assert_eq!(got.as_deref(), Some("hi"));
    assert_eq!(c, None);

    let mut d: Option<u32> = None;
    *d.get_or_insert_with(|| 7) += 1;
    assert_eq!(d, Some(8));

    let name: Option<String> = Some("Ann".to_string());
    assert_eq!(name.as_ref().map(|s| s.len()), Some(3));
    assert!(name.is_some()); // as_ref 没有搬走 name

    assert!(a.is_some_and(|x| x > 3));
    assert_eq!(vec![1, 2].first().copied(), Some(1));

    assert_eq!(half_of_first(&[10, 3]), Some(5));
    assert_eq!(half_of_first(&[]), None);
}
```

> ⚠️ 坑：`unwrap_or(f())` 会**无论如何都执行** `f()`；需要惰性计算时用 `unwrap_or_else(|| f())`。
> `map` 的闭包返回 `Option` 时结果是 `Option<Option<U>>`，应该用 `and_then`。

> 🧠 对比：Swift 的 `opt?.foo`、`opt ?? default`、`opt.map { }` 分别对应 Rust 的 `and_then`/`map`、`unwrap_or`，Kotlin 的 `?.let { }` 对应 `map`。


### C 风格枚举：判别值与 `as`

所有变体都不带数据的枚举叫 **C 风格枚举**（fieldless enum）。每个变体有一个**判别值（discriminant）**，默认从 0 开始递增，也可以手工指定：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)] // 指定底层整数类型；不写默认是 isize 的语义（编译器可以选更小的存储）
enum Weekday {
    Mon = 1, // 手工指定起点
    Tue,     // 自动 +1 → 2
    Wed,     // 3
    Thu,
    Fri,
    Sat = 10, // 也可以跳着写
    Sun,      // 11
}

fn main() {
    println!("{} {} {} {}", Weekday::Mon as u8, Weekday::Tue as u8, Weekday::Sat as u8, Weekday::Sun as u8);
    // 输出: 1 2 10 11
    println!("{}", std::mem::size_of::<Weekday>()); // 输出: 1
    let _ = (Weekday::Wed, Weekday::Thu, Weekday::Fri);
}
```

**枚举 → 整数** 可以用 `as`（总是安全）。**整数 → 枚举没有 `as`**（因为不是每个整数都有对应变体）：

```rust,compile_fail,E0605
#[derive(Debug)]
enum Weekday {
    Mon = 1,
    Tue,
}

fn main() {
    let w = 2u8 as Weekday;
    println!("{w:?}");
}
```

```text
error[E0605]: non-primitive cast: `u8` as `Weekday`
 --> ch06_e0605.rs:8:13
  |
8 |     let w = 2u8 as Weekday;
  |             ^^^^^^^^^^^^^^ an `as` expression can only be used to convert between primitive types or to coerce to a specific trait object
```

要反向转换，自己实现 `TryFrom<u8>`（Rust 2021 起 `TryFrom`/`TryInto` 已经在 prelude 里，不用 `use`）：

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum Weekday {
    Mon = 1,
    Tue = 2,
    Sat = 10,
}

impl TryFrom<u8> for Weekday {
    type Error = String;
    fn try_from(n: u8) -> Result<Self, Self::Error> {
        Ok(match n {
            1 => Weekday::Mon,
            2 => Weekday::Tue,
            10 => Weekday::Sat,
            other => return Err(format!("{other} 不是合法的星期值")),
        })
    }
}

fn main() {
    println!("{:?}", Weekday::try_from(10u8)); // 输出: Ok(Sat)
    let r: Result<Weekday, _> = 7u8.try_into(); // 实现了 TryFrom 就白送 TryInto
    println!("{r:?}");                          // 输出: Err("7 不是合法的星期值")
}
```

判别值重复是编译错误（E0081）：

```rust,compile_fail,E0081
enum Weekday {
    Mon = 1,
    Tue = 1,
}

fn main() {}
```

```text
error[E0081]: discriminant value `1` assigned more than once
 --> ch06_e0081.rs:1:1
  |
1 | enum Weekday {
  | ^^^^^^^^^^^^
2 |     Mon = 1,
  |           - `1` assigned here
3 |     Tue = 1,
  |           - `1` assigned here
```

带数据的枚举也能指定判别值（Rust 1.66 起），但**不能用 `as` 转换**，要用 `std::mem::discriminant` 比较「是不是同一个变体」：

```rust
use std::mem;

#[derive(Debug)]
#[repr(u8)]
enum Op {
    Push(i32) = 1,
    Pop = 2,
}

fn main() {
    let a = Op::Push(10);
    let b = Op::Push(99);
    println!("{}", mem::discriminant(&a) == mem::discriminant(&b)); // 输出: true  同一个变体，数据不同
    println!("{}", mem::discriminant(&a) == mem::discriminant(&Op::Pop)); // 输出: false
    let _ = (&a, &b);
}
```

> 🛠️ 社区实践：「整数/字符串 ↔ 枚举」的样板代码用 crate 生成：`num_enum`（`TryFromPrimitive` / `IntoPrimitive`）、`strum`（`Display` / `FromStr` / `EnumIter` / `EnumString`，枚举转字符串和遍历所有变体）、`enum-iterator`。
> 想**遍历所有变体**？标准库没有，手写数组 `[Level::Low, Level::Mid, Level::High]` 或用 `strum::EnumIter`。

> 🔍 想不起名字时：「枚举的整数值」→ **discriminant（判别值）**；「枚举转整数」→ `as`；「整数转枚举」→ `TryFrom` / `num_enum`；「是不是同一个变体」→ `mem::discriminant` / `matches!`。

---

## 6.2 `match` 控制流结构（The match Control Flow Construct）

`match` 把一个值依次与一系列**模式（pattern）**比较，执行第一个匹配成功的分支。
它的杀手锏是**穷尽性检查**：编译器验证你**覆盖了所有可能**。

```rust
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}

fn main() {
    println!("{}", value_in_cents(Coin::Dime)); // 输出: 10
    let _ = (Coin::Penny, Coin::Nickel, Coin::Quarter);
}
```

- 每个**分支（arm）**由 `模式 => 表达式` 组成，用逗号分隔；整个 `match` 是一个**表达式**，值就是命中分支的值，所以**所有分支的类型必须相同**。
- 分支要写多行用花括号：`Coin::Penny => { println!("幸运硬币！"); 1 }`，花括号后不需要逗号。
- 分支顺序重要：自上而下，**第一个匹配的生效**。
- 与 `if` 的区别：`if` 要求条件是 `bool`，`match` 可以匹配**任何类型**的值，并且能解构。

分支类型不一致：

```rust,compile_fail,E0308
fn main() {
    let n = 3;
    let s = match n {
        1 => "one",
        _ => 2,
    };
}
```

```text
error[E0308]: `match` arms have incompatible types
 --> ch06_e0308_arms.rs:5:14
  |
3 |       let s = match n {
  |  _____________-
4 |         1 => "one",
  |              ----- this is found to be of type `&str`
5 |         _ => 2,
  |              ^ expected `&str`, found integer
6 |     };
  |     - `match` arms have incompatible types
```

### 绑定值的模式（Patterns That Bind to Values）

模式可以**解构**变体并把里面的数据绑定到变量。硬币例子：25 美分硬币的背面按州设计不同图案：

```rust
#[derive(Debug)] // 这样可以直接打印州
enum UsState {
    Alabama,
    Alaska,
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState), // 变体携带州
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => { // state 绑定到变体里的 UsState
            println!("State quarter from {state:?}!");
            25
        }
    }
}

fn main() {
    println!("{}", value_in_cents(Coin::Quarter(UsState::Alaska)));
    // 输出:
    // State quarter from Alaska!
    // 25
    let _ = (Coin::Penny, Coin::Nickel, Coin::Dime, Coin::Quarter(UsState::Alabama));
}
```

### `Option<T>` 的 `match` 模式（Matching with `Option<T>`）

```rust
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1), // i 绑定到 Some 里的 i32
    }
}

fn main() {
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
    println!("{six:?} {none:?}"); // 输出: Some(6) None
}
```

执行 `plus_one(Some(5))`：`Some(5)` 与 `None` 不匹配；与 `Some(i)` 匹配，`i = 5`，求值 `Some(5 + 1)`。
这种「拆开 Option → 处理 → 再装回 Option」的模式非常常见，所以有 `map`（`x.map(|i| i + 1)`），后面的「Option 组合子」一节会讲。

### 匹配是穷尽的（Matches Are Exhaustive）

漏掉 `None`：

```rust,compile_fail,E0004
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        Some(i) => Some(i + 1),
    }
}

fn main() {
    println!("{:?}", plus_one(Some(1)));
}
```

```text
error[E0004]: non-exhaustive patterns: `None` not covered
   --> ch06_e0004_opt.rs:2:11
    |
  2 |     match x {
    |           ^ pattern `None` not covered
    |
note: `Option<i32>` defined here
   --> .../library/core/src/option.rs:597:1
    |
597 | pub enum Option<T> {
    | ^^^^^^^^^^^^^^^^^^
...
601 |     None,
    |     ---- not covered
    = note: the matched value is of type `Option<i32>`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
    |
  3 ~         Some(i) => Some(i + 1),
  4 ~         None => todo!(),
    |
```

自定义枚举漏变体、整数没覆盖全，同样会被抓到：

```rust,compile_fail,E0004
enum Coin {
    Penny,
    Nickel,
    Dime,
}

fn value(c: Coin) -> u8 {
    match c {
        Coin::Penny => 1,
        Coin::Nickel => 5,
    }
}

fn main() {
    println!("{}", value(Coin::Dime));
}
```

```text
error[E0004]: non-exhaustive patterns: `Coin::Dime` not covered
  --> ch06_e0004_enum.rs:8:11
   |
 8 |     match c {
   |           ^ pattern `Coin::Dime` not covered
   |
note: `Coin` defined here
  --> ch06_e0004_enum.rs:1:6
   |
 1 | enum Coin {
   |      ^^^^
...
 4 |     Dime,
   |     ---- not covered
   = note: the matched value is of type `Coin`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
10 ~         Coin::Nickel => 5,
11 ~         Coin::Dime => todo!(),
   |
```

```rust,compile_fail,E0004
fn main() {
    let n: u8 = 200;
    let s = match n {
        0 => "zero",
        1..=99 => "small",
        100..=254 => "big",
    };
    println!("{s}");
}
```

```text
error[E0004]: non-exhaustive patterns: `u8::MAX` not covered
 --> ch06_e0004_u8.rs:3:19
  |
3 |     let s = match n {
  |                   ^ pattern `u8::MAX` not covered
  |
  = note: the matched value is of type `u8`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
  |
6 ~         100..=254 => "big",
7 ~         u8::MAX => todo!(),
  |
```

编译器连 `u8` 的值域都算进去了。写成 `100..=255` 才完整。

> 💡 小知识：穷尽性检查带来**重构保险**。给枚举**新增一个变体**，所有没写 `_` 的 `match` 立刻编译失败，列出你需要更新的每一处。这是 Rust「大型代码库里放心改」的重要原因之一。
> 这也是为什么公共库有时会故意加 `#[non_exhaustive]`（第 5 章）：强迫下游写 `_` 分支，这样库作者加变体不算破坏性变更。

### 通配模式与 `_` 占位符（Catch-All Patterns and the `_` Placeholder）

只关心少数几个值，其余统一处理：

```rust
fn main() {
    let dice_roll = 9;
    match dice_roll {
        3 => println!("加帽子"),
        7 => println!("去掉帽子"),
        other => println!("走 {other} 步"), // 兜底：other 绑定了值，可以使用
    }
    // 输出: 走 9 步
}
```

- **命名兜底**（`other`）：要用到那个值时。必须放在**最后**。
- **`_`**：不用值时。`_` **不绑定**、不移动、没有「未使用变量」警告。
- 什么都不想做：用单元值 `()`：

```rust
fn main() {
    let dice_roll = 9;
    match dice_roll {
        3 => println!("加帽子"),
        7 => println!("去掉帽子"),
        _ => (), // 其他情况什么也不做
    }
}
```

兜底分支放在前面会让后面的分支永远到不了，编译器给**警告**（不是错误）：

```text
warning: unreachable pattern
 --> ch06_unreachable.rs:5:9
  |
4 |         _ => println!("any"),
  |         - matches any value
5 |         3 => println!("three"),
  |         ^ no value can reach this
  |
  = note: `#[warn(unreachable_patterns)]` (part of `#[warn(unused)]`) on by default
```

> ⚠️ 坑：**对枚举写 `_ =>` 要三思**。以后新增变体时编译器不会再提醒你更新这个 `match`，Bug 就悄悄混进去了。
> 对「不会变的」类型（整数、字符串、`Option`）写 `_` 没问题；对**你自己的、会演进的枚举**，倾向把变体全部列出来（clippy 有 `wildcard_enum_match_arm` 可开启，默认关闭）。

下面一节把 `match` 能写的模式全部讲完。这些在第 19 章会再系统整理，但**现在就应该会用**。

### 模式的完整工具箱（配套 demo：`c06_match_patterns`）

| 模式 | 写法 | 例子 |
|---|---|---|
| 字面量 | `1`、`'a'`、`true`、`"str"` | `3 => …` |
| 变量绑定 | `x`、`mut x` | `n => …`（匹配一切） |
| 通配 | `_` | `_ => …` |
| 多选（or） | `a \| b` | `1 \| 2 \| 3 => …` |
| 范围 | `a..=b`、`a..b`、`a..`、`..=b` | `'a'..='z'`、`10..100`、`100..` |
| 常量 | 用 `const` 名 | `LIMIT => …` |
| 解构元组 | `(a, b)` | `(0, y) => …` |
| 解构结构体 | `P { x, y: 0 }` / `P { x, .. }` | |
| 解构枚举 | `Some(x)` / `Shape::Rect { w, h }` | |
| 数组/切片 | `[a, b]` / `[first, .., last]` / `[first, rest @ ..]` | |
| 引用 | `&x` / `&mut x` | `&(a, b)` |
| `@` 绑定 | `n @ 1..=12` | 测试范围并同时拿到值 |
| 忽略剩余 | `..` | `Point { x, .. }` |
| 守卫 | `模式 if 条件` | `Some(n) if n > 3 => …` |

```rust
fn main() {
    // 多选、范围、常量模式
    const LIMIT: i32 = 100;
    for x in [1, 5, 42, 100, 250, -3] {
        let kind = match x {
            1 | 2 | 3 => "很小",
            4..=9 => "小",
            LIMIT => "正好等于常量 LIMIT",
            10..LIMIT => "中", // 半开范围模式 a..b（Rust 1.80 起稳定）
            LIMIT.. => "大",   // 半开范围 a..
            i32::MIN..=0 => "非正数",
        };
        print!("{x}:{kind} ");
    }
    println!();
    // 输出: 1:很小 5:小 42:中 100:正好等于常量 LIMIT 250:大 -3:非正数

    for c in ['a', 'Z', '5', '中'] {
        let k = match c {
            'a'..='z' => "小写",
            'A'..='Z' => "大写",
            '0'..='9' => "数字",
            c if c.is_alphabetic() => "其它文字", // 守卫
            _ => "其它",
        };
        print!("{c}:{k} ");
    }
    println!();
    // 输出: a:小写 Z:大写 5:数字 中:其它文字
}
```

#### 匹配守卫（match guard）

`模式 if 条件`：模式匹配成功后再检查额外条件。

```rust
fn main() {
    for n in [2, 3, -4, 0] {
        let desc = match n {
            n if n < 0 => "负数".to_string(),
            0 => "零".to_string(),
            n if n % 2 == 0 => format!("正偶数 {n}"),
            n => format!("正奇数 {n}"),
        };
        print!("{desc}; ");
    }
    println!();
    // 输出: 正偶数 2; 正奇数 3; 负数; 零;
}
```

> ⚠️ 坑：**守卫条件不参与穷尽性检查**。`match x { n if n < 0 => .., n if n >= 0 => .. }` 编译器看不出这两个覆盖了所有整数，仍会要求 `_` 兜底。
> 另外，`1 | 2 if cond` 的 `cond` 作用于**整个** `1 | 2`，不是只作用于 `2`。

#### `@` 绑定：既测试又拿值

```rust
fn main() {
    for id in [3, 9, 15] {
        match id {
            small @ 1..=5 => println!("{id}: 小编号 {small}"),
            mid @ (6..=10 | 20..=30) => println!("{id}: 中编号 {mid}"), // @ 后面可接带括号的 | 模式
            other => println!("{id}: 其它编号 {other}"),
        }
    }
    // 输出:
    // 3: 小编号 3
    // 9: 中编号 9
    // 15: 其它编号 15

    if let Some(n @ 1..=9) = Some(7) {
        println!("绑定到 n = {n}"); // 输出: 绑定到 n = 7
    }
}
```

#### 嵌套、结构体、元组、切片模式

```rust
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
enum Shape {
    Circle { r: f64 },
    Rect { w: f64, h: f64 },
    Triangle(f64, f64, f64),
}

fn main() {
    // 结构体模式：字面量 + 绑定混用
    let p = Point { x: 0, y: 7 };
    match p {
        Point { x: 0, y } => println!("在 y 轴上，y = {y}"),
        Point { x, y: 0 } => println!("在 x 轴上，x = {x}"),
        Point { x, y } => println!("普通点 ({x}, {y})"),
    }
    // 输出: 在 y 轴上，y = 7

    // 枚举 + 守卫 + 解构
    let shapes = [Shape::Circle { r: 1.0 }, Shape::Rect { w: 4.0, h: 4.0 }, Shape::Triangle(3.0, 4.0, 5.0)];
    for s in &shapes {
        let area = match s {
            Shape::Circle { r } => std::f64::consts::PI * r * r,
            Shape::Rect { w, h } if (w - h).abs() < f64::EPSILON => w * w, // 守卫识别正方形
            Shape::Rect { w, h } => w * h,
            Shape::Triangle(a, b, c) => {
                let p = (a + b + c) / 2.0; // 海伦公式
                (p * (p - a) * (p - b) * (p - c)).sqrt()
            }
        };
        println!("{s:?} 面积 = {area:.2}");
    }
    // 输出:
    // Circle { r: 1.0 } 面积 = 3.14
    // Rect { w: 4.0, h: 4.0 } 面积 = 16.00
    // Triangle(3.0, 4.0, 5.0) 面积 = 6.00

    // 元组 match：同时判断多个值（FizzBuzz）
    for i in [3, 5, 15, 7] {
        let out = match (i % 3, i % 5) {
            (0, 0) => "FizzBuzz".to_string(),
            (0, _) => "Fizz".to_string(),
            (_, 0) => "Buzz".to_string(),
            _ => i.to_string(),
        };
        print!("{out} ");
    }
    println!();
    // 输出: Fizz Buzz FizzBuzz 7
}
```

模式写错形状时的错误信息：

```rust,compile_fail,E0023
enum Message {
    ChangeColor(u8, u8, u8),
}

fn main() {
    let m = Message::ChangeColor(1, 2, 3);
    match m {
        Message::ChangeColor(r, g) => println!("{r} {g}"),
    }
}
```

```text
error[E0023]: this pattern has 2 fields, but the corresponding tuple variant has 3 fields
 --> ch06_e0023.rs:8:30
  |
2 |     ChangeColor(u8, u8, u8),
  |                 --  --  -- tuple variant has 3 fields
...
8 |         Message::ChangeColor(r, g) => println!("{r} {g}"),
  |                              ^  ^ expected 3 fields, found 2
  |
help: use `_` to explicitly ignore each field
  |
8 |         Message::ChangeColor(r, g, _) => println!("{r} {g}"),
  |                                  +++
```

#### 匹配引用、`Box`、`ref`（预览，第 19 章详述）

匹配**值**时，模式里的绑定会**移动**非 `Copy` 数据；匹配**引用**（`match &x`）时，编译器把绑定自动变成引用（默认绑定模式）：

```rust
fn main() {
    let name = Some(String::from("小明"));
    match &name {
        Some(s) => println!("借用：s 是 &String = {s}"), // 不搬走
        None => {}
    }
    println!("name 仍可用：{name:?}");

    let mut counter = Some(1);
    match &mut counter {
        Some(n) => *n += 10, // 匹配 &mut：n 是 &mut i32
        None => {}
    }
    println!("{counter:?}"); // 输出: Some(11)
}
// 输出:
// 借用：s 是 &String = 小明
// name 仍可用：Some("小明")
// Some(11)
```

若直接 `match name { Some(s) => … }`，`s` 会把 `String` 搬出来，`name` 之后就不可用了：

```rust,compile_fail,E0382
enum Message {
    Text(String),
    Ping,
}

fn main() {
    let msg = Message::Text(String::from("hi"));
    match msg {
        Message::Text(s) => println!("{s}"),
        Message::Ping => {}
    }
    match msg {
        Message::Text(s) => println!("{s}"),
        Message::Ping => {}
    }
}
```

```text
error[E0382]: use of moved value
  --> ch06_e0382_match.rs:13:23
   |
 9 |         Message::Text(s) => println!("{s}"),
   |                       - value moved here
...
13 |         Message::Text(s) => println!("{s}"),
   |                       ^ value used here after move
   |
   = note: move occurs because value has type `String`, which does not implement the `Copy` trait
help: borrow this binding in the pattern to avoid moving the value
   |
 9 |         Message::Text(ref s) => println!("{s}"),
   |                       +++
```

> 💡 小知识：`ref` / `ref mut` 是「老式」的借用绑定写法（`Some(ref s)`），现代 Rust 用 `match &x` 更多。`&` 也可以出现在模式里（`let &(a, b) = &pair;`），表示「解引用后匹配」。

#### 匹配 `Box` 里的内容

`box` 模式在稳定版里不可用。要匹配 `Box<Expr>` 内部，先 `as_ref()` / 解引用得到 `&Expr`：

```rust
#[derive(Debug)]
enum Expr {
    Num(i64),
    Neg(Box<Expr>),
}

fn describe(e: &Expr) -> String {
    match e {
        Expr::Neg(inner) => match inner.as_ref() { // inner: &Box<Expr> → as_ref() 得到 &Expr
            Expr::Neg(inner2) => format!("双重取反，化简为 {inner2:?}"),
            other => format!("单次取反 {other:?}"),
        },
        Expr::Num(n) => format!("数字 {n}"),
    }
}

fn main() {
    let e = Expr::Neg(Box::new(Expr::Neg(Box::new(Expr::Num(5)))));
    println!("{}", describe(&e)); // 输出: 双重取反，化简为 Num(5)
}
```

如果想把 `Box` 里的值**搬出来**，对 `Box` 解引用（只有 `Box` 允许搬出）：`*b`；但在 `&Expr` 后面搬会 E0507：

```rust,compile_fail,E0507
enum Expr {
    Num(i64),
    Neg(Box<Expr>),
}

fn inner(e: &Expr) -> Expr {
    match e {
        Expr::Neg(b) => **b,
        Expr::Num(n) => Expr::Num(*n),
    }
}

fn main() {}
```

```text
error[E0507]: cannot move out of `**b` which is behind a shared reference
 --> ch06_e0507_box.rs:8:25
  |
8 |         Expr::Neg(b) => **b,
  |                         ^^^ move occurs because `**b` has type `Expr`, which does not implement the `Copy` trait
  |
note: if `Expr` implemented `Clone`, you could clone the value
 --> ch06_e0507_box.rs:1:1
  |
1 | enum Expr {
  | ^^^^^^^^^ consider implementing `Clone` for this type
...
8 |         Expr::Neg(b) => **b,
  |                         --- you could clone this value
```

其它与模式相关的错误：

```rust,compile_fail,E0026
enum Shape {
    Rect { w: f64, h: f64 },
}

fn main() {
    let s = Shape::Rect { w: 1.0, h: 2.0 };
    match s {
        Shape::Rect { w, height } => println!("{w} {height}"),
    }
}
```

```text
error[E0026]: variant `Shape::Rect` does not have a field named `height`
 --> ch06_e0026.rs:8:26
  |
8 |         Shape::Rect { w, height } => println!("{w} {height}"),
  |                          ^^^^^^
  |                          |
  |                          variant `Shape::Rect` does not have this field
  |                          help: `Shape::Rect` has a field named `h`
```

（紧接着还会报 E0027：模式没有提到字段 `h`。）

```rust,compile_fail,E0408
fn main() {
    let v = Some(1);
    match v {
        Some(x) | None => {}
    }
}
```

```text
error[E0408]: variable `x` is not bound in all patterns
 --> ch06_e0408.rs:4:19
  |
4 |         Some(x) | None => {}
  |              -    ^^^^ pattern doesn't bind `x`
  |              |
  |              variable not in all patterns
```

#### `matches!` 宏与 `match` 作为表达式

只想知道「是不是这种模式」得到一个 `bool`：

```rust
fn main() {
    let c = Some(5);
    println!("{}", matches!(c, Some(_)));              // 输出: true
    println!("{}", matches!(c, Some(n) if n > 3));     // 输出: true  支持守卫
    println!("{}", matches!('x', 'a'..='z' | 'A'..='Z')); // 输出: true  支持范围与 |

    // match 是表达式：值可以直接赋给变量
    let label = match 5 {
        n if n > 3 => "大",
        _ => "小",
    };
    println!("{label}"); // 输出: 大

    // 发散分支：continue / return / panic! 的类型是 !，可以与任意类型统一
    let mut sum = 0;
    for s in ["1", "x", "3"] {
        let n: i32 = match s.parse() {
            Ok(n) => n,
            Err(_) => continue, // 类型 !，所以整个 match 仍是 i32
        };
        sum += n;
    }
    println!("{sum}"); // 输出: 4
}
```

> 🧠 对比：
> - **Swift** 的 `switch` 同样要求穷尽，`case let .some(x) where x > 3` ≈ Rust 的 `Some(x) if x > 3`；Swift 要求每个 case 显式 `break`/`fallthrough` 语义不同，Rust 的 `match` **没有 fallthrough**。
> - **C/Java** 的 `switch` 只能匹配整数/字符串/枚举常量，不能解构、不要求穷尽、会 fallthrough。
> - **Python 3.10** `match` 语法借鉴自 Rust/Scala，但不强制穷尽。
> - **Go** 的 `switch` 不能解构，type switch 只做类型判断。

> 🔍 想不起名字时：「switch 的 Rust 版」→ `match`；「解构」→ destructuring / 模式；「`case x where cond`」→ 匹配守卫 `if`；「既测范围又拿值」→ `@` 绑定；「判断是不是某变体」→ `matches!`。

## 6.3 简洁的控制流：`if let` 与 `let ... else`（Concise Control Flow with `if let` and `let...else`）

`match` 必须处理所有分支，只关心一种情况时就要写 `_ => ()` 这样的噪音。`if let`、`let ... else`、`while let` 和 let 链（let chains）让代码在这些场景下更短。它们都是 `match` 的语法糖或变体，代价是**放弃或改变了穷尽性检查**，所以要知道它们各自适合什么场景。

### `if let`：只关心一种情况

```rust
fn main() {
    let config_max = Some(3u8);

    // match 版本：_ => () 是噪音
    match config_max {
        Some(max) => println!("最大值被设置为 {max}"),
        _ => (),
    }

    // if let 版本：等价，更短
    if let Some(max) = config_max {
        println!("最大值被设置为 {max}");
    }
    // 输出两次: 最大值被设置为 3
}
```

`if let PATTERN = EXPR { .. }` 只在模式匹配时执行块。它不要求穷尽：以后给枚举新增变体，编译器不会提醒你这里需要处理。

### `if let ... else` 与 `else if let`

`else` 对应 `match` 里的 `_` 分支，并且可以串联 `else if let`：

```rust
#[derive(Debug)]
enum Coin {
    Penny,
    Quarter(&'static str), // 变体携带州名
}

fn main() {
    let coins = [Coin::Penny, Coin::Quarter("Alaska")];
    for coin in &coins {
        if let Coin::Quarter(state) = coin {
            println!("25 分硬币，来自 {state}");
        } else {
            println!("其它硬币：{coin:?}");
        }
    }
    // 输出:
    // 其它硬币：Penny
    // 25 分硬币，来自 Alaska

    let a: Option<i32> = None;
    let b: Option<i32> = Some(7);
    if let Some(x) = a {
        println!("a = {x}");
    } else if let Some(y) = b {
        println!("b = {y}");
    } else {
        println!("都没有");
    }
    // 输出: b = 7
}
```

### `let ... else`：失败就提前离开

`let PATTERN = EXPR else { 发散代码 };`：模式匹配成功时，绑定的变量在**当前整个块**里可用；失败时执行 `else` 块，而 `else` 块**必须发散**（`return`、`break`、`continue`、`panic!` 之一），让「快乐路径」不缩进：

```rust
// 用嵌套 if let 写：成功路径被缩进在里面
fn parse_nested(line: &str) -> Option<(&str, i32)> {
    if let Some((k, v)) = line.split_once('=') {
        if let Ok(n) = v.trim().parse::<i32>() {
            Some((k.trim(), n))
        } else {
            None
        }
    } else {
        None
    }
}

// 用 let ... else 写：失败分支立刻返回，成功路径平铺
fn parse_flat(line: &str) -> Option<(&str, i32)> {
    let Some((k, v)) = line.split_once('=') else {
        return None;
    };
    let Ok(n) = v.trim().parse::<i32>() else {
        return None;
    };
    Some((k.trim(), n))
}

fn main() {
    assert_eq!(parse_nested("width = 30"), Some(("width", 30)));
    assert_eq!(parse_flat("width = 30"), Some(("width", 30)));
    assert_eq!(parse_flat("height=abc"), None);
    assert_eq!(parse_flat("no_equals"), None);
}
```

`else` 块不发散就是编译错误。下面「常见编译错误」里有完整的诊断信息。

> 💡 小知识：`let ... else` 不只能用在函数里。在循环里用 `continue` 作为发散分支，跳过解析失败的那一项，是很常见的写法。

### `while let`：反复解构直到失败

`while let PATTERN = EXPR { .. }` 每轮求值并尝试匹配，失败就退出循环。最常见的用法是从栈或迭代器里取值：

```rust
fn main() {
    let mut stack = vec![1, 2, 3];
    let mut popped = Vec::new();
    while let Some(top) = stack.pop() {
        popped.push(top);
    }
    assert_eq!(popped, vec![3, 2, 1]);
    assert!(stack.is_empty());
}
```

### let 链（let chains）：`if` 条件里写多个 `let` 和 `&&`

Rust 2024 edition 中，`if` 和 `while` 的条件可以用 `&&` 串起多个 `let` 和布尔表达式（Rust 1.88 起稳定，仅限 `edition 2024`）：

```rust,edition2024
fn main() {
    let user: Option<&str> = Some("alice");
    let age: Option<u32> = Some(20);

    // 以前要嵌套三层：if let Some(u) = user { if let Some(a) = age { if a >= 18 { .. } } }
    if let Some(u) = user
        && let Some(a) = age
        && a >= 18
    {
        assert_eq!(u, "alice");
        assert_eq!(a, 20);
    } else {
        panic!("应该进入这个分支");
    }
}
```

限制：let 链里只能用 `&&`，不能用 `||`；只能用在 `if` 和 `while` 的条件中；2021 edition 写会报错。

> ⚠️ 坑：`if let` 没有穷尽性检查。`if let` 对不可反驳模式（比如 `if let x = 5`）会给 `irrefutable_let_patterns` 警告，因为它永远匹配。
> 对你自己的枚举，如果将来会新增变体，优先用 `match`。

> 🧠 对比：
> - **Swift**：`if let`、`guard let`（≈ `let ... else`）、`while let` 语法几乎一样。Swift 的 `guard` 要求 `else` 里 `return`/`throw` 等，和 Rust 的发散要求一致。
> - **Kotlin / JavaScript**：`if (x != null)` 只判断空，不能同时解构；Rust 的 `if let` 同时完成判断与绑定。
> - **Go**：`if v, ok := m[k]; ok { }` 是类似的「判断 + 绑定」，但只针对 `(T, bool)` 形式。

### 速查表

| 想做什么 | 写法 | 见哪一节 |
|---|---|---|
| 只处理一种情况 | `if let Some(x) = opt { .. }` | 6.3 `if let` |
| 一种情况 + 其它情况 | `if let ... else { .. }` | 6.3 `if let ... else` |
| 多种情况串联 | `if let ... else if let ... else { .. }` | 6.3 `else if let` |
| 不匹配就提前返回，成功路径平铺 | `let Some(x) = opt else { return .. };` | 6.3 `let ... else` |
| 循环里反复取到失败为止 | `while let Some(x) = stack.pop() { .. }` | 6.3 `while let` |
| 多个条件连写 | `if let A = a && let B = b && cond { .. }` | 6.3 let 链 |
| 只要布尔结果 | `matches!(x, Pat)` | 6.2 `matches!` |
| 给 `None` 兜底 | `opt.unwrap_or(v)` | 6.1 Option 组合子 |
| `Option` 转 `Result` | `opt.ok_or(e)?` | 6.1 Option 组合子 |
| 取出值，原地留 `None` | `opt.take()` | 6.1 Option 组合子 |

## 常见编译错误

| 错误码 | 含义 | 常见写法 | 修法 |
|---|---|---|---|
| E0005 | `let` 绑定里出现可反驳模式 | `let Some(z) = Some(1);` | 用 `let ... else`，或 `if let` |
| E0308 | `let ... else` 的 `else` 块不发散 | `else { println!(..); }` | 在块末尾加 `return` / `continue` / `break` / `panic!` |
| E0004 | `match` 没有覆盖所有情况 | 漏了 `None` | 补分支，或改用 `if let` 时明确知道自己放弃了穷尽检查 |
| E0382 | 在 `match` 里搬走了值 | `match msg { Text(s) => .. }` 之后再用 `msg` | 匹配 `&msg`，或在模式里写 `ref s` |

```rust,compile_fail,E0005
fn main() {
    let Some(z) = Some(1);
    println!("{z}");
}
```

```text
error[E0005]: refutable pattern in local binding
 --> ch06_e0005.rs:2:9
  |
2 |     let Some(z) = Some(1);
  |         ^^^^^^^ pattern `None` not covered
  |
  = note: `let` bindings require an "irrefutable pattern", like a `struct` or an `enum` with only one variant
  = note: for more information, visit https://doc.rust-lang.org/book/ch19-02-refutability.html
  = note: the matched value is of type `Option<i32>`
help: you might want to use `let...else` to handle the variant that isn't matched
  |
2 |     let Some(z) = Some(1) else { todo!() };
  |                           ++++++++++++++++
```

```rust,compile_fail,E0308
enum Coin {
    Penny,
    Quarter(&'static str),
}

fn describe(coin: &Coin) -> String {
    let Coin::Quarter(state) = coin else {
        println!("not a quarter");
    };
    format!("来自 {state}")
}

fn main() {
    let _ = describe(&Coin::Penny);
}
```

```text
error[E0308]: `else` clause of `let...else` does not diverge
 --> ch06_e0308_letelse.rs:7:42
  |
7 |       let Coin::Quarter(state) = coin else {
  |  __________________________________________^
8 | |         println!("not a quarter");
9 | |     };
  | |_____^ expected `!`, found `()`
  |
  = note:   expected type `!`
          found unit type `()`
  = help: try adding a diverging expression, such as `return` or `panic!(..)`
  = help: ...or use `match` instead of `let...else`
```

## 动手实验

1. `cargo run -p lab --bin c06_if_let_let_else`：观察步骤 1 的 `match` 与 `if let` 输出一致；步骤 4 里 `parse_kv` 三种输入的结果。
2. 在 `c06_if_let_let_else` 里把 `describe_state_quarter` 的 `else` 块改成只 `println!`，预期 E0308（见上面的常见编译错误）。
3. 在 `c06_if_let_let_else` 步骤 5 的 let 链中，把 `&&` 换成 `||`，观察报错信息，并理解为什么 let 链不支持 `||`。
4. 把 `c06_if_let_let_else` 步骤 7 的 `let (x, y) = (10, 20);` 换成 `let Some(z) = Some(1);`，预期 E0005。
5. **自己写**：用 `let ... else` 实现一个函数，把 `"10,20,30"` 这样的字符串解析成 `(i32, i32, i32)`，任何一步失败都返回 `None`。

## 自测题

**1. `if let` 和只有两个分支的 `match` 有什么区别？**

<details><summary>答案</summary>

语义等价：`if let P = e { a } else { b }` 等价于 `match e { P => a, _ => b }`。区别在于 `if let` 不要求穷尽，也不能在 `if let` 之外用 `_` 之外的其它分支。它写起来更短，代价是失去「新增变体时编译器提醒」的能力。

</details>

**2. `let ... else` 的 `else` 块为什么必须发散？**

<details><summary>答案</summary>

模式不匹配时，后面的代码就没有绑定的变量可用。`else` 块必须通过 `return`、`break`、`continue` 或 `panic!` 离开当前流程，类型是 `!`，所以编译器能保证成功路径上变量一定存在。如果不发散，会得到 E0308 `else` clause of `let...else` does not diverge。

</details>

**3. `let ... else` 绑定的变量在哪里可用？**

<details><summary>答案</summary>

在 `let` 语句之后，**当前块剩余的所有语句**里都可用，不是只在某个子块里。这就是它能「平铺」快乐路径的原因。

</details>

**4. 为什么 `let Some(z) = Some(1);` 报错，而 `let (a, b) = (1, 2);` 不报错？**

<details><summary>答案</summary>

`let` 绑定要求模式是**不可反驳的（irrefutable）**：必须对所有可能的值都匹配。`(a, b)` 对元组总能匹配；`Some(z)` 对 `Option<i32>` 在 `None` 时匹配失败，所以是 E0005。修法是 `let Some(z) = opt else { .. };`。

</details>

**5. `while let Some(x) = it.next()` 和 `for x in it` 有什么区别？**

<details><summary>答案</summary>

`for` 自动调用 `IntoIterator` 并在迭代结束时停止。`while let` 手动调用 `next()`，适合需要在循环中间修改迭代器状态、或者取值的来源不是迭代器（比如 `Vec::pop`）的情况。能用 `for` 写的，优先用 `for`。

</details>

**6. let 链为什么只能用 `&&` 而不能用 `||`？**

<details><summary>答案</summary>

`||` 的分支里模式绑定的变量有可能有值、也可能没有，编译器无法确定绑定后的变量在 `{ }` 块里是否可用。`&&` 的每一段都必须成立，所以前面绑定的变量在后面的条件和块里都可用。当前只稳定了 `&&` 形式。

</details>

## 关键词索引

- `and_then` → 6.1 Option 组合子
- `as_ref` / `as_deref` → 6.1 Option 组合子
- `ok_or` → 6.1 Option 组合子
- `Option` → 6.1 Option 枚举
- `if let` → 6.3
- `let ... else` → 6.3
- `let chains` / let 链 → 6.3
- `map` → 6.1 Option 组合子
- `matches!` → 6.2
- `unwrap_or` / `unwrap_or_else` / `unwrap_or_default` → 6.1 Option 组合子
- `take` → 6.1 Option 组合子
- `while let` → 6.3
- 发散（diverge）/ `!` 类型 → 6.3 `let ... else`
- 可反驳模式 / 不可反驳模式（refutable / irrefutable） → 6.3 常见编译错误

## 扩展阅读

- 官方：[The Rust Book ch06](https://doc.rust-lang.org/book/ch06-00-enums.html)、[Rust Reference: Let statements](https://doc.rust-lang.org/reference/statements.html#let-statements)（`let ... else` 与 let 链的权威定义）
- 官方：[std::option::Option](https://doc.rust-lang.org/std/option/enum.Option.html)（全部方法）、[Rust Reference: Patterns](https://doc.rust-lang.org/reference/patterns.html)
- 社区：[Rust by Example](https://doc.rust-lang.org/rust-by-example/)（pattern 与 let-else 章节）
- crates：[`strum`](https://crates.io/crates/strum)、[`num_enum`](https://crates.io/crates/num_enum)（枚举与整数/字符串互转）
