# 第 10 章（中）：Trait —— 定义共同行为

> 对应官方：[10.2 Defining Shared Behavior with Traits](https://doc.rust-lang.org/book/ch10-02-traits.html)；延伸：[Ch18.2 Trait Objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)、[Ch20.2 Advanced Traits](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html)、[Reference: Traits](https://doc.rust-lang.org/reference/items/traits.html)
> 配套演示：
> - `cargo run -p lab --bin c10_trait_basics`（定义/默认实现/impl Trait/bound/where/条件实现/blanket impl）
> - `cargo run -p lab --bin c10_trait_objects`（dyn、对象安全、as_any、`dyn Trait + Send`）
> - `cargo run -p lab --bin c10_trait_assoc`（关联类型/常量、supertrait、GAT、RPITIT、async fn in trait）
> - `cargo run -p lab --bin c10_trait_std`（PartialEq/Ord/Hash、运算符重载、From/TryFrom/FromStr、UFCS、newtype、sealed）
> - 综合项目：`cargo run -p lab --bin p04_plugin_inventory`
>
> 难度：进阶 ｜ 阅读时间：约 100 分钟（内容多，建议分两次读，第二次从“对象安全”开始）
>
> 上一篇：[泛型](ch10-generics.md) ｜ 下一篇：[生命周期](ch10-lifetimes.md)

## 本章你会学到

- 定义 trait、为类型实现 trait、默认实现、孤儿规则
- `impl Trait` 参数、trait bound、`+` 多约束、`where`、返回 `impl Trait`
- 条件方法实现与 blanket impl（`impl<T: Display> ToString for T`）
- 关联类型 vs 泛型参数、关联常量、supertrait、GAT
- trait 对象 `dyn Trait`、对象安全（现称 **dyn 兼容**）、`as_any` 向下转型
- trait 里的 `impl Trait`（RPITIT）与 `async fn`
- `PartialEq/Eq/PartialOrd/Ord/Hash` 的手写细节、运算符重载、常用标准库 trait 一览
- 扩展 trait、sealed trait、标记 trait、auto trait、UFCS 与同名方法消歧义
- `#[derive]` 与手写实现怎么选

> 🧠 对比：Rust 的 trait ≈ Swift 的 `protocol`（含 extension 和关联类型）≈ Java 的 `interface`（含 default method）≈ C++20 的 `concept` + 虚函数的结合 ≈ Go 的 `interface`（但 Go 是**隐式**满足，Rust 必须**显式** `impl Trait for Type`）≈ ObjC 的 `@protocol`。最大的特色：**你可以给别人的类型实现你自己的 trait**（受孤儿规则限制），而且可以静态分发（零成本）或动态分发（`dyn`）任选。

## 定义 trait（Defining a Trait）

trait = 一组方法签名，描述“能做什么”。

```rust
trait Summary {
    fn summarize(&self) -> String;
}

fn main() {}
```

- 只写签名，以分号结尾；实现者负责提供函数体。
- 可以有多个方法，每行一个。
- trait 默认私有，要让别的模块用就写 `pub trait`。

## 为类型实现 trait（Implementing a Trait on a Type）

```rust
trait Summary {
    fn summarize(&self) -> String;
}

struct NewsArticle {
    headline: String,
    location: String,
    author: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

struct SocialPost {
    username: String,
    content: String,
}

impl Summary for SocialPost {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

fn main() {
    let post = SocialPost { username: "horse_ebooks".into(), content: "of course".into() };
    assert_eq!(post.summarize(), "horse_ebooks: of course");
    let a = NewsArticle { headline: "Penguins win".into(), location: "Pittsburgh".into(), author: "Iceburgh".into() };
    assert_eq!(a.summarize(), "Penguins win, by Iceburgh (Pittsburgh)");
}
```

用法一眼看上去和普通方法没区别。**区别在于使用者必须把 trait 引入作用域**：

```rust,compile_fail,E0599
mod shapes {
    pub trait Area {
        fn area(&self) -> f64;
    }
    pub struct Sq(pub f64);
    impl Area for Sq {
        fn area(&self) -> f64 {
            self.0 * self.0
        }
    }
}

fn main() {
    let s = shapes::Sq(2.0);
    s.area(); // 没有 `use shapes::Area;`
}
```

```text
error[E0599]: no method named `area` found for struct `Sq` in the current scope
  = help: items from traits can only be used if the trait is in scope
```

> ⚠️ 坑：“明明有这个方法却说 no method named …” 十之八九是**没 `use` 那个 trait**。典型：`use std::io::Write;`（`write_all`/`flush`）、`use std::fmt::Write;`（`write!` 到 `String`）、`use std::io::Read`、`use std::str::FromStr;`（现代版本 prelude 已含部分）。

> 🔍 想不起名字时：“`method not found` 但明明有”→ 缺 `use Trait`。`prelude` 里已有的 trait：`Clone Copy Send Sync Sized Drop Fn* Iterator IntoIterator Extend DoubleEndedIterator ExactSizeIterator Default PartialEq Eq PartialOrd Ord AsRef AsMut From Into ToOwned ToString TryFrom TryInto FromIterator`（后三个自 2021 版进入 prelude）。

### 孤儿规则（Orphan Rule）与 coherence

你可以给类型实现 trait，**但 trait 或类型至少有一个是你自己 crate 里的**：

| trait | 类型 | 能 `impl` 吗？ |
|---|---|---|
| 本地 | 本地 | ✅ |
| 本地 | 外部（`Vec<i32>`、`String`） | ✅ 扩展 trait（见下） |
| 外部（`Display`） | 本地 | ✅ |
| 外部（`Display`） | 外部（`Vec<i32>`） | ❌ **E0117** |

```rust,compile_fail,E0117
use std::fmt;

impl fmt::Display for Vec<i32> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "vec")
    }
}
```

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
```

为什么？**保证一致性（coherence）**：同一个类型在整个依赖图里对同一个 trait 最多只有一份实现。否则你的 crate 和依赖库都给 `Vec<i32>` 实现了 `Display`，编译器不知道选谁。

比较精确的规则：对 `impl<..> Trait<T1, .., Tn> for T0`，需要 `T0..=Tn` 中**至少有一个是本地类型**，并且在第一个本地类型之前没有“未覆盖”的类型参数。所以下面这个是允许的（`From<Mine>` 的类型参数是本地的）：

```rust
struct Mine(i32);

impl From<Mine> for Vec<i32> {
    fn from(m: Mine) -> Vec<i32> {
        vec![m.0]
    }
}

fn main() {
    let v: Vec<i32> = Mine(7).into();
    assert_eq!(v, [7]);
}
```

另一个常见错误：两个 blanket impl 重叠，**E0119**：

```rust,compile_fail,E0119
trait Greet {}
impl<X: Clone> Greet for X {}
impl Greet for String {} // String: Clone，和上面冲突
```

```text
error[E0119]: conflicting implementations of trait `Greet` for type `String`
```

绕开孤儿规则的三种办法：

1. **newtype**：包一层本地类型 `struct Wrapper(Vec<String>);`，再为它实现外部 trait（见下面的 newtype 一节）。
2. **扩展 trait**：自己定义 trait，给外部类型加方法。
3. 把 trait 或类型搬进自己 crate（或为它写 fork）。

## 默认实现（Default Implementations）

trait 的方法可以带函数体：实现者**可以不写**，也可以覆盖。默认实现里可以调用该 trait 的**其他方法**（包括没有默认实现的）。

```rust
trait Summary {
    fn summarize_author(&self) -> String; // 必须实现

    fn summarize(&self) -> String { // 默认实现
        format!("(Read more from {}...)", self.summarize_author())
    }
}

struct SocialPost {
    username: String,
}

impl Summary for SocialPost {
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
    // 不写 summarize：使用默认实现
}

fn main() {
    let p = SocialPost { username: "horse_ebooks".into() };
    assert_eq!(p.summarize(), "(Read more from @horse_ebooks...)");
}
```

覆盖了方法后，**没法从覆盖版本里再调用默认版本**（没有 `super::`）。如果需要共用逻辑，把共用部分抽成另一个独立函数。

缺失必须实现的方法时：

```rust,compile_fail,E0046
trait Summary {
    fn summarize_author(&self) -> String;
    fn summarize(&self) -> String;
}
struct X;
impl Summary for X {
    fn summarize_author(&self) -> String {
        String::new()
    }
}
```

```text
error[E0046]: not all trait items implemented, missing: `summarize`
```

> 🧠 对比：和 Swift 的 protocol extension 里的默认实现、Java 8 的 `default` 方法、Kotlin interface 的默认方法一致。Swift 要小心 extension 里的方法如果**不在协议声明里**会静态分发；Rust 没有这个陷阱：写在 trait 里的就是 trait 方法。

## 把 trait 用作参数（Traits as Parameters）

### `impl Trait` 语法

```rust
trait Summary {
    fn summarize(&self) -> String;
}
struct Post(String);
impl Summary for Post {
    fn summarize(&self) -> String {
        self.0.clone()
    }
}

fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

fn main() {
    notify(&Post("hello".into()));
}
```

`&impl Summary` 的意思：“任何实现了 `Summary` 的类型的引用”。传没实现的类型会 E0277。

### Trait bound 语法

`impl Trait` 其实是**语法糖**，完整写法是 trait bound：

```rust
trait Summary {
    fn summarize(&self) -> String;
}

fn notify<T: Summary>(item: &T) {
    println!("Breaking news! {}", item.summarize());
}

fn main() {}
```

两者差别：

```rust
trait Summary {
    fn summarize(&self) -> String;
}

// 每个 impl Trait 参数是各自独立的匿名泛型：item1 和 item2 可以是不同类型
fn notify_a(item1: &impl Summary, item2: &impl Summary) {
    let _ = (item1.summarize(), item2.summarize());
}

// 想强制两个参数是同一类型，只能用 bound 写法
fn notify_b<T: Summary>(item1: &T, item2: &T) {
    let _ = (item1.summarize(), item2.summarize());
}

fn main() {}
```

另外：`impl Trait` 参数**没法用 turbofish 指定**。只有 `impl Trait` 参数的函数 `g(y: impl Debug)`，写 `g::<i32>(3)` 报 `E0107: function takes 0 generic arguments`（实测）；与显式泛型参数混用时（`fn f<T: Debug>(x: T, y: impl Debug)`），`f::<i32>(1, 2)` 只能指定显式的那部分（1.63 起）。

### 用 `+` 指定多个约束

```rust
use std::fmt::Display;

trait Summary {
    fn summarize(&self) -> String;
}

fn notify1(item: &(impl Summary + Display)) {
    println!("{item} / {}", item.summarize());
}

fn notify2<T: Summary + Display>(item: &T) {
    println!("{item} / {}", item.summarize());
}

fn main() {}
```

### 用 `where` 简化

约束多时签名会很长。`where` 把约束挪到后面：

```rust
use std::fmt::{Debug, Display};

fn some_function<T: Display + Clone, U: Clone + Debug>(t: &T, u: &U) -> i32 {
    let _ = (t, u);
    0
}

// 等价，更好读
fn some_function2<T, U>(t: &T, u: &U) -> i32
where
    T: Display + Clone,
    U: Clone + Debug,
{
    let _ = (t, u);
    0
}

fn main() {}
```

`where` 比尖括号里的 bound **更强大**：能对**关联类型和任意类型**写约束，例如 `where Vec<T>: Debug`、`where for<'a> &'a T: Add<Output = T>`、`where I::Item: Display`（尖括号里写不出这种）。

> 🛠️ 社区实践：约束 ≤ 1 个直接写在尖括号；超过一个或涉及关联类型时用 `where`，每个约束单独占一行（`rustfmt` 的默认风格）。

## 返回实现了 trait 的类型（Returning Types that Implement Traits）

```rust
trait Summary {
    fn summarize(&self) -> String;
}
struct SocialPost {
    username: String,
}
impl Summary for SocialPost {
    fn summarize(&self) -> String {
        self.username.clone()
    }
}

fn returns_summarizable() -> impl Summary {
    SocialPost { username: "horse_ebooks".to_string() }
}

fn main() {
    assert_eq!(returns_summarizable().summarize(), "horse_ebooks");
}
```

调用者只知道返回值“实现了 `Summary`”。最大的用处：**返回闭包和迭代器**，这些类型无法书写出来：

```rust
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn evens_squared(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|x| x % 2 == 0).map(|x| x * x)
}

fn main() {
    assert_eq!(make_adder(5)(10), 15);
    assert_eq!(evens_squared(10).collect::<Vec<_>>(), [0, 4, 16, 36, 64]);
}
```

**限制：函数只能返回一种具体类型**。下面两个分支类型不同，不行：

```rust,compile_fail,E0308
trait Summary {}
struct A;
struct B;
impl Summary for A {}
impl Summary for B {}

fn pick(b: bool) -> impl Summary {
    if b { A } else { B }
}
```

```text
error[E0308]: `if` and `else` have incompatible types
```

要在运行期选择不同类型，用 `Box<dyn Summary>`（下面“trait 对象”一节），或者枚举。

### `impl Trait` 在参数位置 vs 返回位置 vs `dyn Trait`

| | 参数位置 `fn f(x: impl T)` | 返回位置 `fn f() -> impl T` | `dyn T` |
|---|---|---|---|
| 谁决定具体类型 | **调用者** | **函数实现者** | 运行期（值里自带 vtable） |
| 分发 | 静态（单态化） | 静态 | 动态 |
| 能返回多种类型 | — | ❌ 只能一种 | ✅（装进 `Box`） |
| 类型可否书写 | 不用写 | 不用写（匿名） | 需写 `dyn T` |
| 要求 trait 对象安全 | 否 | 否 | **是** |
| 大小 | 编译期已知 | 编译期已知 | 未知，必须放在指针后面 |

> 🔍 想不起名字时：“existential type”（存在类型，返回位置 `impl Trait` 的学名）、“opaque type”（不透明类型）、“RPIT”（Return-Position impl Trait）、“APIT”（Argument-Position impl Trait）。

## 使用 trait bound 有条件地实现方法

给泛型类型的 `impl` 块加 bound，**满足条件的实例才有这些方法**：

```rust
use std::fmt::Display;

struct Pair<T> {
    x: T,
    y: T,
}

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

// 只有 T 同时实现 Display 和 PartialOrd，Pair<T> 才有 cmp_display
impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("The largest member is x = {}", self.x);
        } else {
            println!("The largest member is y = {}", self.y);
        }
    }
}

fn main() {
    Pair::new(3, 9).cmp_display();
    Pair::new("pear", "apple").cmp_display();
}
```

也可以**有条件地实现 trait**。标准库里随处可见：`Vec<T>: Clone` 当 `T: Clone`；`Option<T>: Debug` 当 `T: Debug`；`(A, B): PartialOrd` 当 `A, B: PartialOrd`。

### blanket impl（毯子实现）

给**所有满足某个 bound 的类型**一次性实现 trait：

```rust
use std::fmt::Display;

trait Describe {
    fn describe(&self) -> String;
}

impl<T: Display> Describe for T {
    fn describe(&self) -> String {
        format!("「{self}」(长度 {})", self.to_string().chars().count())
    }
}

fn main() {
    assert_eq!(42.describe(), "「42」(长度 2)");
    assert_eq!("你好".describe(), "「你好」(长度 2)");
}
```

标准库的 `ToString` 就是这么来的：

```rust,ignore
impl<T: fmt::Display + ?Sized> ToString for T { /* ... */ }
```

所以**只要实现 `Display`，就白得 `.to_string()`**。同理：实现 `From<T> for U` 白得 `Into<U> for T`；实现 `Iterator` 白得上百个适配器方法；实现 `Error`+`Display`+`Debug` 后 `Box<dyn Error>` 可以 `?` 转换。

> ⚠️ 坑：blanket impl 是**一次性的“占坑”**：一旦库里写了 `impl<T: Display> Describe for T`，其他任何类型（包括别的 crate 的类型，只要它 `Display`）都**不能**再单独实现 `Describe`（E0119）。给公共 trait 加 blanket impl 是一次破坏性变更。

## 书里没讲的 trait 进阶

### 关联类型 vs 泛型参数

两种方式给 trait “留一个类型坑位”：

```rust
// 关联类型：每个实现者只能选一个 Item
trait Container {
    type Item;
    fn first(&self) -> Option<&Self::Item>;
}

// 泛型参数：同一个类型可以对多个 T 实现
trait Convert<T> {
    fn convert(&self) -> T;
}

struct Celsius(f64);

impl Convert<f64> for Celsius {
    fn convert(&self) -> f64 {
        self.0 * 1.8 + 32.0
    }
}
impl Convert<String> for Celsius {
    fn convert(&self) -> String {
        format!("{:.1}°C", self.0)
    }
}

struct Stack(Vec<i32>);
impl Container for Stack {
    type Item = i32;
    fn first(&self) -> Option<&i32> {
        self.0.first()
    }
}

fn main() {
    let c = Celsius(36.6);
    let f: f64 = c.convert(); // 靠目标类型挑选
    let s: String = c.convert();
    println!("{f:.2} {s}");
    assert_eq!(Stack(vec![1]).first(), Some(&1));
}
```

| | 关联类型 `type Item;` | 泛型参数 `trait T<X>` |
|---|---|---|
| 一个类型能实现几次 | **一次** | 每个不同的 `X` 一次 |
| 使用时要不要写 | 不用（`I: Iterator` 即可，`I::Item` 自动确定） | 每次都要指明（`T<X>`） |
| 典型 | `Iterator::Item`、`Deref::Target`、`Add::Output`、`Future::Output` | `From<T>`、`Add<Rhs>`、`PartialEq<Rhs>`、`AsRef<T>` |
| 选择原则 | “这个类型自然只对应一个这样的类型” | “这个类型可能和很多种类型打交道” |

给关联类型加约束（实际写代码最常用）：

```rust
use std::fmt::Display;

fn print_all<I>(iter: I)
where
    I: IntoIterator,
    I::Item: Display, // 约束关联类型
{
    for x in iter {
        print!("{x} ");
    }
    println!();
}

// 指定关联类型的具体值：Iterator<Item = u32>
fn sum_all(it: impl Iterator<Item = u32>) -> u32 {
    it.sum()
}

fn main() {
    print_all(vec![1, 2, 3]);
    print_all(["a", "b"]);
    assert_eq!(sum_all([1u32, 2, 3].into_iter()), 6);
}
```

用 `<T as Trait>::Assoc` 写出完整路径：`<Counter as Iterator>::Item`。

自定义迭代器（官方第 13 章会再展开）是关联类型的经典实现：

```rust
struct Counter {
    n: u32,
}

impl Iterator for Counter {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.n < 5 {
            self.n += 1;
            Some(self.n)
        } else {
            None
        }
    }
}

fn main() {
    let s: u32 = Counter { n: 0 }.zip(Counter { n: 0 }.skip(1)).map(|(a, b)| a * b).filter(|x| x % 3 == 0).sum();
    assert_eq!(s, 18);
}
```

一个类型想实现两次 `Iterator`（`Item` 不同）：

```rust,compile_fail,E0119
struct C;
impl Iterator for C {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        None
    }
}
impl Iterator for C {
    type Item = char;
    fn next(&mut self) -> Option<char> {
        None
    }
}
```

```text
error[E0119]: conflicting implementations of trait `Iterator` for type `C`
```

### 关联常量（Associated Consts）

```rust
trait Shape {
    const SIDES: u32;
    const NAME: &'static str = "未命名"; // 可以带默认值
    fn describe() -> String {
        format!("{} 有 {} 条边", Self::NAME, Self::SIDES)
    }
}

struct Triangle;
struct Hexagon;

impl Shape for Triangle {
    const SIDES: u32 = 3;
    const NAME: &'static str = "三角形";
}
impl Shape for Hexagon {
    const SIDES: u32 = 6; // NAME 用默认值
}

fn main() {
    assert_eq!(Triangle::describe(), "三角形 有 3 条边");
    assert_eq!(Hexagon::describe(), "未命名 有 6 条边");
    assert_eq!(Triangle::SIDES + Hexagon::SIDES, 9);
}
```

> ⚠️ 坑：带关联常量的 trait **不是 dyn 兼容的**（见下节）：常量不在 vtable 里。需要通过 `dyn` 访问时，改成返回常量的方法 `fn sides(&self) -> u32`（`p04_plugin_inventory` 里的 `Item::kind()` 就是这么做的）。
>
> 🛠️ 社区实践：关联常量常见于：`T::BITS`、`f32::EPSILON`、`u32::MAX`、自定义“类型级别配置”（`const LANES: usize`）、serde 之类里的 `const FIELDS: &[&str]`。

### Supertrait（超 trait）

`trait B: A` 表示“要实现 `B`，必须先实现 `A`”；`B` 的默认方法里可以使用 `A` 的方法。

```rust
use std::fmt::{self, Display};

trait OutlinePrinter: Display {
    fn outline_print(&self) {
        let s = self.to_string(); // 能用 to_string，因为有 Display 超 trait
        let w = s.chars().count();
        println!("{}", "*".repeat(w + 4));
        println!("* {s} *");
        println!("{}", "*".repeat(w + 4));
    }
}

struct Point {
    x: i32,
    y: i32,
}

impl Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl OutlinePrinter for Point {}

fn main() {
    Point { x: 1, y: -3 }.outline_print();
}
```

多个超 trait 用 `+`：`trait Pet: Animal + Display + Send {}`。

**不是继承**：supertrait 只是“先决条件”，不继承方法体。把 `&dyn Sub` 当成 `&dyn Super` 用叫 **trait 上转（upcasting）**，自 Rust 1.86 稳定：

```rust
trait Animal {
    fn name(&self) -> String;
}
trait Dog: Animal {
    fn bark(&self) -> String;
}
struct Rex;
impl Animal for Rex {
    fn name(&self) -> String {
        "Rex".into()
    }
}
impl Dog for Rex {
    fn bark(&self) -> String {
        "woof".into()
    }
}

fn describe(a: &dyn Animal) -> String {
    a.name()
}

fn main() {
    let d: &dyn Dog = &Rex;
    assert_eq!(describe(d), "Rex"); // &dyn Dog -> &dyn Animal：trait upcasting
    assert_eq!(d.bark(), "woof");
}
```

### 泛型关联类型（GAT）简介

关联类型自己也可以带生命周期/类型参数：`type Item<'a> where Self: 'a;`。典型用途是 **“借出型迭代器”（lending iterator）**：每次 `next` 返回的元素**借用迭代器自己**，标准 `Iterator` 做不到（因为 `Item` 不能依赖 `&mut self` 的生命周期）。

```rust
trait LendingIter {
    type Item<'a>
    where
        Self: 'a;
    fn next(&mut self) -> Option<Self::Item<'_>>;
}

/// 每次借出一个“可变窗口”，窗口之间可以重叠
struct Windows<'s> {
    data: &'s mut [u8],
    pos: usize,
    size: usize,
}

impl<'s> LendingIter for Windows<'s> {
    type Item<'a>
        = &'a mut [u8]
    where
        Self: 'a;
    fn next(&mut self) -> Option<&mut [u8]> {
        let w = self.data.get_mut(self.pos..self.pos + self.size)?;
        self.pos += 1;
        Some(w)
    }
}

fn main() {
    let mut buf = [1u8, 2, 3, 4];
    let mut w = Windows { data: &mut buf, pos: 0, size: 2 };
    while let Some(win) = w.next() {
        win[1] += win[0]; // 修改后，后续窗口能看到
    }
    assert_eq!(buf, [1, 3, 6, 10]);
}
```

GAT 自 Rust 1.65 稳定。日常代码几乎不用自己写；读到 `type Item<'a>` 知道它是什么就行。真正的“借出迭代器”标准库还没有，社区有 `lending-iterator`、`streaming-iterator` crate。

### Trait 里的 `impl Trait`（RPITIT）与 `async fn`（Rust 1.75+ 稳定）

trait 方法可以直接返回 `impl Trait`；**每个实现者可以返回自己的具体类型**：

```rust
trait Container {
    fn items(&self) -> impl Iterator<Item = u32> + '_;
}

struct Evens(Vec<u32>);

impl Container for Evens {
    fn items(&self) -> impl Iterator<Item = u32> + '_ {
        self.0.iter().copied().filter(|x| x % 2 == 0)
    }
}

fn main() {
    let e = Evens(vec![1, 2, 3, 4, 6]);
    assert_eq!(e.items().collect::<Vec<_>>(), [2, 4, 6]);
}
```

`async fn` 同理（脱糖后就是“返回 `impl Future<Output = T>`”）：

```rust
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

trait Fetcher {
    async fn fetch(&self, id: u32) -> String;
}

struct Fake;

impl Fetcher for Fake {
    async fn fetch(&self, id: u32) -> String {
        format!("记录#{id}")
    }
}

async fn use_fetcher<F: Fetcher>(f: &F) -> String {
    let a = f.fetch(1).await;
    let b = f.fetch(2).await;
    format!("{a} + {b}")
}

/// 极简执行器：只能跑“不会真正挂起”的 future（演示用）。真实项目用 tokio，见 ch17。
fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

fn main() {
    assert_eq!(block_on(use_fetcher(&Fake)), "记录#1 + 记录#2");
}
```

两个限制（截至 1.97，**[未验证]** 是否在你读到时已变）：

- 含 `async fn`/RPITIT 的 trait **默认不是 dyn 兼容的**，不能做 `Box<dyn Fetcher>`。要用动态分发，使用 `async-trait` crate（把返回值装箱成 `Pin<Box<dyn Future>>`），或手写返回 `Pin<Box<dyn Future<Output = ..> + Send + '_>>` 的方法。
- 在**泛型代码里想要求返回的 Future 是 `Send`**（要把它丢给多线程的 tokio 运行时），`async fn` 写法没法在 bound 里说明，需要 `trait_variant` crate 或把方法写成 `fn fetch(&self, id: u32) -> impl Future<Output = String> + Send;`。

> 🛠️ 社区实践：对外公开、需要 `Send` future 的库 trait，写成显式 `-> impl Future<Output = T> + Send`；内部/单线程用 `async fn`；需要 `dyn` 就 `#[async_trait]`。

### trait 对象（Trait Objects）与 dyn 兼容

（官方书在第 18 章才讲，但它和 trait 紧密相关，所以放在这里。）

有时你想要“一个集合里放多种实现了同一个 trait 的类型”。泛型做不到（一个 `Vec<T>` 里 `T` 只有一种），用 **trait 对象**：

```rust
trait Animal {
    fn name(&self) -> String;
    fn speak(&self) -> String {
        format!("{}：……", self.name())
    }
}

struct Dog;
struct Cat;
impl Animal for Dog {
    fn name(&self) -> String {
        "狗".into()
    }
    fn speak(&self) -> String {
        "汪！".into()
    }
}
impl Animal for Cat {
    fn name(&self) -> String {
        "猫".into()
    }
}

fn main() {
    let zoo: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat)];
    let said: Vec<String> = zoo.iter().map(|a| a.speak()).collect();
    assert_eq!(said, ["汪！", "猫：……"]);
}
```

`dyn Animal` 是一个 **动态大小类型**（DST），必须放在指针后面。常见的几种“指针 + dyn”：

| 写法 | 含义 | 典型场景 |
|---|---|---|
| `&dyn Animal` | 借用 | 函数参数 `fn f(a: &dyn Animal)` |
| `&mut dyn Animal` | 可变借用 | 需要修改的参数 |
| `Box<dyn Animal>` | 独占所有权，堆上 | 异构集合、返回值、字段 |
| `Rc<dyn Animal>` / `Arc<dyn Animal>` | 共享所有权 | 多处持有同一个对象（`Arc` 可跨线程） |
| `Box<dyn Fn(i32) -> i32>` | 闭包对象 | 回调表、策略 |
| `Box<dyn Error + Send + Sync>` | 错误对象 | 通用错误 |
| `&mut dyn Write` | 动态写入目标 | `io::Write`、`fmt::Write` |

```rust
use std::rc::Rc;

trait Animal {
    fn name(&self) -> String;
}
struct Cat;
impl Animal for Cat {
    fn name(&self) -> String {
        "猫".into()
    }
}

fn greet(a: &dyn Animal) -> String {
    format!("你好，{}", a.name())
}

fn main() {
    let c = Cat;
    assert_eq!(greet(&c), "你好，猫"); // &Cat 自动变成 &dyn Animal
    let shared: Rc<dyn Animal> = Rc::new(Cat);
    let s2 = Rc::clone(&shared);
    assert_eq!(Rc::strong_count(&shared), 2);
    assert_eq!(s2.name(), "猫");
}
```

内部结构：`&dyn Animal` 是一个**胖指针** = (数据指针, vtable 指针)。vtable 里有该类型的 `drop`、大小、对齐、以及每个 trait 方法的函数地址。方法调用 = 查 vtable + 间接调用（所以不能内联）。

> 🧠 对比：Swift 的 `any Animal`（存在类型，带 witness table）、Java/C# 的接口引用、C++ 的 `Base*` + 虚表、Go 的 `interface{}` 值（也是两个字：类型指针 + 数据指针）。

**如果你直接写 `&Animal`（没有 `dyn`）**，2021 版起就是硬错误：

```rust,compile_fail,E0782
trait Animal {}
fn f(_: &Animal) {}
```

```text
error[E0782]: expected a type, found a trait
```

**不能按值返回裸 `dyn`**：

```rust,compile_fail,E0746
trait A {}
struct X;
impl A for X {}
fn f() -> dyn A {
    X
}
```

```text
error[E0746]: return type cannot be a trait object without pointer indirection
```

#### 对象安全 / dyn 兼容的规则

不是所有 trait 都能做成 `dyn Trait`。**dyn 兼容**（dyn compatible，旧称“对象安全 object safe”）的主要规则，一个 trait 必须满足：

| 规则 | 原因 |
|---|---|
| 不能要求 `Self: Sized`（supertrait 里不能有 `Sized`） | `dyn Trait` 本身不是 `Sized` |
| 所有方法**不能返回 `Self`**，参数里也不能出现 `Self`（接收者除外） | vtable 不知道具体类型 |
| 方法**不能有类型参数**（泛型方法） | 无法为无限多个 `T` 在 vtable 里放函数 |
| 方法要有接收者：`&self`、`&mut self`、`self: Box<Self>`、`self: Rc<Self>`、`self: Pin<&mut Self>` 等 | 否则没法通过对象调用 |
| 不能有**关联常量** | 常量不在 vtable 里 |
| 不能有无接收者的关联函数（除非标 `where Self: Sized`） | 同上 |
| 关联类型（GAT）带泛型时受限；非 GAT 关联类型必须在 `dyn Trait<Item = X>` 里指明 | 否则类型未知（E0191） |
| 方法不能是 `async fn` 或返回 `impl Trait`（RPITIT） | 返回类型随实现者变化 |

违反时的真实报错：

```rust,compile_fail,E0038
trait A {
    fn dup(&self) -> Self;
}
fn f(_: &dyn A) {}
```

```text
error[E0038]: the trait `A` is not dyn compatible
  | trait A { fn dup(&self) -> Self; }
  |       -                    ^^^^ ...because method `dup` references the `Self` type in its return type
```

```rust,compile_fail,E0038
trait A {
    fn g<T>(&self, t: T);
}
fn f(_: &dyn A) {}
```

```text
...because method `g` has generic type parameters
```

```rust,compile_fail,E0191
trait A {
    type T;
}
fn f(_: &dyn A) {}
```

```text
error[E0191]: the value of the associated type `T` in `A` must be specified
```

（正确写法：`&dyn A<T = i32>`。）

**逃生口：`where Self: Sized`**。把不符合的方法标上它，该方法**不进入 vtable**，trait 就仍然 dyn 兼容；代价是这个方法只能在**具体类型**上调用，不能通过 `dyn` 调用：

```rust
trait Animal {
    fn name(&self) -> String;

    // 按值取 self、返回 Self、泛型：只能在具体类型上用
    fn into_name(self) -> String
    where
        Self: Sized,
    {
        self.name()
    }
    fn with_prefix<P: AsRef<str>>(&self, p: P) -> String
    where
        Self: Sized,
    {
        format!("{}{}", p.as_ref(), self.name())
    }
}

struct Dog;
impl Animal for Dog {
    fn name(&self) -> String {
        "旺财".into()
    }
}

fn main() {
    let d: Box<dyn Animal> = Box::new(Dog);
    assert_eq!(d.name(), "旺财"); // 通过 dyn 可用
    // d.into_name();             // ✗ dyn Animal 不是 Sized，不可调用
    assert_eq!(Dog.with_prefix("🐶 "), "🐶 旺财"); // 具体类型可用
    assert_eq!(Dog.into_name(), "旺财");
}
```

标准库的 `Iterator` 就是这么做到既有 `map/filter` 等泛型方法，又能 `Box<dyn Iterator<Item = T>>`：所有泛型方法都标了 `where Self: Sized`。

按值调用 `dyn` 方法时的报错：

```rust,compile_fail,E0161
trait A {
    fn n(self) -> i32;
}
struct X;
impl A for X {
    fn n(self) -> i32 {
        1
    }
}
fn main() {
    let b: Box<dyn A> = Box::new(X);
    b.n();
}
```

```text
error[E0161]: cannot move a value of type `dyn A`
```

> 🛠️ 社区实践：想要“克隆 trait 对象”：加一个 `fn clone_box(&self) -> Box<dyn Animal>;` 方法，各实现者写 `Box::new(self.clone())`；或者用 `dyn-clone` crate。想要“比较 trait 对象”：`as_any` + `downcast_ref`，或 `dyn-eq` crate。

#### `as_any` 向下转型（downcast）

`dyn Trait` 看不到具体类型。需要还原时，让 trait 暴露一个 `as_any`：

```rust
use std::any::Any;

trait Animal {
    fn as_any(&self) -> &dyn Any;
}

#[derive(Debug)]
struct Dog {
    nickname: String,
}
struct Cat;
impl Animal for Dog {
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl Animal for Cat {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn main() {
    let zoo: Vec<Box<dyn Animal>> = vec![Box::new(Dog { nickname: "旺财".into() }), Box::new(Cat)];
    for a in &zoo {
        if let Some(dog) = a.as_any().downcast_ref::<Dog>() {
            println!("狗：{}", dog.nickname);
        } else if a.as_any().is::<Cat>() {
            println!("猫");
        }
    }
    // 不经 as_any 直接 downcast_ref 会 E0599，因为 dyn Animal 不是 dyn Any
}
```

`Any` 要求 `'static`（类型里没有短命借用）。`Box<dyn Any>` 有 `.downcast::<T>() -> Result<Box<T>, Box<dyn Any>>`。

> ⚠️ 坑：滥用 downcast 说明抽象泄漏了。优先考虑：把需要的行为加进 trait；用枚举；用泛型。

#### `dyn Trait + Send`、`+ Sync`、`+ 'a`

`dyn Trait` 默认**不保证** `Send`/`Sync`。想跨线程要显式写：

```rust
use std::thread;

trait Animal {
    fn speak(&self) -> String;
}
struct Dog;
impl Animal for Dog {
    fn speak(&self) -> String {
        "汪".into()
    }
}

fn main() {
    let boxed: Box<dyn Animal + Send> = Box::new(Dog);
    let h = thread::spawn(move || boxed.speak());
    assert_eq!(h.join().unwrap(), "汪");
}
```

`Box<dyn Animal + Send>` 与 `Box<dyn Animal>` 是**不同类型**（前者可以单向转成后者）。`+ Send + Sync` 是 `Arc<dyn Trait + Send + Sync>` 的标配。把含 `Rc` 的类型放进去：

```rust,compile_fail,E0277
use std::rc::Rc;
trait A {}
struct X(Rc<i32>);
impl A for X {}
fn main() {
    let b: Box<dyn A + Send> = Box::new(X(Rc::new(1)));
}
```

```text
error[E0277]: `Rc<i32>` cannot be sent between threads safely
```

`+ 'a` 是生命周期约束，`Box<dyn Trait>` 默认 `+ 'static`；详见 [ch10-lifetimes.md](ch10-lifetimes.md)。

> 💡 小知识：给 `dyn Trait` 本身写固有方法：`impl dyn Animal { fn shout(&self) {..} }`；以及“给 `Box<dyn Animal>` 实现 trait”：`impl Animal for Box<dyn Animal> { fn name(&self) -> String { (**self).name() } }`，后者让 `Box<dyn Animal>` 本身也能传给泛型函数 `fn f<T: Animal>(t: T)`。

### 标准库 trait 速览（必须认识的 trait）

| trait | 作用（一句话） | 怎么得到 | 备注 |
|---|---|---|---|
| `Debug` | `{:?}` 调试输出 | `#[derive(Debug)]` | 几乎所有类型都应实现 |
| `Display` | `{}` 用户可见输出（+ 白得 `.to_string()`） | **手写** | 无法 derive |
| `Clone` | 显式深拷贝 `.clone()` | derive | 可能很贵 |
| `Copy` | 赋值时按位复制，原变量仍可用 | derive（需先 `Clone`） | 标记 trait；含 `String`/`Vec`/`Drop` 的类型不行 |
| `Default` | `T::default()` 默认值 | derive / 手写 | `..Default::default()` 结构体更新语法 |
| `PartialEq`/`Eq` | `==`/`!=`；`Eq` 表示自反（无 NaN） | derive | `f64` 只有 `PartialEq` |
| `PartialOrd`/`Ord` | `<`/`>`/`sort()`；`Ord` 全序 | derive（先 `PartialEq`/`Eq`） | 字段/变体顺序即比较顺序 |
| `Hash` | 可放入 `HashMap`/`HashSet` 的键 | derive | 必须与 `Eq` 一致 |
| `From<T>`/`Into<U>` | 不会失败的转换 | 手写 `From`，白得 `Into` | 函数参数用 `impl Into<String>` |
| `TryFrom<T>`/`TryInto<U>` | 可能失败的转换 | 手写 `TryFrom` | `u8::try_from(300i32)` |
| `FromStr` | `"..".parse::<T>()` | 手写 | `Err` 类型自定 |
| `AsRef<T>`/`AsMut<T>` | 廉价的引用到引用转换 | 手写 | 参数里用 `impl AsRef<str>`/`AsRef<Path>` |
| `Borrow<T>` | 类似 `AsRef`，但要求 `Eq/Hash` 一致 | 手写 | `HashMap<String, V>::get(&str)` 靠它 |
| `ToOwned` | `&T` → 拥有版（`str`→`String`） | 白得（`T: Clone`） | `Cow` 靠它 |
| `Deref`/`DerefMut` | `*x` 与自动解引用、deref 强制转换 | 手写 | 智能指针；newtype 取内部类型的方法 |
| `Drop` | 离开作用域时的清理 | 手写 | 不能手动调用 `.drop()` |
| `Iterator` | `next()` + 一大堆适配器 | 手写 `next` | 关联类型 `Item` |
| `IntoIterator` | 能用于 `for x in ..` | 手写/白得 | `for x in &v` 靠 `&Vec: IntoIterator` |
| `FromIterator` | `.collect::<T>()` | 手写 | `Vec`、`String`、`HashMap`、`Result<Vec<_>,E>` |
| `Extend` | 往已有集合里追加 | 手写 | `v.extend(iter)` |
| `Error` | 错误类型的公共接口 | 手写（`Debug + Display`） | `Box<dyn Error>`、`?` |
| `Send`/`Sync` | 可移动/共享到其他线程 | **自动**（auto trait） | `Rc` 不是 `Send` |
| `Sized` | 编译期大小已知 | **自动** | 隐含在每个泛型参数上 |
| `Unpin` | 可以安全 move（`Pin` 相关） | 自动 | async/自引用 |
| `Fn`/`FnMut`/`FnOnce` | 闭包与函数的调用能力 | 编译器自动 | `Fn ⊂ FnMut ⊂ FnOnce`（能力越强越难满足） |
| `Add`/`Sub`/`Mul`/`Index`/`Neg`/… | 运算符重载（`std::ops`） | 手写 | 见下 |
| `Any` | 运行期类型信息 | 自动（`'static`） | `downcast_ref` |
| `Write`（io/fmt） | 往某处写字节/字符串 | 手写 | 需 `use` 才能调用 |
| `Read`/`BufRead` | 读字节/行 | 手写 | 同上 |

> 🔍 想不起名字时：“白得”＝ blanket impl：实现 `Display` 白得 `ToString`；实现 `From` 白得 `Into`；实现 `Iterator` 白得适配器；实现 `Error` 后 `Box<dyn Error>` 可从它转换；实现 `Fn` 的闭包白得 `FnMut`、`FnOnce`。

### `PartialEq`/`Eq`/`PartialOrd`/`Ord`/`Hash` 的细节

**derive 规则（99% 的情况用它）**：

- `PartialEq`/`Eq`：所有字段相等才相等。
- `PartialOrd`/`Ord`：**按字段声明顺序做字典序**比较；枚举**先按变体声明顺序**，同一变体再比字段。
- `Hash`：对所有字段依次哈希。
- 派生要求：**所有字段**都实现对应 trait。`f32/f64` 没有 `Eq`/`Ord`/`Hash`（NaN 破坏自反性），要排序浮点用 `.sort_by(|a, b| a.total_cmp(b))` 或 `partial_cmp`。

```rust
use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
enum Level {
    Low,
    Mid,
    High,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Task {
    level: Level, // 先比 level
    id: u32,      // 再比 id
}

fn main() {
    assert!(Level::Low < Level::High);
    let mut v = vec![Task { level: Level::High, id: 1 }, Task { level: Level::Low, id: 9 }, Task { level: Level::Low, id: 2 }];
    v.sort();
    assert_eq!(v[0].id, 2);
    let set: HashSet<Level> = [Level::Low, Level::Low, Level::High].into_iter().collect();
    assert_eq!(set.len(), 2);
    let mut fs = [2.5f64, -1.0, 9.0];
    fs.sort_by(|a, b| a.total_cmp(b)); // f64 排序
    assert_eq!(fs, [-1.0, 2.5, 9.0]);
}
```

**手写时的契约**（`c10_trait_std` 里完整可运行）：

```rust
use std::cmp::Ordering;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone)]
struct Version {
    major: u32,
    minor: u32,
    label: String, // 不参与比较：1.2-beta 与 1.2-rc 视为同一版本
}

impl PartialEq for Version {
    fn eq(&self, o: &Self) -> bool {
        self.major == o.major && self.minor == o.minor
    }
}
impl Eq for Version {} // 空实现：承诺 == 是等价关系（自反）

impl Hash for Version {
    // 规则：a == b ⇒ hash(a) == hash(b)。所以只哈希参与 == 的字段
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.major.hash(h);
        self.minor.hash(h);
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o)) // 推荐写法：PartialOrd 委托给 Ord
    }
}
impl Ord for Version {
    fn cmp(&self, o: &Self) -> Ordering {
        self.major.cmp(&o.major).then(self.minor.cmp(&o.minor))
    }
}

// PartialEq 的泛型参数：允许“不同类型之间比较”
impl PartialEq<(u32, u32)> for Version {
    fn eq(&self, o: &(u32, u32)) -> bool {
        self.major == o.0 && self.minor == o.1
    }
}

fn v(major: u32, minor: u32, label: &str) -> Version {
    Version { major, minor, label: label.to_string() }
}

fn main() {
    let (a, b) = (v(1, 2, "beta"), v(1, 2, "rc"));
    assert!(a == b);
    assert!(a == (1, 2));
    let set: HashSet<Version> = [a.clone(), b, v(2, 0, "")].into_iter().collect();
    assert_eq!(set.len(), 2);
    assert!(v(1, 10, "") > v(1, 2, ""));
}
```

必须遵守的规则（违反不会编译报错，但会导致 `HashMap`/`sort`/`BTreeMap` 行为错误甚至 panic）：

1. `==` 是等价关系：自反、对称、传递（`Eq`）。
2. `a == b` ⇒ `hash(a) == hash(b)`。
3. `Ord` 与 `PartialOrd`、`Eq` 一致：`a.cmp(b) == Equal` ⇔ `a == b`。
4. 手写了 `Ord` 就 **也要** 写 `PartialOrd`，并且委托给 `cmp`，避免两份逻辑不一致（clippy 的 `derive_ord_xor_partial_ord` 会提醒你不要“derive 一个、手写另一个”）。

> 💡 小知识：`Ordering` 有 `.then()`、`.then_with()`、`.reverse()`；`sort_by_key(|x| Reverse(x.score))` 做降序；`max_by_key`、`min_by`。标准库里 `Option<T>`/`(A, B)`/`[T]`/`String`/`Vec<T>` 都有字典序 `Ord`。

### 运算符重载（`std::ops`）

每个运算符对应 `std::ops` 里的一个 trait：

| 运算符 | trait | 方法 | 备注 |
|---|---|---|---|
| `+` `-` `*` `/` `%` | `Add` `Sub` `Mul` `Div` `Rem` | `add` … | `type Output` |
| `-x` `!x` | `Neg` `Not` | `neg` `not` | |
| `+=` `-=` … | `AddAssign` … | `add_assign` | 取 `&mut self` |
| `&` `\|` `^` `<<` `>>` | `BitAnd` `BitOr` `BitXor` `Shl` `Shr` | | |
| `a[i]` | `Index` / `IndexMut` | `index` | 返回 `&Output` |
| `*x` | `Deref` / `DerefMut` | | 智能指针 |
| `a == b` | `PartialEq` | `eq` | **不是** `std::ops`，在 `std::cmp` |
| `a < b` | `PartialOrd` | `partial_cmp` | 同上 |
| `f(x)` | `Fn*` | | 不稳定，不能手写 |
| `?` | `Try` | | 不稳定 |

```rust
use std::ops::{Add, AddAssign, Index, Mul, Neg};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Meters(f64);

impl Add for Meters {
    type Output = Meters;
    fn add(self, o: Meters) -> Meters {
        Meters(self.0 + o.0)
    }
}
impl Mul<f64> for Meters {
    type Output = Meters; // Rhs 与 Self 不同：Meters * f64
    fn mul(self, k: f64) -> Meters {
        Meters(self.0 * k)
    }
}
impl Mul<Meters> for f64 {
    type Output = Meters; // 反向 f64 * Meters 要在 f64 上实现（Meters 是本地类型，所以允许）
    fn mul(self, m: Meters) -> Meters {
        m * self
    }
}
impl Neg for Meters {
    type Output = Meters;
    fn neg(self) -> Meters {
        Meters(-self.0)
    }
}
impl AddAssign for Meters {
    fn add_assign(&mut self, o: Meters) {
        self.0 += o.0;
    }
}
// 为引用实现，避免 move/clone 大对象：&a + &b
impl<'a> Add<&'a Meters> for &'a Meters {
    type Output = Meters;
    fn add(self, o: &Meters) -> Meters {
        Meters(self.0 + o.0)
    }
}

struct Polyline(Vec<Meters>);
impl Index<usize> for Polyline {
    type Output = Meters;
    fn index(&self, i: usize) -> &Meters {
        &self.0[i]
    }
}

fn main() {
    let (m1, m2) = (Meters(1.5), Meters(2.0));
    let mut acc = m1 + m2;
    acc += Meters(0.5);
    assert_eq!(acc, Meters(4.0));
    assert_eq!(m1 * 2.0, 2.0 * m1);
    assert_eq!(-m1, Meters(-1.5));
    assert_eq!(Polyline(vec![m1, m2])[1], Meters(2.0));
}
```

> ⚠️ 坑：不要滥用运算符重载（让 `+` 去“发请求”）。约定：运算符的含义要符合数学直觉；否则写成命名方法。
>
> 🛠️ 社区实践：数学/几何库（`glam`、`nalgebra`）、金额/时间（`chrono::Duration`）、`BigInt` 大量使用。让迭代器 `.sum()` 能用到你的类型需要实现 `std::iter::Sum`（见 `p04_plugin_inventory/item.rs` 里的 `Money`）。
>
> 🧠 对比：Swift 允许**自定义新运算符**（`infix operator **`），Rust 不允许，只能重载固定的那几个；C++ 重载规则更自由（也更容易滥用）；Java/Go 不支持运算符重载。

### `From` / `Into` / `TryFrom` / `FromStr` / `Display` 的配合

```rust
use std::convert::TryFrom;
use std::fmt::{self, Display};
use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Rgb(u8, u8, u8);

impl From<(u8, u8, u8)> for Rgb {
    fn from(t: (u8, u8, u8)) -> Self {
        Rgb(t.0, t.1, t.2)
    }
}

impl TryFrom<&str> for Rgb {
    type Error = String;
    fn try_from(s: &str) -> Result<Self, String> {
        let s = s.strip_prefix('#').ok_or("缺少 #")?;
        if s.len() != 6 {
            return Err(format!("长度应为 6，实际 {}", s.len()));
        }
        let p = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string());
        Ok(Rgb(p(0)?, p(2)?, p(4)?))
    }
}

impl FromStr for Rgb {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        Rgb::try_from(s)
    }
}

impl Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

fn main() {
    let c: Rgb = (255, 128, 0).into(); // 实现 From 白得 Into
    assert_eq!(c.to_string(), "#ff8000"); // 实现 Display 白得 to_string
    assert_eq!(Rgb::try_from("#0a141e"), Ok(Rgb(10, 20, 30)));
    assert_eq!("abc".parse::<Rgb>(), Err("缺少 #".to_string()));
    assert!(u8::try_from(300i32).is_err());
}
```

> 🛠️ 社区实践：函数参数想“接受 `&str` 或 `String`”写 `name: impl Into<String>`；想“接受 `&str`/`String`/`&Path`/`PathBuf`”写 `impl AsRef<Path>`。**实现 `From`，不要直接实现 `Into`**（实现 `From` 会自动得到 `Into`）。

### 同名方法冲突与 UFCS（完全限定语法）

调用 `x.f()` 时的查找顺序：

1. 对接收者类型 `T`，依次尝试 `T`、`&T`、`&mut T`、再解引用后的 `*T`、`&*T`、`&mut *T`……（自动引用/解引用）。
2. 在每一步里，**固有方法（`impl Type { }`）优先于 trait 方法**；
3. 同一步里有多个 trait 方法同名 → **E0034**，必须消歧义。

```rust
trait Pilot {
    fn fly(&self) -> String;
    fn name() -> String; // 关联函数（无 self）
}
trait Wizard {
    fn fly(&self) -> String;
    fn name() -> String;
}

struct Human;

impl Pilot for Human {
    fn fly(&self) -> String {
        "这里是机长".into()
    }
    fn name() -> String {
        "飞行员".into()
    }
}
impl Wizard for Human {
    fn fly(&self) -> String {
        "起！".into()
    }
    fn name() -> String {
        "巫师".into()
    }
}
impl Human {
    fn fly(&self) -> String {
        "*疯狂挥手臂*".into() // 固有方法优先
    }
    fn name() -> String {
        "人类".into()
    }
}

fn main() {
    let h = Human;
    assert_eq!(h.fly(), "*疯狂挥手臂*");
    assert_eq!(Pilot::fly(&h), "这里是机长"); // trait 名 + 方法，传入 self
    assert_eq!(<Human as Wizard>::fly(&h), "起！"); // UFCS 完整写法
    assert_eq!(Human::name(), "人类");
    assert_eq!(<Human as Pilot>::name(), "飞行员"); // 无 self 的关联函数：只能用完整写法
    assert_eq!(<Human as Wizard>::name(), "巫师");
}
```

UFCS = Uniform Function Call Syntax，写法 `<Type as Trait>::method(args)`。没有 `self` 的关联函数不能只写 `Trait::name()`，因为不知道是谁的实现：

```rust,compile_fail,E0790
trait A {
    fn name() -> String;
}
struct X;
impl A for X {
    fn name() -> String {
        String::new()
    }
}
fn main() {
    let _ = A::name();
}
```

```text
error[E0790]: cannot call associated function on trait without specifying the corresponding `impl` type
```

没有固有方法时的冲突：

```rust,compile_fail,E0034
trait A {
    fn f(&self) {}
}
trait B {
    fn f(&self) {}
}
struct X;
impl A for X {}
impl B for X {}
fn main() {
    X.f();
}
```

```text
error[E0034]: multiple applicable items in scope
help: disambiguate the method for candidate #1
  | A::f(&X);
```

UFCS 的另一个常见用途：把方法当函数传：`.map(ToString::to_string)`、`.map(str::len)`、`.map(String::from)`、`.for_each(drop)`。

### Newtype 模式：绕开孤儿规则

给外部类型实现外部 trait？包一层 tuple struct（零成本，编译后就是内部值）：

```rust
use std::fmt::{self, Display};
use std::ops::Deref;

struct Wrapper(Vec<String>);

impl Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

// 想直接用 Vec 的方法（len/iter/…）？实现 Deref
impl Deref for Wrapper {
    type Target = Vec<String>;
    fn deref(&self) -> &Vec<String> {
        &self.0
    }
}

fn main() {
    let w = Wrapper(vec!["a".into(), "b".into()]);
    assert_eq!(w.to_string(), "[a, b]");
    assert_eq!(w.len(), 2); // 来自 Deref
}
```

> 🛠️ 社区实践：newtype 还用于：类型安全（`UserId(u64)` 与 `OrderId(u64)` 不会搞混）、给原始类型加不变量（`NonEmptyString`）、隐藏实现类型。`derive_more` crate 可以自动 derive `Display/From/Add/Deref`，免写样板。
>
> ⚠️ 坑：滥用 `Deref` 模拟“继承”被认为是反模式（Deref 多态）；仅当 newtype 的语义确实“就是它的内部类型”（智能指针/包装器）时才用。

### 扩展 trait（Extension Trait）

给外部类型“加方法”：定义本地 trait + 为外部类型实现。

```rust
trait StrExt {
    fn shout(&self) -> String;
}

impl StrExt for str {
    fn shout(&self) -> String {
        self.to_uppercase() + "!"
    }
}

// 用 blanket impl 给所有迭代器加方法
trait IterExt: Iterator + Sized {
    fn sum_squares(self) -> u64
    where
        Self: Iterator<Item = u64>,
    {
        self.map(|x| x * x).sum()
    }
}
impl<I: Iterator> IterExt for I {}

fn main() {
    assert_eq!("hello".shout(), "HELLO!");
    assert_eq!([1u64, 2, 3].into_iter().sum_squares(), 14);
}
```

使用方必须 `use` 这个 trait。命名习惯：`XxxExt`（`FutureExt`、`StreamExt`、`IteratorExt`）。**社区著名例子**：`itertools::Itertools`、`futures::StreamExt`、`tokio::io::AsyncReadExt`、`anyhow::Context`、`tracing`、`rayon::prelude::*`。

### Sealed trait（封印 trait）

想让别人**能用 trait，但不能为自己的类型实现它**（保留日后新增方法而不破坏兼容的自由）：把一个私有的 supertrait 放进私有模块。

```rust
mod sealed {
    pub trait Sealed {}
    impl Sealed for u8 {}
    impl Sealed for u16 {}
}

/// 外部 crate 看得见 Bits，却无法实现它：因为实现它必须先实现 Sealed，而 Sealed 在私有模块里。
pub trait Bits: sealed::Sealed {
    const BITS_COUNT: u32;
}
impl Bits for u8 {
    const BITS_COUNT: u32 = 8;
}
impl Bits for u16 {
    const BITS_COUNT: u32 = 16;
}

fn bits_of<T: Bits>() -> u32 {
    T::BITS_COUNT
}

fn main() {
    assert_eq!(bits_of::<u8>() + bits_of::<u16>(), 24);
}
```

> 🛠️ 社区实践：标准库的 `std::os::unix::fs::MetadataExt` 之类、`serde` 的 `Serializer` 内部、很多生态库都用这个模式。对外公开 trait 又想保留“加方法不算 breaking change”时用。

### 标记 trait（Marker）与 auto trait

**标记 trait**：没有方法，只携带“这个类型满足某性质”的信息。标准库：`Copy`、`Send`、`Sync`、`Sized`、`Unpin`、`Eq`。自己也能写：

```rust
trait Validated {}

struct Email(#[allow(dead_code)] String);
impl Validated for Email {}

fn send_to<T: Validated>(_: &T) {}

fn main() {
    send_to(&Email("a@b.c".into()));
}
```

**auto trait**（自动 trait）：编译器会**自动**为“所有字段都满足”的类型实现，不用写 `impl`。`Send`、`Sync`、`Unpin`、`UnwindSafe`、`RefUnwindSafe` 属于此类。例外靠**否定实现**：`Rc<T>` 里有 `impl !Send`，所以只要结构体含 `Rc`，整个结构体自动不是 `Send`。

```rust
fn assert_send_sync<T: Send + Sync>() {}

struct Plain {
    a: i32,
    b: String,
}

fn main() {
    assert_send_sync::<Plain>(); // 自动满足
    // assert_send_sync::<std::rc::Rc<i32>>(); // ✗ E0277
}
```

> 💡 小知识：自己手动声明 `unsafe impl Send for MyType {}` 等于向编译器**保证**线程安全——错了是 UB（见第 20 章）。

### derive 还是手写？

| 情况 | 建议 |
|---|---|
| `Debug`、`Clone`、`Copy`、`PartialEq`、`Eq`、`Hash`、`Default`、`PartialOrd`、`Ord` 且语义就是“所有字段”的逻辑 | `#[derive(..)]` |
| 泛型类型 `struct W<T>`，`#[derive(Clone)]` 会自动加上 `T: Clone` 约束 | 通常对；但若字段是 `PhantomData<T>`/`Rc<T>` 本不需要 `T: Clone` 时，**手写**以避免多余约束 |
| 比较/哈希只看部分字段（如上 `Version`） | 手写 `PartialEq`+`Hash`（成对） |
| 想要自定义 `Debug` 显示（隐藏密码） | 手写 `Debug` |
| `Display` | 总是手写（derive 不支持；`derive_more`/`thiserror` 可生成） |
| `Default` 某字段默认值不是 `Default::default()` | 手写，或用 `#[default]`（枚举） |

```rust
#[derive(Debug, Default, Clone, PartialEq)]
enum Mode {
    #[default]
    Idle,
    Busy,
}

#[derive(Debug, Default, Clone, PartialEq)]
struct Config {
    name: String,
    retries: u32,
    mode: Mode,
}

fn main() {
    let c = Config { retries: 3, ..Default::default() }; // 结构体更新语法
    assert_eq!(c.mode, Mode::Idle);
    assert_eq!(c.name, "");
    assert_ne!(c.mode, Mode::Busy);
}
```

> 🔍 想不起名字时：“derive 宏”、“`#[derive]` 属性”、“自动实现 trait”、“structural impl”。想知道 derive 展开成什么：`cargo expand`（社区工具）或 rust-analyzer 的 “Expand macro recursively”。

### 泛型 vs trait 对象 vs 枚举：选择速记

- 类型集合**封闭且已知** → `enum`（最快、可穷尽 match）。
- 类型集合**开放**（用户可扩展，如插件）→ `dyn Trait`。
- 一次只会有一种类型，追求性能 → 泛型 / `impl Trait`。
- 仅想隐藏返回类型（迭代器/闭包）→ `-> impl Trait`。

综合项目 `p04_plugin_inventory` 里能同时看到这三种选择：物品用 `Box<dyn Item>`（开放，可能新增物品种类），容量用常量泛型 `Inventory<const CAP>`，迭代器适配器用 blanket impl。

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 定义 trait | `trait T { fn f(&self); }` | 定义 trait |
| 为类型实现 | `impl T for X { .. }` | 为类型实现 trait |
| 默认方法 | 方法带函数体 | 默认实现 |
| 参数接受任意实现者 | `x: &impl T` / `x: &T where T: Trait` | 把 trait 用作参数 |
| 多个约束 | `T: A + B` | 用 `+` 指定多个约束 |
| 复杂约束 | `where T: A, U: B, I::Item: C` | 用 `where` 简化 |
| 返回某 trait 的实现者 | `-> impl T` | 返回实现了 trait 的类型 |
| 运行期多态 | `Box<dyn T>` / `&dyn T` | trait 对象 |
| 带线程安全的对象 | `Box<dyn T + Send + Sync>` | `dyn Trait + Send` |
| 有条件的方法 | `impl<T: A> X<T> { .. }` | 条件实现 |
| 给一大类类型实现 | `impl<T: A> B for T {}` | blanket impl |
| 一个类型一个 `Item` | `type Item;` | 关联类型 |
| 类型可对多个 X 实现 | `trait T<X>` | 关联类型 vs 泛型参数 |
| 类型级常量 | `const N: u32;` | 关联常量 |
| 要求另一个 trait | `trait B: A` | supertrait |
| 借出型迭代器 | `type Item<'a> where Self: 'a;` | GAT |
| 泛型方法不影响 `dyn` | `fn f<T>(..) where Self: Sized` | 对象安全 |
| 还原具体类型 | `as_any()` + `downcast_ref::<T>()` | as_any |
| 同名方法 | `<X as T>::f(&x)` | UFCS |
| 外部类型 + 外部 trait | newtype `struct W(Vec<T>);` | newtype |
| 给外部类型加方法 | 扩展 trait `trait XExt` | 扩展 trait |
| 禁止外部实现 | sealed（私有 supertrait） | sealed trait |
| 运算符 | `impl Add for X` | 运算符重载 |
| 自动实现 | `#[derive(Debug, Clone, ..)]` | derive 还是手写 |
| trait 里 async | `async fn f(&self)` | RPITIT/async |

## 常见编译错误

| 错误码 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| E0046 | 缺少 trait 要求的方法 | `impl Tr for X {}`，漏写 `fn b` | 补全，或在 trait 里给默认实现 |
| E0117 | 孤儿规则 | `impl Display for Vec<i32>` | newtype 包装 / 扩展 trait |
| E0119 | impl 冲突 | `impl<X: Clone> T for X` 与 `impl T for String` 并存 | 去掉一个，或缩小 blanket 范围 |
| E0277 | 类型未实现所需 trait | `fn p<T: Display>(t: T)` 传无 `Display` 的结构体 | 实现 trait / 换类型 |
| E0599 | 方法找不到（常因 trait 未 `use`） | 调 `x.area()` 但没 `use shapes::Area` | `use` 该 trait |
| E0038 | trait 不是 dyn 兼容 | `trait A { fn dup(&self) -> Self; }` 用在 `&dyn A` | `where Self: Sized` / 返回 `Box<dyn A>` / 改用泛型 |
| E0191 | `dyn Trait` 缺关联类型值 | `&dyn A`（`A` 有 `type T`） | `&dyn A<T = i32>` |
| E0782 | 裸 trait 当类型 | `fn f(_: &Animal)` | 加 `dyn` |
| E0746 | 按值返回 `dyn` | `fn f() -> dyn A` | `Box<dyn A>` 或 `impl A` |
| E0161 | 按值使用 `dyn` | `b.n()`（`fn n(self)`） | 用 `self: Box<Self>` 或 `where Self: Sized` |
| E0034 | 同名方法歧义 | 两个 trait 都有 `f` | `A::f(&x)` / `<X as A>::f(&x)` |
| E0790 | 无 self 的关联函数没指明类型 | `A::name()` | `<X as A>::name()` |
| E0308 | 返回 `impl Trait` 的多个分支类型不同 | `if b { A } else { B }` | `Box<dyn T>` / 枚举 |
| E0220 | 关联类型不存在 | `X::U`（`X: A` 无 `U`） | 改正名字 |
| E0207 | impl 的类型参数没被约束 | `impl<T: Default> S { }` | 把 `T` 放进 Self 类型/trait 参数 |
| E0369 | 运算符没实现 | `a + b`（无 `Add`） | `impl Add for X` |

## 动手实验

1. `cargo run -p lab --bin c10_trait_basics`：改 `Summary` 的默认实现，观察哪些类型受影响；按文件头“试着改改”触发 E0046、E0277、E0117、E0308。
2. `cargo run -p lab --bin c10_trait_objects`：新增 `Bird` 实现 `Animal`，放进 `zoo`，改用 `as_any` 区分；然后给 trait 加泛型方法看 E0038，再用 `where Self: Sized` 修好。
3. `cargo run -p lab --bin c10_trait_assoc`：给 `Windows` GAT 写测试；试着把 `RPITIT` 的 `items` 改成 `Box<dyn Iterator>` 返回，对比分配。
4. `cargo run -p lab --bin c10_trait_std`：把 `Hash` 改成哈希 `label`，观察 `HashSet` 去重失效；去掉固有方法 `fly` 看 E0034。
5. `cargo run -p lab --bin p04_plugin_inventory`：新写一个 `Plugin`（“每种类型最多 2 件”），用 `registry.register(..)` 注册。

## 自测题

**1. 孤儿规则是什么？为什么存在？**

<details><summary>答案</summary>

实现 trait 时，trait 或类型至少有一个定义在当前 crate。目的是保证一致性（coherence）：整个依赖图里同一类型对同一 trait 最多一份实现，避免两个 crate 各自给 `Vec<i32>` 实现 `Display` 导致冲突。绕法：newtype 或扩展 trait。

</details>

**2. `fn f(x: impl T)` 与 `fn f<X: T>(x: X)` 的区别？**

<details><summary>答案</summary>

功能几乎相同（前者是语法糖）。差别：前者每个参数是独立的匿名泛型，无法要求两个参数同类型，也无法用 turbofish 指定该参数；后者可以命名 `X`、在多处复用、在 `where` 里引用。

</details>

**3. 为什么 `fn pick(b: bool) -> impl Summary { if b { A } else { B } }` 编译不过？**

<details><summary>答案</summary>

返回位置的 `impl Trait` 只代表**一种**具体类型，由函数体决定；两个分支类型不同会 E0308。需要运行期选择：返回 `Box<dyn Summary>` 或枚举。

</details>

**4. 什么样的 trait 不是 dyn 兼容的？举 3 个原因。**

<details><summary>答案</summary>

方法返回/参数含 `Self`（如 `fn dup(&self) -> Self`）；方法有泛型参数；有关联常量；supertrait 要求 `Sized`；方法无接收者（关联函数）；`async fn`/返回 `impl Trait`。可对单个方法加 `where Self: Sized` 把它排除出 vtable。

</details>

**5. 关联类型和泛型参数 trait 怎么选？**

<details><summary>答案</summary>

一个实现者只会对应唯一一个这样的类型 → 关联类型（`Iterator::Item`）；同一类型可能对多个不同 `X` 实现（`From<X>`、`Add<Rhs>`）→ 泛型参数。关联类型使用方更省事，调用时不用再写参数。

</details>

**6. `&dyn Trait` 为什么是 16 字节？**

<details><summary>答案</summary>

胖指针：8 字节数据指针 + 8 字节 vtable 指针（vtable 含 drop、size、align、方法地址）。

</details>

**7. `a == b` 但 `hash(a) != hash(b)` 会怎样？**

<details><summary>答案</summary>

违反 `Hash`/`Eq` 契约。编译不报错，但 `HashMap`/`HashSet` 查找可能找不到明明存在的键、重复元素去重失败。手写 `Hash` 时只哈希参与 `==` 的字段。

</details>

**8. 一个类型有固有方法 `fly` 且实现了两个带 `fly` 的 trait。`x.fly()` 调用哪个？怎样调用 trait 的？**

<details><summary>答案</summary>

固有方法优先。调用 trait 版本：`Pilot::fly(&x)` 或 `<X as Pilot>::fly(&x)`（UFCS）。两个 trait 都有同名方法且无固有方法时 `x.fly()` 报 E0034。

</details>

**9. 实现了 `Display` 为什么就能 `.to_string()`？**

<details><summary>答案</summary>

标准库里有 blanket impl：`impl<T: Display + ?Sized> ToString for T`。所有 `Display` 类型自动获得 `ToString`。

</details>

**10. `Box<dyn Animal>` 和 `Box<dyn Animal + Send>` 区别？什么时候必须写 `+ Send`？**

<details><summary>答案</summary>

后者额外保证内部类型是 `Send`，可以移动到其他线程（如传给 `thread::spawn`、`tokio::spawn`）。前者不保证，所以不能跨线程。两者是不同类型，`+ Send` 的可以隐式转成不带的。

</details>

## 关键词索引

- `AsRef` / `Borrow` / `ToOwned` → 标准库 trait 速览
- `as_any` / `downcast_ref` / `Any` → as_any 向下转型
- associated const → 关联常量
- associated type（关联类型）→ 关联类型 vs 泛型参数
- async fn in trait → Trait 里的 impl Trait 与 async fn
- auto trait（`Send`/`Sync`/`Unpin`）→ 标记 trait 与 auto trait
- blanket impl → blanket impl
- `Box<dyn Trait>` / `&dyn Trait` / `Rc<dyn Trait>` → trait 对象
- coherence / orphan rule → 孤儿规则
- `Default` → derive 还是手写
- `derive` → derive 还是手写
- dyn compatible（对象安全）→ 对象安全 / dyn 兼容
- extension trait → 扩展 trait
- `From` / `Into` / `TryFrom` / `FromStr` → From / Into 配合
- GAT → 泛型关联类型
- `impl Trait`（参数/返回）→ 把 trait 用作参数 / 返回实现了 trait 的类型
- marker trait → 标记 trait
- newtype → Newtype 模式
- `Ord` / `PartialOrd` / `Eq` / `PartialEq` / `Hash` → 细节一节
- operator overloading（`std::ops`）→ 运算符重载
- RPITIT → Trait 里的 impl Trait
- sealed trait → Sealed trait
- `Self: Sized` → 对象安全
- supertrait → Supertrait
- trait bound / `where` → 把 trait 用作参数
- trait upcasting → Supertrait
- UFCS / `<T as Trait>::f` → 同名方法与 UFCS
- vtable / fat pointer → trait 对象

## 扩展阅读

- 官方：[10.2 Traits](https://doc.rust-lang.org/book/ch10-02-traits.html)、[18.2 Using Trait Objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)、[20.2 Advanced Traits](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html)
- Reference：[Traits](https://doc.rust-lang.org/reference/items/traits.html)（含 Dyn compatibility 一节）、[Trait and lifetime bounds](https://doc.rust-lang.org/reference/trait-bounds.html)
- Rust API Guidelines：[Interoperability（该实现哪些 trait）](https://rust-lang.github.io/api-guidelines/interoperability.html)、[Future proofing（sealed）](https://rust-lang.github.io/api-guidelines/future-proofing.html)
- 博客：Rust Blog《Announcing `async fn` and return-position `impl Trait` in traits》；Niko Matsakis 关于 GAT/trait 上转的文章
- 社区 crate：`dyn-clone`、`async-trait`、`trait-variant`、`enum_dispatch`、`derive_more`、`itertools`、`thiserror`
- 上一篇：[ch10-generics.md](ch10-generics.md) ｜ 下一篇：[ch10-lifetimes.md](ch10-lifetimes.md)
