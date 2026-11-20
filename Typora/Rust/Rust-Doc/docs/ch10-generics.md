# 第 10 章（上）：泛型 Generics

> 对应官方：[Ch10 Generic Types, Traits, and Lifetimes](https://doc.rust-lang.org/book/ch10-00-generics.html)、[10.1 Generic Data Types](https://doc.rust-lang.org/book/ch10-01-syntax.html)
> 配套演示：
> - `cargo run -p lab --bin c10_generic_basics`
> - `cargo run -p lab --bin c10_const_generics`
> - `cargo run -p lab --bin c10_phantom_sized`
> - `cargo run -p lab --bin c10_monomorphization`（想看计时请加 `--release`）
> - 综合项目：`cargo run -p lab --bin p04_plugin_inventory`
>
> 难度：入门 → 进阶 ｜ 阅读时间：约 60 分钟
>
> 本章是第 10 章三部曲的第一篇：**泛型**（本文）→ [trait](ch10-traits.md) → [生命周期](ch10-lifetimes.md)。三者总是一起出现，建议按顺序读。

## 本章你会学到

- 为什么需要泛型：把“逻辑相同、类型不同”的代码合并成一份
- 泛型函数、泛型结构体、泛型枚举、泛型方法的语法
- 只对部分类型生效的 `impl`（`impl Point<f64>`）
- **单态化**（monomorphization）：为什么泛型在 Rust 里没有运行期开销
- 官方书没讲、但每天都会碰到的东西：turbofish `::<>`、默认类型参数、**常量泛型**、`PhantomData`、`?Sized`
- 泛型 vs trait 对象（`dyn`）怎么选

## 为什么需要泛型

> 🧠 对比：Swift 的 `func largest<T: Comparable>(_ a: [T]) -> T`、C++ 的 `template<typename T>`、Java 的 `<T extends Comparable<T>>`、Go 1.18 的 `[T cmp.Ordered]`，都是同一件事。Rust 最像 C++ 模板（编译期展开），但**必须提前声明约束**（C++20 之前模板是“鸭子类型”，错误信息出名地长）。Java 的泛型是类型擦除（运行期没有 `T`），Rust 不擦除。

先看没有泛型时我们怎么写。两个函数，逻辑一模一样，只有类型不同：

```rust
fn largest_i32(list: &[i32]) -> &i32 {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn largest_char(list: &[char]) -> &char {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    assert_eq!(largest_i32(&[34, 50, 25, 100, 65]), &100);
    assert_eq!(largest_char(&['y', 'm', 'a', 'q']), &'y');
}
```

两份代码，改一处就得改两处，迟早漏。解决办法有两层：

1. **提取函数**：把重复的“找最大”逻辑放进一个函数（官方书先讲的是这个，用来说明“泛型是提取函数的类型版”）。
2. **泛型**：函数本身也对“类型”做抽象，类型成为函数的一个参数。

> 💡 小知识：值参数 `list` 是“在运行期被传入的值”；类型参数 `T` 是“在编译期被传入的类型”。**泛型 = 类型层面的函数参数**。这个视角会一路帮你读懂 `Vec<T>`、`impl<T> ...`、`where T: ...`。

## 在函数定义中使用泛型（In Function Definitions）

语法：函数名后面的尖括号里声明类型参数，之后签名和函数体里都能用它。

```rust,compile_fail,E0369
fn largest<T>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}
```

编译器给出的真实报错：

```text
error[E0369]: binary operation `>` cannot be applied to type `&T`
```

为什么？`T` 可以是**任何**类型，而不是所有类型都能比大小（比如一个没实现 `PartialOrd` 的结构体）。Rust 不会假设，你必须**声明**“`T` 至少具备 `>` 的能力”：

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    assert_eq!(largest(&[34, 50, 25, 100, 65]), &100);
    assert_eq!(largest(&[1.5, 0.2, 9.75]), &9.75);
    assert_eq!(largest(&['y', 'm', 'a', 'q']), &'y');
    assert_eq!(largest(&["pear", "apple", "zebra"]), &"zebra");
}
```

`T: PartialOrd` 叫做 **trait 约束**（trait bound），详细语法在 [ch10-traits.md](ch10-traits.md)。现在只要记住：**泛型 + 约束 = 声明“我接受任意类型，只要它会做这些事”**。

### 为什么返回 `&T` 而不是 `T`

如果想返回 `T`（拿走所有权），就会遇到“不能从切片里搬出元素”的问题：

```rust,compile_fail,E0508
fn largest<T: PartialOrd>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}
```

```text
error[E0508]: cannot move out of type `[T]`, a non-copy slice
error[E0507]: cannot move out of a shared reference
```

两条出路：

- 返回 `&T`（上面的做法，零拷贝，最常用）；
- 加约束 `T: Copy`（便宜的小类型）或 `T: Clone`（调用 `.clone()`，会拷贝）。

```rust
fn largest_copy<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    assert_eq!(largest_copy(&[3, 9, 2]), 9);
}
```

### 类型参数的命名习惯

没有硬性规定，但约定俗成（读别人代码时能少想一步）：

| 名字 | 常见含义 |
|------|----------|
| `T` | 最普通的“某个类型”（Type） |
| `U`、`V` | 第二、第三个类型 |
| `E` | 错误类型（`Result<T, E>`） |
| `K`、`V` | 键、值（`HashMap<K, V>`） |
| `I` | 迭代器（Iterator）或索引 |
| `F` | 函数/闭包（`F: Fn(...)`） |
| `R` | 返回值或 Reader |
| `S` | 状态或 Self/String 之类的“某个具体含义的类型” |
| `N`、`M` | 常量泛型的长度（`const N: usize`） |
| `'a`、`'b` | 生命周期参数（见 [ch10-lifetimes.md](ch10-lifetimes.md)） |

> 🛠️ 社区实践：类型参数**有含义时**就用有含义的名字，比如 `Item`、`Key`。但简短的 `T` 在小范围内最常见。`clippy` 不会管你的命名。

### 一个函数里可以有多个类型参数

```rust
fn pair_to_string<A: ToString, B: ToString>(a: A, b: B) -> String {
    format!("({}, {})", a.to_string(), b.to_string())
}

fn main() {
    assert_eq!(pair_to_string(1, "x"), "(1, x)");
    assert_eq!(pair_to_string(2.5, 'c'), "(2.5, c)");
}
```

`A` 和 `B` 可以是同一个类型，也可以不同；各自独立推断。

## 在结构体定义中使用泛型（In Struct Definitions）

```rust
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

fn main() {
    let integer = Point { x: 5, y: 10 };
    let float = Point { x: 1.0, y: 4.0 };
    println!("{integer:?} {float:?}");
}
```

注意 `x` 和 `y` 用的是**同一个** `T`，所以它们必须是同一种类型：

```rust,compile_fail,E0308
struct Point<T> {
    x: T,
    y: T,
}

fn main() {
    let wont_work = Point { x: 5, y: 4.0 };
}
```

```text
error[E0308]: mismatched types
```

编译器在 `x: 5` 处把 `T` 推断为整数，到 `y: 4.0` 发现不匹配。想要两个类型：

```rust
#[derive(Debug)]
struct Point<T, U> {
    x: T,
    y: U,
}

fn main() {
    let both_integer = Point { x: 5, y: 10 };
    let both_float = Point { x: 1.0, y: 4.0 };
    let integer_and_float = Point { x: 5, y: 4.0 };
    println!("{both_integer:?} {both_float:?} {integer_and_float:?}");
}
```

> ⚠️ 坑：类型参数太多（`Foo<A, B, C, D, E>`）通常是设计信号：要么拆结构体，要么把一部分换成 trait 的**关联类型**（见 [ch10-traits.md](ch10-traits.md)）。

## 在枚举定义中使用泛型（In Enum Definitions）

你已经天天用着两个泛型枚举了：

```rust
// 标准库里的真实定义（简化）
enum Option<T> {
    Some(T),
    None,
}

enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Option<T>` 表示“有一个 `T` 或没有”，`Result<T, E>` 表示“成功得到 `T` 或失败得到 `E`”。**同一份定义对任意类型都能用**，这就是泛型枚举的意义。

```rust
#[derive(Debug)]
enum MyOption<T> {
    Nothing,
    Just(T),
}

#[derive(Debug)]
enum MyResult<T, E> {
    Good(T),
    Bad(E),
}

fn main() {
    let some: MyOption<i32> = MyOption::Just(3);
    let ok: MyResult<u8, String> = MyResult::Good(7);
    let err: MyResult<u8, String> = MyResult::Bad("boom".to_string());
    println!("{some:?} {ok:?} {err:?}");
}
```

注意 `MyOption::Nothing` 不带数据，编译器无法单靠它推断出 `T`，所以经常需要类型标注：

```rust,compile_fail,E0282
enum MyOption<T> {
    Nothing,
    Just(T),
}

fn main() {
    let x = MyOption::Nothing;
}
```

```text
error[E0282]: type annotations needed for `MyOption<_>`
```

修复：`let x: MyOption<i32> = MyOption::Nothing;` 或 `MyOption::<i32>::Nothing`（后一种就是 turbofish，下面会讲）。

> 🧠 对比：Swift 的 `Optional<Wrapped>` 和 `Result<Success, Failure>` 正好是同样的东西；Swift 里 `nil` 的类型也需要上下文推断。ObjC 没有泛型枚举，最接近的是 `nullable` 指针 + `NSError **`。

## 在方法定义中使用泛型（In Method Definitions）

给泛型结构体写方法时，`impl` 后面也要**声明**一次类型参数：

```rust
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

fn main() {
    let p = Point { x: 5, y: 10 };
    assert_eq!(p.x(), &5);
}
```

`impl<T> Point<T>`：前一个 `<T>` 是**声明**（“接下来我要用一个类型参数 T”），后一个 `Point<T>` 是**使用**。你也可以只给某个具体类型写方法——这时 `impl` 后面不需要 `<T>`：

```rust
struct Point<T> {
    x: T,
    y: T,
}

// 只有 Point<f32> 才有这个方法，Point<i32>、Point<f64> 都没有。
impl Point<f32> {
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

fn main() {
    let p = Point { x: 3.0f32, y: 4.0 };
    assert_eq!(p.distance_from_origin(), 5.0);
}
```

```rust,compile_fail,E0599
struct Point<T> {
    x: T,
    y: T,
}
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}
fn main() {
    Point { x: 1i32, y: 2 }.distance_from_origin();
}
```

```text
error[E0599]: no method named `distance_from_origin` found for struct `Point<i32>` in the current scope
```

> 💡 小知识：同一个类型可以有多个 `impl` 块。`impl<T> Point<T>`（通用方法）和 `impl Point<f64>`（专用方法）能同时存在，只要方法名不冲突。这在标准库里到处是：`Vec<u8>` 的一些方法、`Option<Option<T>>::flatten`、`Option<&T>::copied` 都是只给特定形状的类型提供的。

### 方法自己也可以有额外的泛型参数

类型自带的参数（`X1, Y1`）和方法自带的参数（`X2, Y2`）互不相干，可以混合：

```rust
struct Point<X1, Y1> {
    x: X1,
    y: Y1,
}

impl<X1, Y1> Point<X1, Y1> {
    // 消耗 self 和 other，取 self 的 x、other 的 y
    fn mixup<X2, Y2>(self, other: Point<X2, Y2>) -> Point<X1, Y2> {
        Point { x: self.x, y: other.y }
    }
}

fn main() {
    let p1 = Point { x: 5, y: 10.4 };
    let p2 = Point { x: "Hello", y: 'c' };
    let p3 = p1.mixup(p2);
    assert_eq!(p3.x, 5);
    assert_eq!(p3.y, 'c');
}
```

### 泛型关联函数（没有 `self` 的函数）

没有 `self` 的函数叫**关联函数**，用 `类型::函数名()` 调用，常用作构造器。

```rust
#[derive(Debug, PartialEq)]
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Stack { items: Vec::new() }
    }
    fn with(first: T) -> Self {
        Stack { items: vec![first] }
    }
    fn push(&mut self, t: T) -> &mut Self {
        self.items.push(t);
        self
    }
}

fn main() {
    let mut s = Stack::new(); // T 稍后由 push 推断
    s.push(1).push(2);
    assert_eq!(s, Stack { items: vec![1, 2] });
    let t = Stack::with("x");
    assert_eq!(t.items, ["x"]);
}
```

`Self` 在 `impl<T> Stack<T>` 里就是 `Stack<T>` 的简写。

### `impl<T> From<T> for ...`：为“任意类型”写转换

`From` 是标准库里最常见的泛型 trait，`From<T>` 的 `T` 就是“从什么类型转换来”：

```rust
#[derive(Debug, PartialEq)]
struct Wrapper<T>(T);

// 对任意 T：Wrapper<T> 可以由 T 转换得到
impl<T> From<T> for Wrapper<T> {
    fn from(t: T) -> Self {
        Wrapper(t)
    }
}

fn main() {
    let a: Wrapper<i32> = 5.into(); // 实现了 From 就自动获得 Into
    let b = Wrapper::from("hi");
    assert_eq!(a, Wrapper(5));
    assert_eq!(b, Wrapper("hi"));
}
```

> 💡 小知识：标准库还有一个对所有 `T` 成立的实现 `impl<T> From<T> for T`（自己转自己）。因此你写 `impl<T> From<T> for T` 之类会 E0119（冲突的实现）。上面 `Wrapper<T>` 与 `T` 是不同类型，所以不冲突。
>
> 🔍 想不起名字时：这类 `impl<T> Trait for X<T>` 叫 **泛型 impl / blanket impl**（毯子实现），“为一大类类型一次写完”。blanket impl 的完整讲解在 [ch10-traits.md](ch10-traits.md)。

## 泛型代码的性能：单态化（Performance of Code Using Generics）

> 官方结论：**使用泛型不会让程序比使用具体类型更慢。**

原理叫 **单态化**（monomorphization，“变成单一形态”）：编译器在编译期看你实际用了哪些具体类型，为每一种生成一份专用代码。

```rust
fn main() {
    let integer = Some(5);
    let float = Some(5.0);
    println!("{integer:?} {float:?}");
}
```

编译器看到 `Option<i32>` 和 `Option<f64>` 各用一次，就展开成类似下面的东西（概念示意）：

```rust
enum Option_i32 {
    Some(i32),
    None,
}
enum Option_f64 {
    Some(f64),
    None,
}

fn main() {
    let integer = Option_i32::Some(5);
    let float = Option_f64::Some(5.0);
    let _ = (integer, float);
}
```

演示 `c10_monomorphization` 里用函数地址证明了这一点：

```text
generic_name(&1u8)  -> u8
generic_name(&"s")  -> &str
函数地址 (u8 版 vs i64 版，不同)：0x100561cd8 vs 0x100561cf8
```

### 静态分发 vs 动态分发

| | 泛型（`T: Trait`、`impl Trait`） | trait 对象（`dyn Trait`） |
|---|---|---|
| 分发方式 | 静态：编译期确定调用谁 | 动态：运行期查 vtable |
| 代码 | 每个类型一份（体积 ↑） | 只有一份 |
| 能否内联 | 能，编译器可深度优化 | 通常不能 |
| 指针大小 | `&T` = 8 字节 | `&dyn Trait` = **16 字节**（数据指针 + vtable 指针） |
| 异构集合 `Vec<…>` | ✗（元素必须同一类型） | ✓ `Vec<Box<dyn Shape>>` |
| 编译期 | 更慢（要生成多份） | 更快 |
| 二进制大小 | 可能膨胀 | 更小 |

`c10_monomorphization` 实测输出（arm64）：

```text
&Circle             = 8 字节
&dyn Shape          = 16 字节 (数据指针 + vtable 指针)
Box<dyn Shape>      = 16 字节
&[i32]（切片也是胖）= 16 字节 (指针 + 长度)
&str                = 16 字节
Option<&dyn Shape>  = 16 字节 (空指针优化)
```

> 💡 小知识：`&[T]`、`&str`、`&dyn Trait` 统称**胖指针**（fat pointer）：指针 + 一段元数据（切片长度或 vtable 地址）。这些类型的指向对象是“动态大小类型”（DST），见下面的 `?Sized`。

```rust
use std::mem::size_of;

trait Shape {}

fn main() {
    assert_eq!(size_of::<&u8>(), size_of::<usize>());
    assert_eq!(size_of::<&dyn Shape>(), 2 * size_of::<usize>());
    assert_eq!(size_of::<&[i32]>(), 2 * size_of::<usize>());
    assert_eq!(size_of::<Box<dyn Shape>>(), 2 * size_of::<usize>());
}
```

> 🛠️ 社区实践：默认用泛型/`impl Trait`（零开销、好优化）；只有需要**异构集合**、**插件**、**减少编译时间/二进制体积**、或**运行期才决定类型**时才用 `dyn`。库作者常提供泛型 API，再在内部或外部提供 `dyn` 版本。**不要为了“省代码”过早用 `dyn`，也不要为了“快”过早泛型化**，先测量。

### 泛型的代价：代码膨胀与“内层非泛型函数”技巧

每个类型一份代码，所以泛型函数很大、被很多类型调用时会让二进制变大、编译变慢。社区的标准缓解办法：**把泛型“薄壳”留在外面，把实际工作放进一个非泛型的内层函数**。标准库的 `std::fs::read` 就是这样做的：

```rust
use std::path::Path;

// 对外：泛型，接受 &str、String、PathBuf、&Path……一切 AsRef<Path>
fn file_len<P: AsRef<Path>>(path: P) -> usize {
    // 内层：非泛型，只被编译一次
    fn inner(path: &Path) -> usize {
        path.as_os_str().len()
    }
    inner(path.as_ref())
}

fn main() {
    assert_eq!(file_len("a.txt"), 5);
    assert_eq!(file_len(String::from("abc")), 3);
    assert_eq!(file_len(Path::new("x/y")), 3);
}
```

> 🛠️ 社区实践：看到 `fn foo<P: AsRef<Path>>(p: P) { fn inner(..) ... }` 不要觉得怪，这是故意的。

## 书里没讲但每天会用的泛型特性

### 显式指定类型：turbofish `::<>`

大多数时候类型靠推断；推断不出来时，用 `::<类型>` 明确指出，因为形状像一条鱼 `::<>`，叫 **turbofish**。

```rust
fn main() {
    let n = "5".parse::<u8>().unwrap(); // 方法上的 turbofish
    let v = (1..=4).collect::<Vec<_>>(); // `_` 让编译器去推断剩下的部分
    let total = (1..=4).sum::<u32>();
    let cap = Vec::<String>::with_capacity(4); // 类型上的 turbofish
    let sz = std::mem::size_of::<(u8, u32)>(); // 函数上的 turbofish
    assert_eq!((n, v.len(), total, cap.capacity() >= 4, sz), (5, 4, 10, true, 8));
}
```

等价的另一种写法是变量标注类型：`let total: u32 = (1..=4).sum();`。选哪个看哪个更清晰：链式调用中途没法标注变量，用 turbofish；单独的 `let` 用标注更好读。

为什么要写 `::<>` 而不是 `parse<u8>()`？因为 `a < b > (c)` 在表达式里有歧义：编译器分不清你在写“比较”还是“泛型实参”。`::` 是消歧义用的。

没有推断出类型时的真实报错：

```rust,compile_fail,E0284
fn main() {
    let n = "5".parse().unwrap();
    println!("{}", n);
}
```

```text
error[E0284]: type annotations needed
```

> 🔍 想不起名字时：“turbofish”、“指定泛型参数”、“`collect::<Vec<_>>()`”、“`parse::<i32>()`”、“`Vec::<i32>::new()`”。

### 默认类型参数（Default Type Parameters）

泛型参数可以有默认值：`<T = i32>`。标准库最著名的例子是运算符 trait `Add<Rhs = Self>`：不写 `Rhs` 就等于“同类型相加”。

```rust
use std::fmt::Debug;

trait Combine<Rhs = Self> {
    type Out;
    fn combine(self, rhs: Rhs) -> Self::Out;
}

impl Combine for i32 {
    // 等价于 Combine<i32>
    type Out = i32;
    fn combine(self, rhs: i32) -> i32 {
        self * 10 + rhs
    }
}

impl Combine<&str> for i32 {
    type Out = String;
    fn combine(self, rhs: &str) -> String {
        format!("{self}{rhs}")
    }
}

// 结构体也可以有默认类型参数
#[derive(Debug, Default)]
struct Wrapper<T = i32>(T);

fn main() {
    assert_eq!(1.combine(2), 12);
    assert_eq!(Combine::<&str>::combine(1, "abc"), "1abc");
    let w: Wrapper = Wrapper::default(); // 即 Wrapper<i32>
    let w2: Wrapper<&str> = Wrapper("x");
    println!("{w:?} {w2:?}");
}
```

两个用途：

1. **向后兼容**：给已有的泛型类型加一个新参数时，给它默认值，老代码不会坏（`Vec<T, A = Global>` 的分配器参数就是这样来的，所以 `Vec<i32>` 依旧能写）。
2. **运算符重载**：`impl Add for Point` 和 `impl Add<f64> for Point` 同时存在，见 [ch10-traits.md](ch10-traits.md)。

> ⚠️ 坑：**默认值只在“类型位置”生效，函数调用的类型推断不会用它**。`Wrapper::default()` 不带标注时，编译器**不会**自动选 `i32`。

### 常量泛型（Const Generics）：把“值”当作参数

类型可以被参数化，**整数、`bool`、`char` 也可以**。语法 `const N: usize`：

```rust
fn sum_array<const N: usize>(arr: [i32; N]) -> i32 {
    arr.iter().sum()
}

fn zeros<T: Default + Copy, const N: usize>() -> [T; N] {
    [T::default(); N]
}

fn main() {
    assert_eq!(sum_array([1, 2, 3]), 6); // N = 3，由实参推断
    assert_eq!(sum_array([10; 5]), 50); // N = 5
    let a = zeros::<u8, 4>(); // turbofish 同时给类型和常量实参
    let b: [f32; 2] = zeros(); // 由标注推断 N = 2
    assert_eq!(a, [0, 0, 0, 0]);
    assert_eq!(b, [0.0, 0.0]);
}
```

**数组的长度是类型的一部分**：`[i32; 3]` 和 `[i32; 4]` 是不同的类型。在常量泛型出现之前（Rust 1.51），标准库只能为长度 0..=32 的数组分别手写实现，所以以前超过 32 的数组连 `Debug` 都没有。现在 `impl<T: Debug, const N: usize> Debug for [T; N]` 一次覆盖全部。

做一个编译期检查形状的矩阵乘法：

```rust
#[derive(Debug, Clone, Copy)]
struct Matrix<const R: usize, const C: usize>([[i32; C]; R]);

impl<const R: usize, const C: usize> Matrix<R, C> {
    // 左 R×C 乘 右 C×K => R×K；内维 C 必须一致，由类型系统保证
    fn mul<const K: usize>(&self, rhs: &Matrix<C, K>) -> Matrix<R, K> {
        let mut out = [[0; K]; R];
        for (i, row) in out.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                *cell = (0..C).map(|k| self.0[i][k] * rhs.0[k][j]).sum();
            }
        }
        Matrix(out)
    }
}

fn main() {
    let a = Matrix([[1, 2, 3], [4, 5, 6]]); // 2x3
    let b = Matrix([[7, 8], [9, 10], [11, 12]]); // 3x2
    let c = a.mul(&b); // 2x2
    assert_eq!(c.0, [[58, 64], [139, 154]]);
}
```

形状不匹配时，在**编译期**就会报 E0308，而不是运行期越界。

常量泛型的限制（截至 Rust 1.97）：

- 参数类型只能是整数、`bool`、`char`。实测 `const N: f64` 的报错：

  ```text
  error: `f64` is forbidden as the type of a const generic parameter
  = note: the only supported types are integers, `bool`, and `char`
  ```
- 常量实参只能是字面量、`{ 块表达式 }` 或另一个常量参数，**不能直接写复杂泛型表达式**如 `[T; N + 1]`（`generic_const_exprs` 仍是 nightly 特性）。
- 编译期断言：在关联常量里 `assert!`，被实例化时才触发：

```rust,compile_fail
struct R<const N: usize>;

impl<const N: usize> R<N> {
    const CHECK: () = assert!(N > 0, "容量必须大于 0");
    fn new() -> Self {
        let () = Self::CHECK;
        R
    }
}

fn main() {
    let _ = R::<0>::new();
}
```

```text
error[E0080]: evaluation panicked: 容量必须大于 0
...
note: the above error was encountered while instantiating `fn R::<0>::new`
```

> 🛠️ 社区实践：常量泛型最常见的用途：固定容量缓冲区（`arrayvec`、`heapless`、`smallvec` 的内联数组）、数学库（`nalgebra`、`glam` 的向量/矩阵维度）、哈希/加密里的固定长度 `[u8; N]`。演示 `c10_const_generics` 里有一个无堆分配的环形缓冲区 `RingBuffer<T, N>`。
>
> 🧠 对比：C++ 的非类型模板参数 `template<size_t N>`；Swift 5.9/6 的 `InlineArray<N, T>`、`Vector` 才开始有类似能力；Java/Go 完全没有（Go 数组长度也是类型的一部分，但泛型里不能对长度参数化）。

### `PhantomData`：占位用的“假字段”

有时类型参数只在**类型层面**起作用，不出现在任何字段里。Rust 不允许“声明了没用到”的类型参数：

```rust,compile_fail,E0392
struct Length<Unit> {
    value: f64,
}
```

```text
error[E0392]: type parameter `Unit` is never used
```

解决：加一个 `PhantomData<Unit>` 字段。它大小为 0，不占内存，只是告诉编译器“我这个类型逻辑上跟 `Unit` 有关”。

```rust
use std::marker::PhantomData;
use std::ops::Add;

struct Meters;
struct Feet;

struct Length<Unit> {
    value: f64,
    _unit: PhantomData<Unit>,
}

impl<Unit> Length<Unit> {
    fn new(value: f64) -> Self {
        Length { value, _unit: PhantomData }
    }
}

impl<Unit> Add for Length<Unit> {
    type Output = Length<Unit>;
    fn add(self, rhs: Self) -> Self::Output {
        Length::new(self.value + rhs.value)
    }
}

impl Length<Feet> {
    fn to_meters(&self) -> Length<Meters> {
        Length::new(self.value * 0.3048)
    }
}

fn main() {
    let a: Length<Meters> = Length::new(3.0);
    let b: Length<Meters> = Length::new(4.5);
    assert_eq!((a + b).value, 7.5);
    let ft: Length<Feet> = Length::new(10.0);
    assert!((ft.to_meters().value - 3.048).abs() < 1e-9);
    assert_eq!(size_of::<Length<Meters>>(), size_of::<f64>()); // 零开销
    assert_eq!(size_of::<PhantomData<String>>(), 0);
}
```

此时 `Length<Meters> + Length<Feet>` 会 E0308：**用类型系统挡住“单位搞混”**（火星气候探测器 1999 年就是因为英制/公制混用坠毁的）。

`PhantomData` 的三种典型用途：

1. **类型标签 / typestate**（如上；`Builder<NoUrl>` → `Builder<HasUrl>`）。
2. **声明所有权/借用关系**：`PhantomData<&'a T>` 表示“我像持有 `&'a T`”；用裸指针写容器时用 `PhantomData<T>` 告诉 drop 检查“我拥有 `T`”。
3. **控制型变与 `Send/Sync`**：`PhantomData<*const ()>` 让类型不是 `Send`；`PhantomData<fn(&'a ()) -> &'a ()>` 让 `'a` 不变（见 [ch10-lifetimes.md](ch10-lifetimes.md) 型变一节）。

> 🛠️ 社区实践：typestate 模式（“把状态编码进类型”）是 Rust 的招牌技巧，`PhantomData` 就是它的底座。
>
> 🧠 对比：C++/Java 里的“幻影类型”（phantom type）概念相同；Swift 里常用空枚举/空结构体做泛型标签，不需要 `PhantomData`，因为 Swift 不检查未使用的泛型参数。

### `Sized` 与 `?Sized`

**所有泛型参数默认带一个隐藏约束 `T: Sized`**（“T 在编译期大小已知”）。因为局部变量、函数参数、返回值都要在栈上留位置，必须知道大小。

“大小未知”的类型叫**动态大小类型**（DST，dynamically sized type）：`str`、`[T]`、`dyn Trait`。它们**不能直接按值使用**，只能通过引用/指针（`&str`、`&[T]`、`Box<dyn Trait>`）。

想让泛型接受它们，写 `T: ?Sized`（读作“T **不一定** Sized”，是唯一的“放宽”约束）：

```rust
use std::fmt::Debug;

fn show_len<T: ?Sized + Debug>(v: &T) -> usize {
    size_of_val(v)
}

fn main() {
    assert_eq!(show_len("héllo"), 6); // T = str：é 占 2 字节
    assert_eq!(show_len(&[1u16, 2, 3][..]), 6); // T = [u16]
    let d: &dyn Debug = &42u64;
    assert_eq!(show_len(d), 8); // T = dyn Debug
}
```

不加 `?Sized` 会怎样（真实报错）：

```rust,compile_fail,E0277
use std::fmt::Debug;

fn show<T: Debug>(_: &T) {}

fn main() {
    let s: &str = "x";
    show(s); // T = str，不是 Sized
}
```

```text
error[E0277]: the size for values of type `str` cannot be known at compilation time
```

`?Sized` 的使用规则：

- 必须通过引用/指针使用 `T`（`&T`、`Box<T>`、`Rc<T>`…）。
- 标准库里到处是：`Box<T: ?Sized>`、`Rc<T: ?Sized>`、`AsRef<T: ?Sized>`、`Borrow<Borrowed: ?Sized>`、`ToString`、`Display for T: ?Sized`。
- 自己写库函数时，**只要你只通过 `&T` 用它，就加上 `?Sized`**：`fn print<T: Display + ?Sized>(t: &T)` 比 `fn print<T: Display>(t: &T)` 更通用（前者能接受 `&str`）。

`trait` 本身 `Self` 默认**不是** `Sized`（`trait Foo` 里的 `Self` 是 `?Sized`），这是 trait 对象能存在的前提；详见 [ch10-traits.md](ch10-traits.md) 的“对象安全/dyn 兼容”。

> 🔍 想不起名字时：“`?Sized`”、“maybe sized”、“DST”、“unsized type”、“fat pointer”、“`T` 不能是 `str`”。

### 泛型 vs 泛型约束放哪

约束可以写在三个位置，功能等价，风格不同：

```rust
use std::fmt::{Debug, Display};

// 1. 尖括号里：简短时最清爽
fn a<T: Display + Clone>(t: &T) -> T {
    t.clone()
}

// 2. where 子句：约束多、长时，让签名主体更清晰
fn b<T, U>(t: &T, u: &U) -> String
where
    T: Display + Clone,
    U: Debug,
{
    format!("{t} {u:?}")
}

// 3. impl Trait 参数：每个参数各自匿名泛型，最短，但不能用 turbofish 指定
fn c(t: &impl Display) -> String {
    t.to_string()
}

fn main() {
    assert_eq!(a(&1), 1);
    assert_eq!(b(&1, &"x"), "1 \"x\"");
    assert_eq!(c(&2.5), "2.5");
}
```

详细对比见 [ch10-traits.md](ch10-traits.md) 的 trait bound 一节。

### 泛型 vs trait 对象：怎么选

```mermaid
flowchart TD
    A[需要对多种类型抽象] --> B{这些类型要放进同一个<br/>Vec / 字段 / 返回值里吗?}
    B -- 是，运行期才知道具体类型 --> C[dyn Trait<br/>Box&lt;dyn T&gt; / &amp;dyn T]
    B -- 否，每次调用只有一种类型 --> D{想要最快、可内联?}
    D -- 是 --> E[泛型 T: Trait / impl Trait]
    D -- 在乎编译时间或体积 --> F[dyn Trait，或内层非泛型函数技巧]
    C --> G{trait 是 dyn 兼容的吗?}
    G -- 否 --> H[拆 trait，加 where Self: Sized，<br/>或改成枚举 enum]
```

> 🛠️ 社区实践：**闭合的、已知的一小撮类型 → 用 `enum`**，比 `dyn` 更快更省事（`match` 穷尽检查），也是 Rust 里最常被忽略的第三选项。`enum_dispatch` crate 能把 trait 调用自动转成枚举 match。

### 没有“特化”：为什么不能给 `Vec<u8>` 单独重写 `T` 的通用实现

C++ 允许模板特化（给 `vector<bool>` 专门写一份）。Rust 的**特化**（specialization，`min_specialization`/`specialization` feature）至今仍是 nightly 特性，因为与生命周期的交互有健全性问题。稳定版的替代方案：

- 给**具体类型**写单独的 `impl Foo<u8>`（如上“方法”一节）；
- 用 trait 的不同实现 + 关联类型/常量把行为分派到类型上；
- 内部用 `std::any::TypeId`/`Any` 做运行期分派（慢，仅限 `'static` 类型）。

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 写泛型函数 | `fn f<T>(x: T)` | 在函数定义中使用泛型 |
| 给类型参数加能力约束 | `T: PartialOrd` / `where T: ...` | 在函数定义中使用泛型 |
| 泛型结构体 | `struct P<T> { x: T }` | 在结构体定义中使用泛型 |
| 泛型枚举 | `enum E<T, U> { A(T), B(U) }` | 在枚举定义中使用泛型 |
| 给泛型类型写方法 | `impl<T> P<T> { ... }` | 在方法定义中使用泛型 |
| 只给特定类型写方法 | `impl P<f64> { ... }` | 在方法定义中使用泛型 |
| 方法自己的泛型 | `fn mixup<U>(self, ..)` | 在方法定义中使用泛型 |
| 显式指定类型 | `parse::<u8>()`、`Vec::<i32>::new()` | turbofish |
| 让编译器推断一部分 | `Vec<_>`、`collect::<Vec<_>>()` | turbofish |
| 泛型参数默认值 | `struct W<T = i32>` / `trait A<R = Self>` | 默认类型参数 |
| 以数组长度为参数 | `fn f<const N: usize>(a: [T; N])` | 常量泛型 |
| 类型参数不出现在字段里 | `PhantomData<T>` | PhantomData |
| 允许 `str`/`[T]`/`dyn T` | `T: ?Sized` | Sized 与 ?Sized |
| 泛型 vs `dyn` | `impl Trait` vs `Box<dyn Trait>` | 单态化 / 泛型 vs trait 对象 |
| 减少泛型膨胀 | 内层非泛型函数 | 泛型的代价 |

## 常见编译错误

| 错误码 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| E0369 | 对 `T` 用了运算符但没声明约束 | `fn f<T>(a: T, b: T) -> bool { a > b }` | 加 `T: PartialOrd` |
| E0277 | 约束不满足 / 尺寸未知 | `fn p<T: Debug>(_: &T)` 传 `&str` | 实现该 trait，或对 DST 加 `T: ?Sized` |
| E0308 | 类型不匹配 | `Point { x: 5, y: 4.0 }`（共用同一个 `T`） | 用两个类型参数 `Point<T, U>` |
| E0282 / E0283 / E0284 | 推断不出类型 | `let v = Vec::new();` / `"5".parse().unwrap()` | 标注类型或 turbofish |
| E0392 | 类型参数/生命周期参数未被使用 | `struct L<U> { v: f64 }` | 加 `PhantomData<U>` 或删参数 |
| E0599 | 该具体类型没有这个方法 | `impl P<f64>` 的方法在 `P<i32>` 上调用 | 换类型或写通用 impl |
| E0508 / E0507 | 不能从切片/引用里 move 元素 | `let m = list[0];`（`T` 非 `Copy`） | 返回 `&T`，或 `T: Copy`/`Clone` |
| E0107 | 泛型实参个数不对 | `Vec<i32, i32, i32>` | 对照定义补齐/删除 |
| E0080 | 常量求值失败（含 const 断言） | `R::<0>::new()` 触发 `assert!(N > 0)` | 传合法常量 |
| E0119 | 冲突的 impl | `impl<T> From<T> for T`（已存在） | 换成不重叠的类型 |

真实报错文字（节选，来自本机 `rustc 1.97.1`）：

```text
error[E0369]: binary operation `>` cannot be applied to type `&T`
error[E0392]: type parameter `U` is never used
error[E0599]: no method named `d` found for struct `P<i32>` in the current scope
error[E0107]: struct takes at most 2 generic arguments but 3 generic arguments were supplied
error[E0282]: type annotations needed for `Vec<_>`
```

## 动手实验

1. `cargo run -p lab --bin c10_generic_basics`：对照输出逐步骤读代码；然后按文件头的“试着改改”逐个破坏，记下错误码。
2. `cargo run -p lab --bin c10_const_generics`：把 `RingBuffer::<i32, 3>` 改成 `<i32, 0>`，亲眼看到 E0080；把矩阵乘法的形状改错，看到 E0308。
3. `cargo run -p lab --bin c10_phantom_sized`：删除 `PhantomData` 字段得到 E0392；给 `show_len` 去掉 `?Sized` 得到 E0277。
4. `cargo run --release -p lab --bin c10_monomorphization`：比较静态/动态分发耗时（`--release` 才有意义），并打印各类指针大小。
5. `cargo run -p lab --bin p04_plugin_inventory`：泛型 + trait 对象 + 生命周期的综合项目，从 `inventory.rs` 的 `Inventory<const CAP: usize>` 读起。

## 自测题

**1. `impl<T> Point<T>` 里两个 `T` 分别是什么角色？**

<details><summary>答案</summary>

前一个 `<T>` 是声明（引入类型参数 `T`），后一个 `Point<T>` 是使用。如果写成 `impl Point<f64>`（没有 `<T>`），则是只给 `f64` 版本写方法。

</details>

**2. 为什么 `fn largest<T>(list: &[T]) -> &T` 里不能直接用 `>`？**

<details><summary>答案</summary>

`T` 可以是任何类型，而不是所有类型都支持 `>`。Rust 不假设，必须写 `T: PartialOrd` 声明，否则 E0369。

</details>

**3. 泛型在运行期有开销吗？代价体现在哪？**

<details><summary>答案</summary>

没有运行期开销：编译器用单态化为每个具体类型生成专用代码。代价在编译期：编译变慢、二进制变大（代码膨胀）。

</details>

**4. 下面哪个 `Point` 能放 `Point { x: 5, y: 4.0 }`？`struct A<T> { x: T, y: T }` 还是 `struct B<T, U> { x: T, y: U }`？**

<details><summary>答案</summary>

`B`。`A` 的两个字段共用同一个 `T`，整数和浮点不是同一类型，会 E0308。

</details>

**5. `[i32; 3]` 和 `[i32; 4]` 是同一类型吗？常量泛型解决了什么历史问题？**

<details><summary>答案</summary>

不是，长度是类型的一部分。常量泛型之前，标准库只能为长度 0..=32 的数组逐个手写 trait 实现；现在 `impl<T, const N: usize> Trait for [T; N]` 一次覆盖所有长度。

</details>

**6. `PhantomData<T>` 占多少字节？为什么需要它？**

<details><summary>答案</summary>

0 字节。Rust 要求每个类型参数都必须“被使用”（否则 E0392），`PhantomData<T>` 让类型逻辑上与 `T` 相关（用于类型标签、typestate、声明借用关系或控制型变/`Send`）而不占内存。

</details>

**7. `T: ?Sized` 是什么意思？什么时候用？**

<details><summary>答案</summary>

泛型参数默认隐含 `T: Sized`；`?Sized` 取消这个要求，使 `T` 可以是 `str`、`[U]`、`dyn Trait` 等动态大小类型。只通过引用/指针使用 `T` 时应该加上它，让函数更通用。

</details>

**8. 什么时候选 `dyn Trait` 而不是泛型？**

<details><summary>答案</summary>

需要在同一个集合/字段里放多种具体类型（异构）、具体类型到运行期才知道（插件）、或想降低编译时间/二进制体积时。代价是 vtable 间接调用、无法内联、`&dyn` 是 16 字节胖指针。

</details>

**9. `"5".parse().unwrap()` 为什么编译不过？有几种修法？**

<details><summary>答案</summary>

`parse` 的目标类型 `F: FromStr` 无法推断（E0284）。修法：`"5".parse::<u8>()`（turbofish）或 `let n: u8 = "5".parse().unwrap();`（变量标注）。

</details>

**10. 为什么标准库的泛型函数经常在内部定义一个非泛型的 `inner` 函数？**

<details><summary>答案</summary>

泛型会为每个实参类型各生成一份机器码。把真正的工作放进非泛型 `inner`，只让很薄的泛型外壳被重复生成，减少代码膨胀和编译时间。

</details>

## 关键词索引

- `?Sized` → Sized 与 ?Sized
- `AsRef<T>` → 泛型的代价（内层非泛型函数技巧）
- `const N: usize`（常量泛型）→ 常量泛型
- `dyn Trait`（胖指针）→ 单态化
- DST（动态大小类型）→ Sized 与 ?Sized
- `From<T>` / `Into<T>` → `impl<T> From<T> for ...`
- `impl<T> Foo<T>` → 在方法定义中使用泛型
- `impl Trait`（参数位置）→ 泛型约束放哪
- monomorphization（单态化）→ 单态化
- `PhantomData<T>` → PhantomData
- `Self` → 泛型关联函数
- `Sized` → Sized 与 ?Sized
- turbofish `::<>` → turbofish
- typestate → PhantomData
- `where` → 泛型约束放哪
- 默认类型参数 `<T = Default>` → 默认类型参数
- 泛型枚举 `Option<T>`、`Result<T, E>` → 在枚举定义中使用泛型
- 特化（specialization，nightly）→ 没有“特化”

## 扩展阅读

- 官方：[10.1 Generic Data Types](https://doc.rust-lang.org/book/ch10-01-syntax.html)
- Rust Reference：[Generic parameters](https://doc.rust-lang.org/reference/items/generics.html)、[Type layout / DST](https://doc.rust-lang.org/reference/dynamically-sized-types.html)
- Rustonomicon：[PhantomData](https://doc.rust-lang.org/nomicon/phantom-data.html)、[Exotically Sized Types](https://doc.rust-lang.org/nomicon/exotic-sizes.html)
- Rust by Example：[Generics](https://doc.rust-lang.org/rust-by-example/generics.html)
- 社区：`arrayvec` / `heapless` / `smallvec`（常量泛型容器）、`nalgebra`（维度泛型）、`enum_dispatch`（用枚举替代 `dyn`）
- 下一篇：[ch10-traits.md](ch10-traits.md)
