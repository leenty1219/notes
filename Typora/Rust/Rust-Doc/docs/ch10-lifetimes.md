# 第 10 章（下）：生命周期 Lifetimes

> 对应官方：[10.3 Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)；延伸：[Reference: Lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html)、[Rustonomicon: Lifetimes](https://doc.rust-lang.org/nomicon/lifetimes.html)、[Subtyping and Variance](https://doc.rust-lang.org/nomicon/subtyping.html)、[Higher-Rank Trait Bounds](https://doc.rust-lang.org/nomicon/hrtb.html)
> 配套演示：
> - `cargo run -p lab --bin c10_lifetime_fn`（函数签名、longest、NLL、重借用）
> - `cargo run -p lab --bin c10_lifetime_struct`（结构体/枚举/impl/trait/迭代器里的生命周期）
> - `cargo run -p lab --bin c10_lifetime_elision`（三条省略规则逐条展开）
> - `cargo run -p lab --bin c10_lifetime_impl_trait_object`（`dyn Trait + 'a`、`T: 'a`、`T: 'static`、`'a: 'b`）
> - `cargo run -p lab --bin c10_lifetime_hrtb`（`for<'a>` 与闭包）
> - `cargo run -p lab --bin c10_lifetime_variance`（协变/逆变/不变）
> - `cargo run -p lab --bin c10_lifetime_static`（`'static`、`Box::leak`、`thread::spawn` vs `thread::scope`）
> - `cargo run -p lab --bin c10_lifetime_capture`（edition 2024 的 `impl Trait` 捕获规则、`use<..>`）
> - `cargo run -p lab --bin c10_lifetime_own_or_borrow`（clone / Rc / Cow / 索引，自引用结构的替代）
> - 综合项目：`cargo run -p lab --bin p04_plugin_inventory`
>
> 难度：进阶 → 高级 ｜ 阅读时间：约 120 分钟（先读“速记卡”，其余按需查阅）
>
> 上一篇：[trait](ch10-traits.md) ｜ 泛型：[ch10-generics.md](ch10-generics.md)

## 本章你会学到

- 生命周期到底是什么：**不是**“值活多久”的控制器，而是借用检查器用来验证“引用不会悬垂”的**标注**
- 生命周期标注的所有写法（函数、结构体、枚举、impl、trait、trait 对象、泛型约束、HRTB、`'_`、`'static`）
- 三条省略规则：什么时候可以不写，什么时候必须写
- 型变（协变/逆变/不变）的直觉，以及 `&mut T` 为什么对 `T` 不变
- `'static` 的两种含义、`thread::spawn` 为什么要 `move`、`thread::scope` 为什么不需要
- 2024 版的 `impl Trait` 捕获规则与 `use<..>`
- 自引用结构体为什么写不出来，以及替代方案
- 遇到编译错误怎么读、怎么修；什么时候该**放弃借用，改成拥有**

> 🧠 对比：Swift/ObjC 用 ARC（引用计数）管理对象寿命，悬垂引用靠运行期的 `weak`/`unowned` 避免（`unowned` 访问已释放对象会崩）；Java/Go/JS/Python 靠 GC；C/C++ 靠程序员自觉（`dangling pointer` 是 UB）。Rust 的做法是：**编译期证明**每个引用都不会比它指向的数据活得更久，零运行期代价。生命周期标注就是你给编译器的“证明提示”。

## 生命周期怎么写（速记卡）

> 这一节是“我忘了怎么写”的快速入口。每一行后面的小节有详细解释。

| 位置 | 写法 | 例子 |
|---|---|---|
| 函数 | 在函数名后声明，参数/返回值里使用 | `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str` |
| 多个生命周期 | 逗号分隔 | `fn f<'a, 'b>(x: &'a str, y: &'b str) -> &'a str` |
| 结构体 | 结构体名后声明，字段里使用 | `struct Excerpt<'a> { part: &'a str }` |
| 枚举 | 同结构体 | `enum Token<'a> { Word(&'a str), End }` |
| 泛型 + 生命周期 | 生命周期写在类型参数**前面** | `struct Holder<'a, T> { r: &'a T }` |
| `impl` 块 | `impl` 后声明，类型名后使用 | `impl<'a> Excerpt<'a> { .. }` |
| `impl` 块（不关心名字） | 匿名生命周期 `'_` | `impl Excerpt<'_> { .. }` / `impl fmt::Display for Excerpt<'_>` |
| 方法返回借用 `self` | 通常不用写（省略规则 3） | `fn part(&self) -> &str` |
| 方法返回借用**原数据**（比 `&self` 活得久） | 返回类型写 `'a` | `fn part(&self) -> &'a str` |
| trait 带生命周期 | `trait P<'a>`，实现时带上 | `impl<'a> P<'a> for KeyValue<'a>` |
| trait 对象 | `dyn Trait + 'a` | `Box<dyn Handler + 'a>` |
| trait 对象默认 | `Box<dyn T>` = `Box<dyn T + 'static>`；`&'a dyn T` = `&'a (dyn T + 'a)` | |
| 类型里的引用至少活 `'a` | `T: 'a` | `fn f<'a, T: 'a>(..)` |
| 类型不含短命借用 | `T: 'static` | `fn spawn<T: Send + 'static>(t: T)` |
| `'a` 至少和 `'b` 一样长 | `'a: 'b` 或 `where 'a: 'b` | `fn f<'a: 'b, 'b>(..)` |
| 对任意生命周期成立（HRTB） | `for<'a>` | `F: for<'a> Fn(&'a str) -> &'a str` |
| 匿名生命周期 | `'_` | `fn make(s: &str) -> Wrapper<'_>`、`impl Iterator<Item = &T> + '_` |
| 静态生命周期 | `'static` | `&'static str`（字符串字面量） |
| `impl Trait` 精确捕获 | `+ use<'a, T>` | `fn f<'a>(x: &'a str) -> impl Iterator<Item = char> + use<'a>` |
| GAT | `type Item<'a> where Self: 'a;` | 借出型迭代器 |

**记忆口诀**：

1. 生命周期名字**只是名字**：`'a` 不代表“某个具体时间”，它是“某个调用方选出的区间”的占位符。
2. 签名里 **相同的 `'a`** 表示“这几个引用至少都活过这个区间，返回值最多活这么久”。
3. 引用**不写**生命周期 ≠ 没有生命周期：大多数时候是省略规则在帮你补上。
4. 要 **返回引用** 就必须说明它借自哪个参数；说不清（只有 0 个或多个引用输入且无 `&self`）就要手写。
5. 标注不会延长任何数据的寿命，只是让编译器能**检查**你的描述与函数体是否一致。

> 🔍 想不起名字时：“`'a`”、“tick a”、“生命周期参数”、“lifetime specifier”、“`expected named lifetime parameter`”、“`'_`”、“`'static`”、“HRTB / `for<'a>`”、“outlives / `'a: 'b`”、“省略 elision”、“型变 variance”、“NLL（non-lexical lifetimes）”。
>
> 💡 小知识：循环标签 `'outer: loop { break 'outer; }` 的写法和生命周期一样都带单引号，但**它们是两个不同的命名空间**，没有关系。

## 用生命周期验证引用（Validating References with Lifetimes）

引用本质上是**指针**。指针危险在于：指向的数据已经被释放，指针还在 —— **悬垂引用（dangling reference）**。

### 防止悬垂引用（Preventing Dangling References）

```rust,compile_fail,E0597
fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("r: {r}");
}
```

真实报错：

```text
error[E0597]: `x` does not live long enough
  |         let x = 5;
  |             - binding `x` declared here
  |         r = &x;
  |             ^^ borrowed value does not live long enough
  |     }
  |     - `x` dropped here while still borrowed
  |     println!("r: {r}");
  |                  --- borrow later used here
```

内层作用域结束时 `x` 被释放，而 `r` 在外面还要用。编译器拒绝了。**这是借用检查器（borrow checker）最原始的职责。**

### 借用检查器（The Borrow Checker）

它对比“被借用数据的寿命”和“引用的使用范围”。官方书用 `'a`/`'b` 画图：

```text
fn main() {
    let r;                // ---------+-- 'a
                          //          |
    {                     //          |
        let x = 5;        // -+-- 'b  |
        r = &x;           //  |       |
    }                     // -+       |
                          //          |
    println!("r: {r}");   //          |
}                         // ---------+
```

`r` 的区间 `'a` 比 `x` 的区间 `'b` 长，而 `r` 要引用 `x`——要求“被引用者活得至少和引用一样久”，这里不成立，所以拒绝。修好的版本只要让 `x` 活得够久：

```rust
fn main() {
    let x = 5;
    let r = &x;
    println!("r: {r}");
}
```

> 💡 小知识：现在的借用检查器叫 **NLL**（Non-Lexical Lifetimes，2018 版引入，2021 起所有版本默认）。一个借用“活到哪”**不是看作用域括号，而是看最后一次使用**。所以上面第一个例子里，如果去掉 `println!` 对 `r` 的使用，它就能通过。下面有专门的小节。

## 函数中的泛型生命周期（Generic Lifetimes in Functions）

经典例子：返回两个字符串切片中较长的那个。

```rust,compile_fail,E0106
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
}
```

```text
error[E0106]: missing lifetime specifier
  | fn longest(x: &str, y: &str) -> &str {
  |               ----     ----     ^ expected named lifetime parameter
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `x` or `y`
help: consider introducing a named lifetime parameter
  | fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
```

编译器的难处：函数体里 `if` 的两个分支分别返回 `x` 或 `y`，**调用时才知道会是哪一个**，所以它没法推断返回值借自谁。要你来说明。

### 生命周期标注语法（Lifetime Annotation Syntax）

- 以单引号开头，**全小写**、通常很短：`'a`、`'b`、`'input`。
- 放在 `&` 之后，跟一个空格：`&'a i32`、`&'a mut i32`。
- 在尖括号里和泛型参数一样**声明**：`fn f<'a>(…)`。
- 标注**不改变**任何引用活多久；只描述多个引用之间的关系。

```text
&i32        // 一个引用
&'a i32     // 带显式生命周期的引用
&'a mut i32 // 带显式生命周期的可变引用
```

### 函数签名中的生命周期标注（Lifetime Annotations in Function Signatures）

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let string1 = String::from("long string is long");
    let string2 = String::from("xyz");
    let result = longest(string1.as_str(), string2.as_str());
    println!("The longest string is {result}");
}
```

这个签名的含义：“存在某个生命周期 `'a`；`x` 和 `y` 都**至少**活这么久；返回值**最多**活这么久。”实际上 `'a` 会被推断为 `x` 和 `y` 生命周期的**交集（较短者）**。

用不同的作用域验证：

```rust,compile_fail,E0597
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let string1 = String::from("long string is long");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest(string1.as_str(), string2.as_str());
    }
    println!("The longest string is {result}");
}
```

```text
error[E0597]: `string2` does not live long enough
  |         result = longest(string1.as_str(), string2.as_str());
  |                                            ^^^^^^^ borrowed value does not live long enough
  |     }
  |     - `string2` dropped here while still borrowed
  |     println!("The longest string is {result}");
  |                                     ------ borrow later used here
```

`result` 的有效期被限制为 `string1`、`string2` 中较短的（`string2`），而 `println!` 在 `string2` 释放之后才用。把 `println!` 挪进内层 `{}` 就通过了（`c10_lifetime_fn` 步骤 2）。

### 从生命周期的角度思考（Thinking in Terms of Lifetimes）

**标注该怎么写，取决于函数“实际做了什么”**。若函数只返回 `x`，`y` 就不必和返回值扯上关系：

```rust
fn first<'a>(x: &'a str, _y: &str) -> &'a str {
    x
}

fn main() {
    let outer = String::from("hello world");
    let w;
    {
        let short_lived = String::from("tmp");
        w = first(&outer, &short_lived); // 返回值只借自 outer
    }
    println!("{w}"); // OK：不依赖 short_lived
}
```

**“一个生命周期够不够”**：

- 返回值可能来自**多个**参数 → 它们必须共用同一个 `'a`（如 `longest`）。
- 返回值只来自**一个**参数 → 只给那一个和返回值标同一个 `'a`；其他参数不必标（省略规则会给它们各自独立的生命周期）。
- 返回值根本不借用任何参数 → 返回拥有所有权的值（`String`）。

函数里**不能返回指向局部变量的引用**：

```rust,compile_fail,E0515
fn dangle() -> &'static String {
    let s = String::from("hello");
    &s
}

fn main() {
    dangle();
}
```

```text
error[E0515]: cannot return reference to local variable `s`
  | &s
  | ^^ returns a reference to data owned by the current function
```

这类错误往往靠**改返回类型为所有权**解决：`fn no_dangle() -> String { String::from("hello") }`。如果你发现自己在为“怎么返回一个临时对象的引用”苦恼，答案几乎总是：返回拥有所有权的值。

另一类相关错误：返回的“值”里含有对局部变量的引用：

```rust,compile_fail,E0515
struct Cfg<'a> {
    name: &'a str,
}

fn load(s: &str) -> Cfg<'_> {
    let t = String::from(s);
    Cfg { name: &t }
}
```

```text
error[E0515]: cannot return value referencing local variable `t`
  | Cfg { name: &t }
  | ^^^^^^^^^^^^--^^
  | |           |
  | |           `t` is borrowed here
  | returns a value referencing data owned by the current function
```

### 一个生命周期够吗？多个生命周期什么时候需要

```rust
// 返回值只可能借自 x；y 另有来源，用独立的生命周期
fn first_word_of_first<'a, 'b>(x: &'a str, _y: &'b str) -> &'a str {
    x.split_whitespace().next().unwrap_or("")
}

fn main() {
    let a = String::from("hello world");
    let r;
    {
        let b = String::from("tmp");
        r = first_word_of_first(&a, &b);
    }
    println!("{r}");
}
```

何时需要 ≥ 2 个具名生命周期？**当返回值只依赖其中一部分输入，而且调用者需要“其他输入可以比返回值短命”**。若你只有一个 `'a` 用于所有输入，编译器会保守地认为返回值依赖全部，调用者就无法让其中某个输入更短命。大多数情况**一个 `'a` 就够了**，不要提前设计复杂。

## 结构体定义中的生命周期标注（Lifetime Annotations in Struct Definitions）

结构体里可以存引用，**必须**为每个引用字段标注生命周期：

```rust
struct ImportantExcerpt<'a> {
    part: &'a str,
}

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().unwrap();
    let i = ImportantExcerpt { part: first_sentence };
    println!("{}", i.part);
}
```

含义：`ImportantExcerpt` 的实例**不能比它的 `part` 引用的数据活得更久**。`i` 活着时 `novel` 必须活着。

忘记写会得到：

```rust,compile_fail,E0106
struct Excerpt {
    part: &str,
}
```

```text
error[E0106]: missing lifetime specifier
  | part: &str,
  |       ^ expected named lifetime parameter
help: consider introducing a named lifetime parameter
  | struct Excerpt<'a> {
  |               ++++
  |     part: &'a str,
```

声明了却没用：

```rust,compile_fail,E0392
struct W<'a> {
    x: i32,
}
```

```text
error[E0392]: lifetime parameter `'a` is never used
```

没有声明就使用：

```rust,compile_fail,E0261
struct S {
    r: &'a str,
}
```

```text
error[E0261]: use of undeclared lifetime name `'a`
```

### 枚举里的生命周期

```rust
#[derive(Debug)]
enum Token<'a> {
    Word(&'a str),
    Number(i64),
    End,
}

fn main() {
    let src = String::from("add 12 apples");
    let toks: Vec<Token> = src
        .split_whitespace()
        .map(|w| w.parse().map(Token::Number).unwrap_or(Token::Word(w)))
        .chain([Token::End])
        .collect();
    println!("{toks:?}");
}
```

### 同一个结构体里有多个生命周期

引用来自**不同来源**、而且各自可能独立结束时，用多个生命周期（`c10_lifetime_struct` 步骤 5）：

```rust
struct Pair<'a, 'b> {
    left: &'a str,
    right: &'b str,
}

impl<'a, 'b> Pair<'a, 'b> {
    fn left(&self) -> &'a str {
        self.left // 返回 'a：与 right 无关
    }
}

fn main() {
    let a = String::from("A");
    let left;
    {
        let b = String::from("B");
        let p = Pair { left: &a, right: &b };
        left = p.left();
        println!("{}", p.right);
    }
    println!("{left}"); // OK：left 只依赖 a
}
```

> 🛠️ 社区实践：结构体里存引用只在**“短命的视图/解析器/迭代器/借用上下文”**中合理（如 `struct Parser<'a> { input: &'a str }`、`std::slice::Iter<'a, T>`、`regex::Captures<'h>`）。**长命的数据结构（配置、领域模型、缓存、要进 `HashMap` 的值）请存拥有的类型（`String`/`Vec`/`Arc`）**——结构体上带 `<'a>` 会像病毒一样传染到所有使用它的函数和类型。

## 生命周期省略（Lifetime Elision）

早期 Rust 每个引用都必须手写生命周期。后来发现有些模式出现得太多太规律，于是把它们编进编译器：**省略规则（elision rules）**。注意这只是**一套补全规则**，**不是类型推断**：编译器按固定规则补，补不出来就报 E0106。

三条规则（只对 `fn` 签名/`impl` 方法有效）：

1. **每个**被省略生命周期的**输入引用**，得到各自**独立**的生命周期参数。
2. 如果输入里**恰好只有一个**生命周期（不管省不省略），它被赋给**所有**输出生命周期。
3. 如果输入里有 `&self` 或 `&mut self`（是方法），`self` 的生命周期赋给**所有**输出生命周期。

逐条展开（`c10_lifetime_elision` 里每个都可运行）：

| 你写的 | 编译器展开为 | 用到的规则 |
|---|---|---|
| `fn first_word(s: &str) -> &str` | `fn first_word<'a>(s: &'a str) -> &'a str` | 1 + 2 |
| `fn print_two(a: &str, b: &str)` | `fn print_two<'a, 'b>(a: &'a str, b: &'b str)` | 1（无输出，所以不需要 2/3） |
| `fn longest(x: &str, y: &str) -> &str` | **❌ E0106**（2 个输入、非方法） | 1 后规则 2、3 都不适用 |
| `fn part(&self) -> &str` | `fn part<'s>(&'s self) -> &'s str` | 1 + 3 |
| `fn f(&self, other: &str) -> &str` | `fn f<'s, 'o>(&'s self, other: &'o str) -> &'s str` | 1 + 3（输出绑定 self，不是 other！） |
| `fn make(s: &str) -> Wrapper<'_>` | `fn make<'a>(s: &'a str) -> Wrapper<'a>` | 1 + 2 |
| `fn f() -> &str` | **❌ E0106**（没有输入可借） | 无 |

```rust
// 规则 1+2
fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or("")
}

// 规则 3：输出绑定到 self，other 与输出无关
struct Holder {
    name: String,
}
impl Holder {
    fn label(&self, _other: &str) -> &str {
        &self.name
    }
}

fn main() {
    println!("{}", first_word("hello world"));
    println!("{}", Holder { name: "h".into() }.label("x"));
}
```

> ⚠️ 坑：规则 3 会让你以为“返回值能借自 `other`”。**不能**。如果函数体里返回了 `other`，编译器报 `lifetime may not live long enough`（实测）：
>
> ```text
> error: lifetime may not live long enough
>   | fn get_or<'a>(&self, o: &'a str) -> &str { if .. { o } else { &self.n } }
>   |            --  - let's call the lifetime of this reference `'1`
>   |            |
>   |            lifetime `'a` defined here
>   |       method was supposed to return data with lifetime `'1` but it is returning data with lifetime `'a`
> help: consider reusing a named lifetime parameter and update trait if needed
>   | fn get_or<'a>(&self, o: &'a str) -> &'a str
> ```
>
> 修法：让 `self` 和 `other` 共享同一个 `'a`：`fn get_or<'a>(&'a self, other: &'a str) -> &'a str`。

编译器怎么证明“省略写法”和“显式写法”**完全等价**？把两个函数赋给同一种函数指针类型：

```rust
fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or("")
}
fn first_word_explicit<'a>(s: &'a str) -> &'a str {
    s.split(' ').next().unwrap_or("")
}

fn main() {
    let f1: for<'a> fn(&'a str) -> &'a str = first_word;
    let f2: for<'a> fn(&'a str) -> &'a str = first_word_explicit;
    assert_eq!(f1("x y"), "x");
    assert_eq!(f2("p q"), "p");
}
```

### 省略规则在其他位置

- **`impl` 头里**：`impl fmt::Display for Excerpt<'_>`（规则：`'_` = “这里有个生命周期但我不想起名”）。省略写法 `impl Foo for Excerpt`（不写 `<'_>`）在 2018+ 是可以的，但有 lint `elided_lifetimes_in_paths`（默认 allow）；推荐写 `<'_>` 让读者一眼看出内部有借用。
- **`type` 别名/`struct` 字段/`const`/`static`**：**不适用 fn 的三条规则**。`static` 和 `const` 里的引用默认 `'static`：`const GREETING: &str = "你好";` 等价于 `&'static str`。
- **trait 对象**：有自己的默认规则（见下面“trait 对象的生命周期”）。
- **`Fn(&str) -> &str`**：括号语法里同样适用三条规则（输入输出各自展开），且展开为 **HRTB**：`for<'a> Fn(&'a str) -> &'a str`。
- **associated type 里的引用不能省略**：`type Item = &str;` 在 `impl Iterator` 里报错（见下节“自定义迭代器”）。

## 方法定义中的生命周期标注（Lifetime Annotations in Method Definitions）

```rust
struct ImportantExcerpt<'a> {
    part: &'a str,
}

// impl 后声明 <'a>，类型名后使用 ImportantExcerpt<'a>
impl<'a> ImportantExcerpt<'a> {
    // 没有引用返回值：不需要标注。self 的类型 ImportantExcerpt<'a> 里的 'a 不用重复写
    fn level(&self) -> i32 {
        3
    }

    // 规则 3：返回值借自 &self
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention please: {announcement}");
        self.part
    }

    // 显式写 'a：返回值可以比 &self 活得久（和原始数据一样久）
    fn part_long(&self) -> &'a str {
        self.part
    }
}

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let long_lived: &str;
    {
        let tmp = ImportantExcerpt { part: &novel[..4] };
        assert_eq!(tmp.level(), 3);
        assert_eq!(tmp.announce_and_return_part("hi"), "Call");
        long_lived = tmp.part_long(); // 借自 novel，而不是 tmp
    } // tmp 没了
    println!("{long_lived}"); // 仍然有效
}
```

`part_long` 返回 `&'a str`，所以 `tmp` 释放后结果依然有效。若它返回 `&self.part`（省略规则 3，借自 `&self`），那 `long_lived` 就会因 `tmp` 释放报 E0597。**这是“方法返回借用时，到底绑到 `self` 还是绑到原数据”的关键区别。**

> 💡 小知识：`impl<'a> Foo<'a>` 里**不要再**写 `fn f(&'a self)`。那会要求 `&self` 的借用活得和整个结构体内部数据一样久，常常把对象“永远借死”（之后任何可变使用都 E0499/E0502）。**除非你确实需要，不要给 `&self` 标 `'a`**。

### 带生命周期的 trait 与自定义迭代器

```rust
// 带生命周期参数的 trait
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
        Some(KeyValue { key: key.trim(), value: value.trim() })
    }
}

// 迭代器：元素借自源字符串，而不是借自迭代器
struct Words<'a> {
    rest: &'a str,
}

impl<'a> Iterator for Words<'a> {
    type Item = &'a str; // 必须写出 'a
    fn next(&mut self) -> Option<&'a str> {
        let s = self.rest.trim_start();
        if s.is_empty() {
            return None;
        }
        let end = s.find(char::is_whitespace).unwrap_or(s.len());
        let (w, rest) = s.split_at(end);
        self.rest = rest;
        Some(w)
    }
}

fn main() {
    let kv = KeyValue::parse("name = Ferris").unwrap();
    println!("{kv:?}");
    let ws: Vec<&str> = Words { rest: " a bc  d " }.collect();
    assert_eq!(ws, ["a", "bc", "d"]);
}
```

为什么 `Iterator::Item` 不能借自 `&mut self`？因为 `next(&mut self) -> Option<Self::Item>` 里 `Item` 是一个固定的类型，不依赖这次 `&mut self` 的生命周期。写成 `type Item = &str;` 会得到：

```text
error: associated type `Iterator::Item` is declared without lifetime parameters, so using a borrowed type for them requires that lifetime to come from the implemented type
note: you can't create an `Iterator` that borrows each `Item` from itself, but you can instead create a new type that borrows your existing type and implement `Iterator` for that new type
```

想要“每次借自迭代器自己”的需求，用 **GAT 借出型迭代器**（见 [ch10-traits.md](ch10-traits.md)）。

## 静态生命周期（The Static Lifetime）

`'static` 表示**整个程序运行期间**都有效。所有字符串字面量都是 `&'static str`（数据存放在可执行文件的只读段里）：

```rust
fn main() {
    let s: &'static str = "I have a static lifetime.";
    println!("{s}");
}
```

两种容易混淆的含义：

| 写法 | 含义 | 例子 |
|---|---|---|
| `&'static T` | 一个**引用**，指向永不释放的数据 | `"literal"`、`static` 项的引用、`Box::leak` 的结果 |
| `T: 'static` | 类型 **`T` 内部不含任何短命借用**（可以是拥有数据的类型，如 `String`、`Vec<i32>`、`Box<dyn Fn()>`） | `thread::spawn` 的闭包、`Box<dyn Any>` |

**`T: 'static` 不等于“T 要活到程序结束”**。`String::from("x")` 满足 `'static`，但它在作用域结束时照样被释放：约束说的是“你没有借用别人的短命数据，所以随便你活多久都是安全的”。

```rust
fn is_static<T: 'static>(_: &T) {}

fn main() {
    is_static(&String::from("owned")); // String：不含借用 ✓
    is_static(&"lit"); // &'static str ✓
    let v: Vec<Box<dyn Fn()>> = vec![];
    is_static(&v); // Box<dyn Fn()> 默认 + 'static ✓
}
```

含短命借用的类型不满足：

```rust,compile_fail,E0597
fn is_static<T: 'static>(_: &T) {}

fn main() {
    let local = String::from("x");
    let r = &local;
    is_static(&r); // r: &'短 String
}
```

```text
error[E0597]: `local` does not live long enough
  | is_static(&r);
  |           ^^ argument requires that `local` is borrowed for `'static`
```

> ⚠️ 坑：看到 `borrowed value does not live long enough ... requires that ... is borrowed for 'static`，不要想着“怎么让它 `'static`”（那通常是 `Box::leak` 之类的歪路）。先问：**这个 API 为什么要 `'static`？** 十有八九是 `thread::spawn`/`tokio::spawn`/`Box<dyn Trait>` 默认约束。要么 `move`（拿走所有权）要么 `clone`，要么改用 `thread::scope`。

> 💡 小知识：错误信息建议你“用 `'static`”时要警惕。编译器的建议只是“让这个错误消失”的最短路径，不一定是对的设计。

### `'static` 的来源

1. **字面量**：`"abc"`、`b"abc"`、数字常量。
2. **`const`/`static` 项**：`static BANNER: &str = "...";`
3. **`Box::leak`**：运行期把堆内存“泄漏”成 `&'static mut T`，永不释放。适合进程生命周期的全局配置。**不要在循环里调用**。
4. **惰性全局**：`OnceLock`、`LazyLock`（标准库）、`once_cell`（旧）、`lazy_static`（旧）。

```rust
use std::sync::OnceLock;

fn leak_config(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn global_name() -> &'static String {
    static NAME: OnceLock<String> = OnceLock::new();
    NAME.get_or_init(|| "全局名字".to_string())
}

fn main() {
    let cfg: &'static str = leak_config(format!("配置 {}", 42));
    assert_eq!(cfg, "配置 42");
    assert!(std::ptr::eq(global_name(), global_name()));
}
```

> 🛠️ 社区实践：命令行程序里把 `Args`/`Config` `Box::leak` 成 `&'static` 是常见且被接受的做法（程序只运行一次，进程退出时系统回收），可以省掉到处传生命周期。库代码不要这么做。
>
> 🧠 对比：`'static` ≈ C 的静态存储期/字符串字面量；Swift 里全局 `let`；Java 的 `static final`。

### `thread::spawn` 为什么要 `'static`，`thread::scope` 为什么不要

`thread::spawn` 的签名是 `F: FnOnce() -> T + Send + 'static`：新线程可能比当前函数活得久，所以闭包不能借用局部变量。

```rust,compile_fail,E0373
fn main() {
    let v = vec![1, 2, 3];
    let h = std::thread::spawn(|| println!("{v:?}"));
    h.join().unwrap();
}
```

```text
error[E0373]: closure may outlive the current function, but it borrows `v`, which is owned by the current function
  | let h = thread::spawn(|| println!("{v:?}"));
  |                       ^^            - `v` is borrowed here
  |                       |
  |                       may outlive borrowed value `v`
note: function requires argument type to outlive `'static`
help: to force the closure to take ownership of `v` (and any other referenced variables), use the `move` keyword
  | thread::spawn(move || println!("{v:?}"))
```

两种解法：`move` 把所有权交给线程；或用 **`thread::scope`**（Rust 1.63+）：作用域结束前所有线程会被自动 `join`，所以允许借用局部变量：

```rust
use std::thread;

fn main() {
    let mut numbers = vec![10, 20, 30];
    let text = String::from("共享只读");
    thread::scope(|s| {
        s.spawn(|| println!("A: {text}, len={}", numbers.len()));
        s.spawn(|| println!("B: {text}"));
    }); // 隐式 join
    thread::scope(|s| {
        s.spawn(|| numbers.push(40)); // 独占借用
    });
    assert_eq!(numbers, [10, 20, 30, 40]);
}
```

函数参数里的引用也会遇到：

```rust,compile_fail,E0521
fn f(s: &str) {
    std::thread::spawn(move || println!("{s}"));
}
```

```text
error[E0521]: borrowed data escapes outside of function
  | `s` is a reference that is only valid in the function body
  | argument requires that `'1` must outlive `'static`
```

修法：`let s = s.to_owned(); thread::spawn(move || ..)`，或 `thread::scope`。

## 泛型类型参数、trait bound 与生命周期一起用（Generic Type Parameters, Trait Bounds, and Lifetimes Together）

```rust
use std::fmt::Display;

// 生命周期参数和泛型参数写在同一个尖括号里，生命周期在前
fn longest_with_an_announcement<'a, T>(x: &'a str, y: &'a str, ann: T) -> &'a str
where
    T: Display,
{
    println!("Announcement! {ann}");
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let r = longest_with_an_announcement("abcd", "xyz", "hello");
    assert_eq!(r, "abcd");
}
```

`ann: T` 与返回值无关，所以不需要生命周期；`T` 只是个“能打印”的任意类型。

## 书里没讲：生命周期的全部其他形态

### 约束：`T: 'a`、`'a: 'b`

**`T: 'a`**：类型 `T` 里如果含引用，这些引用至少活 `'a`。

```rust
struct Holder<'a, T: 'a> {
    value: &'a T,
}

fn main() {
    let n = 5;
    let h = Holder { value: &n };
    println!("{}", h.value);
}
```

自 Rust 1.31（RFC 2093 “outlives requirements inference”）起，结构体里 **`&'a T` 蕴含 `T: 'a` 会自动推断**，所以上面的 `T: 'a` 可以省略不写（实测不写也能编译）。老代码/文档里你会见到它。

什么时候**仍需要**手写？编译器**不会自动推断**的场景：函数/impl 里装进 `dyn Trait + 'a`、或存放需要 `T: 'a` 才能成立的 trait 对象时：

```rust,compile_fail,E0309
use std::fmt::Debug;

fn f<'a, T: Debug>(t: T) -> Box<dyn Debug + 'a> {
    Box::new(t)
}
```

```text
error[E0309]: the parameter type `T` may not live long enough
  |      the parameter type `T` must be valid for the lifetime `'a` as defined here...
  | fn f<'a, T: Debug>(t: T) -> Box<dyn Debug + 'a> { Box::new(t) }
  |                                                   ^^^^^^^^^^^ ...so that the type `T` will meet its required lifetime bounds
help: consider adding an explicit lifetime bound
  | fn f<'a, T: Debug + 'a>(t: T) -> Box<dyn Debug + 'a> { Box::new(t) }
```

对应 `'static` 版本是 **E0310**：

```rust,compile_fail,E0310
use std::fmt::Debug;

fn boxit<T: Debug>(t: T) -> Box<dyn Debug> {
    Box::new(t)
}
```

```text
error[E0310]: the parameter type `T` may not live long enough
help: consider adding an explicit lifetime bound
  | fn boxit<T: Debug + 'static>(t: T) -> Box<dyn Debug> {
```

```rust,compile_fail,E0310
struct Foo<T> {
    foo: &'static T,
}
```

```text
error[E0310]: the parameter type `T` may not live long enough
  |  the parameter type `T` must be valid for the static lifetime...
help: consider adding an explicit lifetime bound
  | struct Foo<T: 'static> {
```

> 🔍 想不起名字时：“E0309 = `T: 'a` 没写；E0310 = `T: 'static` 没写”。看到 *the parameter type `T` may not live long enough*，照编译器的 `help:` 加上那个 bound 通常就对了。

**`'a: 'b`**（读作“`'a` outlives `'b`”，`'a` 至少和 `'b` 一样长）：

```rust
fn longer_than<'a, 'b>(a: &'a str, b: &'b str) -> &'b str
where
    'a: 'b,
{
    if a.len() > b.len() { a } else { b }
}

// 等价的内联写法
fn store<'long: 'short, 'short>(sink: &mut Vec<&'short str>, s: &'long str) {
    sink.push(s);
}

fn main() {
    let outer = String::from("outer-string");
    {
        let inner = String::from("in");
        assert_eq!(longer_than(&outer, &inner), "outer-string");
    }
    let mut sink: Vec<&str> = Vec::new();
    store(&mut sink, &outer);
    assert_eq!(sink.len(), 1);
}
```

不写 `'a: 'b` 会得到（实测）：

```rust,compile_fail
fn f<'a, 'b>(x: &'a str, y: &'b str) -> &'a str {
    y
}
```

```text
error: lifetime may not live long enough
  | fn f<'a, 'b>(x: &'a str, y: &'b str) -> &'a str { y }
  |      --  -- lifetime `'b` defined here  ^ function was supposed to return data with lifetime `'a` but it is returning data with lifetime `'b`
  |      lifetime `'a` defined here
  = help: consider adding the following bound: `'b: 'a`
```

### E0621：“explicit lifetime required in the type of …”

```rust,compile_fail,E0621
fn f<'a>(x: &'a i32, y: &i32) -> &'a i32 {
    if x > y { x } else { y }
}
```

```text
error[E0621]: explicit lifetime required in the type of `y`
  | if x > y { x } else { y }
  |                       ^ lifetime `'a` required
help: add explicit lifetime `'a` to the type of `y`
  | fn f<'a>(x: &'a i32, y: &'a i32) -> &'a i32
```

意思：返回值要求 `'a`，而 `y` 没有标注。照提示给 `y` 也加 `'a` 即可。

### trait 对象的生命周期（`dyn Trait + 'a`）

`dyn Trait` 里装的具体类型可能含借用，所以 `dyn Trait` 也有生命周期约束。**默认规则**（RFC 599/1156）：

| 位置 | 默认 |
|---|---|
| `Box<dyn Trait>` | `Box<dyn Trait + 'static>` |
| `&'a dyn Trait` | `&'a (dyn Trait + 'a)` |
| `&'a mut dyn Trait` | `&'a mut (dyn Trait + 'a)` |
| `Rc<dyn Trait>` / `Arc<dyn Trait>` | `+ 'static` |
| `struct S<'a> { x: Box<dyn Trait + 'a> }` | 要手写 `+ 'a` |
| trait 自己有 `trait T: 'a` | 默认取 `'a` |

```rust
trait Handler {
    fn handle(&self, msg: &str) -> String;
}

struct Prefix<'a>(&'a str); // 借用外部字符串

impl Handler for Prefix<'_> {
    fn handle(&self, msg: &str) -> String {
        format!("{}{}", self.0, msg)
    }
}

// Box<dyn Handler> 默认 + 'static：里面不能有短命借用
fn make_static() -> Box<dyn Handler> {
    struct Plain;
    impl Handler for Plain {
        fn handle(&self, m: &str) -> String {
            m.to_uppercase()
        }
    }
    Box::new(Plain)
}

// 想装带借用的实现者，要显式写 + 'a
fn make_borrowing<'a>(p: &'a str) -> Box<dyn Handler + 'a> {
    Box::new(Prefix(p))
}

// 结构体里的 Box<dyn Fn + 'a>：回调可以借用局部变量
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

fn main() {
    assert_eq!(make_static().handle("abc"), "ABC");
    let prefix = String::from("[log] ");
    let bh = make_borrowing(&prefix);
    assert_eq!(bh.handle("启动"), "[log] 启动");
    drop(bh); // 必须先丢掉 bh，才能丢掉 prefix
    drop(prefix);

    let tag = String::from("⚡");
    let counter = std::cell::Cell::new(0);
    let logger = Logger::new(|m| {
        counter.set(counter.get() + 1);
        println!("{tag} {m}");
    });
    logger.log("一");
    logger.log("二");
    drop(logger);
    assert_eq!(counter.get(), 2);
}
```

不写 `+ 'a`、却往 `Box<dyn Fn>` 里放借用的闭包时：

```rust,compile_fail,E0597
struct Logger {
    sink: Box<dyn Fn(&str)>, // 默认 + 'static
}

fn main() {
    let tag = String::from("x");
    let l = Logger { sink: Box::new(|m| println!("{tag}{m}")) };
    (l.sink)("a");
}
```

```text
error[E0597]: `tag` does not live long enough
  | coercion requires that `tag` is borrowed for `'static`
  = note: due to object lifetime defaults, `Box<dyn for<'a> Fn(&'a str)>` actually means `Box<(dyn for<'a> Fn(&'a str) + 'static)>`
```

> 💡 小知识：编译器的这条 note（*due to object lifetime defaults*）直接告诉你该往哪儿加 `+ 'a`。

### 泛型函数里“传进来的 `impl Trait` 参数要 `'a`”

```rust
trait Plugin {
    fn name(&self) -> &str;
}

struct Registry<'a> {
    plugins: Vec<Box<dyn Plugin + 'a>>,
}

impl<'a> Registry<'a> {
    // P: Plugin + 'a —— 否则编译器无法保证装进 Box<dyn Plugin + 'a> 是安全的
    fn register<P: Plugin + 'a>(&mut self, p: P) {
        self.plugins.push(Box::new(p));
    }
}

struct Named<'n>(&'n str);
impl Plugin for Named<'_> {
    fn name(&self) -> &str {
        self.0
    }
}

fn main() {
    let name = String::from("p1");
    let mut r = Registry { plugins: vec![] };
    r.register(Named(&name));
    assert_eq!(r.plugins[0].name(), "p1");
}
```

`p04_plugin_inventory` 的 `plugin.rs` 里 `Registry<'a>` 就是这么写的：插件可以借用外部日志 `&'a RefCell<Vec<String>>`。

### 匿名生命周期 `'_`

`'_` = “这里有一个生命周期，但我不想（或不需要）起名”。常见位置：

```rust
use std::fmt;

struct Wrapper<'a>(&'a str);

// impl 头：不用声明 <'a>
impl fmt::Display for Wrapper<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "「{}」", self.0)
    }
}

// 返回类型：提醒读者“这里面借用了参数”
fn make(s: &str) -> Wrapper<'_> {
    Wrapper(s)
}

// impl Trait + '_：返回的迭代器借用了 self
struct Bag {
    items: Vec<String>,
}
impl Bag {
    fn long_items(&self, min: usize) -> impl Iterator<Item = &String> + '_ {
        self.items.iter().filter(move |s| s.len() >= min)
    }
}

// 在 &'_ str 里和 &str 等价，只是更显式
fn len_of(s: &'_ str) -> usize {
    s.len()
}

fn main() {
    println!("{}", make("hi"));
    let bag = Bag { items: vec!["a".into(), "abcd".into()] };
    assert_eq!(bag.long_items(2).count(), 1);
    assert_eq!(len_of("abc"), 3);
}
```

### 高阶 trait 约束（HRTB）`for<'a>`

```text
F: for<'a> Fn(&'a str) -> &'a str
```

读作：“对于**任意**生命周期 `'a`，`F` 都能接受 `&'a str` 并返回 `&'a str`”。与 `fn apply<'a, F: Fn(&'a str) -> &'a str>`（`'a` 由调用者**固定**成一个）不同：HRTB 让函数**内部**可以对不同生命周期的局部变量多次调用 `f`。

```rust
// 与 `F: Fn(&str) -> &str` 完全等价：括号语法里的省略规则会自动展开成 HRTB
fn apply_both<F>(f: F) -> (usize, usize)
where
    F: for<'x> Fn(&'x str) -> &'x str,
{
    let a = String::from("hello world");
    let r1 = f(&a).len();
    let r2 = {
        let b = String::from("short");
        f(&b).len() // 另一个生命周期
    };
    (r1, r2)
}

fn trim_it(s: &str) -> &str {
    s.trim()
}

fn main() {
    assert_eq!(apply_both(trim_it), (11, 5));
    assert_eq!(apply_both(|s| &s[1..]), (10, 4));
}
```

如果你写成“固定的 `'a`”会怎样（实测 E0597）：

```rust,compile_fail,E0597
fn apply<'a, F: Fn(&'a str) -> &'a str>(f: F) {
    let a = String::from("x");
    f(&a);
}
```

```text
error[E0597]: `a` does not live long enough
```

HRTB 常见出现位置：

```rust
type Stage = Box<dyn for<'a> Fn(&'a str) -> &'a str>; // 存放“借入借出”的闭包

struct Pipeline {
    stages: Vec<Stage>,
}

impl Pipeline {
    fn run<'s>(&self, input: &'s str) -> &'s str {
        self.stages.iter().fold(input, |acc, f| f(acc))
    }
}

// 函数指针类型也能带 for
fn call_ptr(f: for<'a> fn(&'a str) -> &'a str, s: &str) -> usize {
    f(s).len()
}

// 约束“对任意 'a，P 都实现 Parser<'a>”
trait Parser<'a> {
    type Out;
    fn parse(&self, s: &'a str) -> Self::Out;
}
struct FirstWord;
impl<'a> Parser<'a> for FirstWord {
    type Out = &'a str;
    fn parse(&self, s: &'a str) -> &'a str {
        s.split_whitespace().next().unwrap_or("")
    }
}
fn parse_two<P>(p: &P) -> (usize, usize)
where
    P: for<'a> Parser<'a>,
    for<'a> <P as Parser<'a>>::Out: AsRef<str>,
{
    let a = String::from("one two");
    let n1 = p.parse(&a).as_ref().len();
    let n2 = {
        let b = String::from("three four");
        p.parse(&b).as_ref().len()
    };
    (n1, n2)
}

fn main() {
    let p = Pipeline {
        stages: vec![Box::new(|s| s.trim()), Box::new(|s| s.trim_start_matches('#')), Box::new(|s| s.split(' ').next().unwrap_or(s))],
    };
    let input = String::from("  ##title rest of line ");
    assert_eq!(p.run(&input), "title");
    assert_eq!(call_ptr(str::trim, "  x  "), 1);
    assert_eq!(parse_two(&FirstWord), (3, 5));
}
```

> ⚠️ 坑：**闭包的类型推断对“返回借用”很弱**。下面这种看似无辜的写法会 E0597/`lifetime may not live long enough`，因为闭包参数的生命周期被首次调用“钉死”了：
>
> ```rust,compile_fail
> fn main() {
>     let c = |s: &str| s;
> }
> ```
>
> ```text
> error: lifetime may not live long enough
>   | let c = |s: &str| s;
>   |             -   - ^ returning this value requires that `'1` must outlive `'2`
>   |             |   return type of closure is &'2 str
> ```
>
> 办法：把逻辑写成普通 `fn`（它会自动 HRTB），或把闭包传给一个标了 `F: Fn(&str) -> &str` 的函数/`Box<dyn for<'a> Fn(&'a str) -> &'a str>` 以便给它“期望类型”。
>
> 🔍 想不起名字时：“higher-ranked”、“HRTB”、“`for<'a>`”、“对任意生命周期”、“closure lifetime error”。

### NLL 与重借用（Reborrowing）

**NLL**：借用的范围到“最后一次使用”为止，而不是作用域末尾：

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    println!("{first}"); // first 最后一次使用
    v.push(4); // ✓ 此时借用已结束（老版本 Rust 会在这里报错）
    assert_eq!(v.len(), 4);
}
```

对照：如果 `first` 在 `push` 之后还要用，就是 E0502（真实报错）：

```rust,compile_fail,E0502
fn main() {
    let mut v = vec![1];
    let first = &v[0];
    v.push(2);
    println!("{first}");
}
```

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
  | let first = &v[0];
  |              - immutable borrow occurs here
  | v.push(2);
  | ^^^^^^^^^ mutable borrow occurs here
  | println!("{first}");
  |            ----- immutable borrow later used here
```

**重借用**：对 `&mut T` 的变量做 `&mut *r`，得到一个更短命的可变引用，原引用在这期间被“冻结”，用完又恢复。函数传参时**自动发生**，所以 `r` 传给函数之后还能继续用：

```rust
fn push_twice(v: &mut Vec<i32>, x: i32) {
    v.push(x);
    v.push(x);
}

fn main() {
    let mut v = vec![1];
    let r = &mut v;
    push_twice(r, 9); // 隐式重借用 &mut *r，不是 move
    push_twice(r, 8); // r 还可以再用
    r.push(0);
    assert_eq!(v, [1, 9, 9, 8, 8, 0]);
}
```

同时两个 `&mut` 指向同一数据则是 E0499（实测）：

```rust,compile_fail,E0499
fn main() {
    let mut s = String::new();
    let a = &mut s;
    let b = &mut s;
    a.push('x');
    b.push('y');
}
```

```text
error[E0499]: cannot borrow `s` as mutable more than once at a time
```

借用期间 move 走所有者则是 E0505：

```rust,compile_fail,E0505
fn main() {
    let s = String::from("a");
    let r = &s;
    drop(s);
    println!("{r}");
}
```

```text
error[E0505]: cannot move out of `s` because it is borrowed
```

> 🧠 对比：Swift 的 exclusive access enforcement（“Overlapping accesses to `x`”）在运行期/编译期检查类似的互斥规则；Rust 全在编译期。

### 型变（Variance）简介

型变回答：“`Foo<'long>` 能否当成 `Foo<'short>` 用？”（长命的是短命的**子类型**，因为活得久的东西在任何需要短命的地方都能用。）

| 类型 | 对 `'a` | 对 `T` |
|---|---|---|
| `&'a T` | **协变** | **协变** |
| `&'a mut T` | 协变 | **不变** |
| `Box<T>`、`Vec<T>`、`Option<T>` | — | 协变 |
| `Cell<T>`、`RefCell<T>`、`*mut T` | — | **不变** |
| `fn(T) -> U` | — | `T` **逆变**，`U` 协变 |
| `PhantomData<T>` | — | 同 `T` |

- **协变**：方向一致。`&'static str` 可以当 `&'short str` 用。几乎所有“只读”的东西。
- **不变**：不能转换（必须完全相同）。凡是“既能读又能写”的位置都不变。
- **逆变**：方向相反，只在函数参数位置出现。

协变的例子：

```rust
fn shorter<'short>(_a: &'short str, _b: &'short str) {}

fn main() {
    let long: &'static str = "static";
    let owned = String::from("owned");
    shorter(long, &owned); // 'static 缩短为局部生命周期：OK
}
```

**为什么 `&mut T` 对 `T` 不变？** 如果允许协变，下面的把戏就能让悬垂引用溜进来：

```text
let mut slot: &'static str = "ok";
let r: &mut &'static str = &mut slot;
// 假如 &mut &'static str 可以当 &mut &'short str 用：
let r2: &mut &'short str = r;
*r2 = &local_short_lived;      // 写入一个短命引用
// 结果：slot（类型是 &'static str）里装着一个短命引用 —— 悬垂！
```

编译器靠不变性挡下它。实测一个触发不变性的例子：

```rust,compile_fail,E0597
fn overwrite<'a>(slot: &mut &'a str, val: &'a str) {
    *slot = val;
}

fn main() {
    let mut slot: &str = "init";
    {
        let local = String::from("x");
        overwrite(&mut slot, &local); // 'a 被钉成 local 的寿命，slot 也被迫那么短
    }
    println!("{slot}");
}
```

```text
error[E0597]: `local` does not live long enough
```

另一个常见不变类型 `Cell<&'a T>`：

```rust,compile_fail
use std::cell::Cell;

struct Inv<'a>(Cell<&'a str>);

fn shrink<'long: 'short, 'short>(c: Inv<'long>) -> Inv<'short> {
    c
}
```

```text
error: lifetime may not live long enough
```

而协变的版本（把 `Cell<&'a str>` 换成 `&'a str`）可以编译。**这个差别就是为什么“内部可变性 + 引用”常常带来生命周期麻烦。**

函数参数的**逆变**：

```rust
fn takes_any(s: &str) -> usize {
    s.len()
}

fn main() {
    let general: for<'a> fn(&'a str) -> usize = takes_any;
    // 能接受“任意生命周期”的函数，可以当“只接受 'static”的函数用（泛化 → 特化）
    let specific: fn(&'static str) -> usize = general;
    assert_eq!(specific("abc"), 3);
}
```

用 `PhantomData` 控制型变：

```rust
use std::marker::PhantomData;

struct CovMarker<'a>(PhantomData<&'a ()>); // 协变
struct InvMarker<'a>(PhantomData<fn(&'a ()) -> &'a ()>); // 不变（参数+返回值同时出现）

fn main() {
    let _ = (CovMarker(PhantomData), InvMarker(PhantomData));
}
```

> 💡 小知识：你不需要“背”型变表。遇到 *lifetime may not live long enough* 却看不出原因，而且代码里有 `&mut`、`Cell`、`RefCell`、`fn` 指针、`dyn Trait<'a>` 时，第一怀疑对象就是**不变性**：把可变容器里的引用改成拥有的类型，或者让所有生命周期用同一个 `'a`。

### `impl Trait` 的生命周期捕获（edition 2024）与 `use<..>`

返回位置的 `impl Trait`（RPIT）背后是一个匿名的具体类型。这个类型**可能借用参数**，问题是：调用者的借用检查器需要知道它“捕获”了哪些生命周期。

| 版本 | 自动捕获 |
|---|---|
| 2021 及以前 | 只自动捕获**类型参数**；生命周期必须手写 `+ '_` / `+ 'a`，否则 E0700 |
| **2024** | **所有**在作用域里的泛型参数**与生命周期**都自动捕获 |

2021 下的报错（实测）：

```text
error[E0700]: hidden type for `impl Iterator<Item = char>` captures lifetime that does not appear in bounds
  | pub fn captured<'a>(s: &'a str) -> impl Iterator<Item = char> { s.chars() }
  |                 --                 --------------------------   ^^^^^^^^^
  |                 hidden type `Chars<'a>` captures the lifetime `'a` as defined here
help: add a `use<...>` bound to explicitly capture `'a`
```

2024 里这个函数不用再写 `+ '_`：

```rust
fn captured<'a>(s: &'a str) -> impl Iterator<Item = char> {
    s.chars().filter(|c| c.is_alphabetic())
}

fn main() {
    let text = String::from("a1b2 c3");
    let letters: String = captured(&text).collect();
    assert_eq!(letters, "abc");
}
```

反面：2024 默认**多捕获**，可能让返回值被无谓绑定到参数的借用上。用 **`use<..>`**（精确捕获，Rust 1.82+）列出真正要捕获的参数；`use<>` 表示什么都不捕获：

```rust
// 返回值不借用 s，只含新数据：声明“什么都不捕获”
fn no_capture(s: &str) -> impl Iterator<Item = usize> + use<> {
    let n = s.len();
    0..n
}

// 捕获类型参数 T，但不捕获 label 的生命周期
fn only_type<T: Clone>(_label: &str, v: T) -> impl Fn() -> T + use<T> {
    move || v.clone()
}

fn main() {
    let it = {
        let tmp = String::from("临时字符串");
        no_capture(&tmp) // tmp 马上释放，但 it 不依赖它
    };
    assert_eq!(it.count(), 15);
    let f = {
        let label = String::from("标签");
        only_type(&label, 42)
    };
    assert_eq!(f(), 42);
}
```

如果把 `+ use<>` 删掉，2024 下 `tmp` 释放后使用 `it` 就是 E0597，并带上专门的提示（实测）：

```text
error[E0597]: `tmp` does not live long enough
note: this call may capture more lifetimes than intended, because Rust 2024 has adjusted the `impl Trait` lifetime capture rules
```

`use<>` 里漏写真的被捕获的生命周期则是 E0700（实测：`impl Iterator<Item = char> + use<>` 里返回 `s.chars()`）：

```rust,compile_fail,E0700
fn f<'a>(s: &'a str) -> impl Iterator<Item = char> + use<> {
    s.chars()
}
```

```text
error[E0700]: hidden type for `impl Iterator<Item = char>` captures lifetime that does not appear in bounds
help: add `'a` to the `use<...>` bound to explicitly capture it
  | impl Iterator<Item = char> + use<'a>
```

> 🛠️ 社区实践：2024 版迁移时，`cargo fix --edition` 会为必要的地方自动加 `use<..>`。**新代码默认依赖 2024 规则**：返回借用 `self` 的迭代器直接写 `-> impl Iterator<Item = &T>` 即可；仅当你要“不捕获”时才加 `use<..>`。trait 里的 RPITIT 同理。

### 闭包与生命周期

闭包捕获变量时，按“能用的最弱方式”借用（`&`、`&mut`、move）：

- 借用捕获：闭包的类型带着借用的生命周期，**闭包本身不能比被借用的变量活得久**。
- 用 `move`：拿走所有权；闭包可以是 `'static`（只要被 move 进去的东西没有借用）。
- 返回闭包：`fn make_adder(n: i32) -> impl Fn(i32) -> i32 { move |x| x + n }`；不 `move` 会 E0373（捕获了局部变量的引用）。

```rust
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n // 不加 move 会借用局部 n，返回后悬垂
}

fn make_greeter<'a>(prefix: &'a str) -> impl Fn(&str) -> String + 'a {
    move |name| format!("{prefix}{name}") // 捕获了借用，所以返回类型要带 'a
}

fn main() {
    assert_eq!(make_adder(5)(10), 15);
    let p = String::from("你好, ");
    let g = make_greeter(&p);
    assert_eq!(g("Ferris"), "你好, Ferris");
}
```

### 自引用结构体：写不出来的东西

想让结构体里的一个字段引用同一个结构体里的另一个字段：

```rust,compile_fail,E0505
struct S<'a> {
    text: String,
    slice: &'a str,
}

fn main() {
    let text = String::from("hello");
    let s = S { slice: &text[..2], text };
}
```

```text
error[E0505]: cannot move out of `text` because it is borrowed
  | let s = S { slice: &text[..2], text };
  |                     ----       ^^^^ move out of `text` occurs here
  |                     |
  |                     borrow of `text` occurs here
```

根本原因：**Rust 的 move 是按位拷贝**，结构体一搬家，里面指向它自己的指针就悬垂了。借用检查器因此拒绝。

替代方案（按推荐程度）：

1. **存索引/范围，需要时再切**（最简单，99% 够用）：

   ```rust
   struct Doc {
       text: String,
       title: std::ops::Range<usize>,
   }

   impl Doc {
       fn new(text: &str) -> Self {
           let end = text.find('\n').unwrap_or(text.len());
           Doc { text: text.to_string(), title: 0..end }
       }
       fn title(&self) -> &str {
           &self.text[self.title.clone()] // 每次现切，结构体可以随意 move
       }
   }

   fn main() {
       let d = Doc::new("标题行\n正文");
       let moved = d; // 随便搬
       assert_eq!(moved.title(), "标题行");
   }
   ```

2. **arena + 索引**：图/树/带父指针的结构，用 `Vec<Node>` 存节点，用 `usize` 当“指针”：

   ```rust
   #[derive(Debug)]
   struct Node {
       label: String,
       parent: Option<usize>,
   }

   #[derive(Default, Debug)]
   struct Arena {
       nodes: Vec<Node>,
   }

   impl Arena {
       fn add(&mut self, label: &str, parent: Option<usize>) -> usize {
           self.nodes.push(Node { label: label.into(), parent });
           self.nodes.len() - 1
       }
       fn path(&self, mut id: usize) -> String {
           let mut parts = vec![self.nodes[id].label.as_str()];
           while let Some(p) = self.nodes[id].parent {
               parts.push(&self.nodes[p].label);
               id = p;
           }
           parts.reverse();
           parts.join("/")
       }
   }

   fn main() {
       let mut a = Arena::default();
       let root = a.add("root", None);
       let usr = a.add("usr", Some(root));
       let bin = a.add("bin", Some(usr));
       assert_eq!(a.path(bin), "root/usr/bin");
       a.add("lib", Some(usr)); // 可以继续 push：没有借用挂在 a 上
   }
   ```

   社区成熟实现：`slotmap`、`generational-arena`、`id-arena`、`petgraph`。
3. **拥有者与视图拆开**：调用方同时持有 `String` 和 `&str`/解析结果；函数签名 `fn parse<'t>(text: &'t str) -> Parsed<'t>`。
4. **`Rc`/`Arc` + `Weak`**：共享所有权（父子双向引用用 `Weak` 避免环）。第 15 章。
5. **`Pin` + 裸指针（unsafe）**：`async`/`Future` 里编译器生成的状态机本质上就是自引用结构体，靠 `Pin` 保证“不会被 move”。自己手写需要 `unsafe`，非常容易出错。
6. **社区 crate**：`ouroboros`、`self_cell`、`yoke` 用宏帮你安全地生成自引用结构 **[未验证：这些 crate 的 API 随版本变化，使用前请读最新文档]**。

> 🧠 对比：C++ 的对象含指向自己的指针需要手写移动构造/禁止移动（`delete` 掉 move）；Swift 的 struct 不能随便自引用，class 靠引用计数；Java/Go 靠 GC，所以天然没这个问题。Rust 的 `Pin` 就是“禁止移动”的编译期版本。

### 什么时候别再和借用检查器较劲

“**stop fighting, use String**”（别抗争了，用 `String`）。以下情况直接选拥有所有权：

- 你为了某个结构体字段已经给 **3 层以上** 的函数/类型加了 `<'a>`。
- 数据要**放进集合**、**跨线程**、**长期缓存**、**返回给调用者**。
- 你在 `async`/`tokio::spawn`/`Box<dyn Trait>`（默认 `'static`）里。
- 性能不是瓶颈：一次 `.to_string()`/`.clone()` 相比 I/O、解析，往往可以忽略。**先写对，再测量，再优化**。

四种持有方式对比（`c10_lifetime_own_or_borrow`）：

| 类型 | 优点 | 缺点 | 何时选 |
|---|---|---|---|
| `&'a T` | 零拷贝，零分配 | 绑在源数据上；`<'a>` 会传染 | 短命视图、解析器、迭代器、函数参数 |
| `T`（`String`/`Vec`） | 最省心，可 `Send`，可存可返回 | 需要拷贝/分配 | 长期持有、跨线程、领域模型 |
| `Rc<T>`/`Arc<T>`（`Rc<str>`） | 多处共享，clone 只加计数 | 引用计数开销；循环引用泄漏 | 共享不可变数据；缓存；图 |
| `Cow<'a, T>` | 大多数时候借用，需要修改时才克隆 | 类型带 `<'a>`；稍复杂 | 规范化/转义类函数（常常无需修改） |

```rust
use std::borrow::Cow;

/// 已规范时零分配
fn normalize(input: &str) -> Cow<'_, str> {
    if input.chars().any(|c| c.is_uppercase()) {
        Cow::Owned(input.to_lowercase())
    } else {
        Cow::Borrowed(input)
    }
}

fn main() {
    assert!(matches!(normalize("hello"), Cow::Borrowed(_)));
    assert!(matches!(normalize("HeLLo"), Cow::Owned(_)));
    assert_eq!(normalize("HeLLo"), "hello");
}
```

决策流程图：

```mermaid
flowchart TD
    S[这个字段/返回值要存数据] --> Q1{数据是不是编译期就有的<br/>字面量 / const / static?}
    Q1 -- 是 --> A1[&#39;static str / &#39;static T]
    Q1 -- 否 --> Q2{这个结构体是不是<br/>短命的视图 / 解析器 / 迭代器 / 借用上下文?}
    Q2 -- 是，用完即弃 --> A2[&#39;a T：带 &lt;&#39;a&gt;，零拷贝]
    Q2 -- 否 --> Q3{要跨线程 / 放进集合 / 长期缓存 / 返回给调用者?}
    Q3 -- 是 --> Q4{只有一个地方拥有它?}
    Q4 -- 是 --> A3[T：String / Vec，clone 一次]
    Q4 -- 否，多处共享 --> A4[Rc&lt;T&gt; / Arc&lt;T&gt;<br/>需要共享可变: + RefCell / Mutex]
    Q3 -- 否 --> Q5{大多数时候不用改，偶尔才改?}
    Q5 -- 是 --> A5[Cow&lt;&#39;a, T&gt;]
    Q5 -- 否 --> Q6{需要自引用 / 图 / 树 / 父指针?}
    Q6 -- 是 --> A6[索引 + arena / Rc+Weak / slotmap]
    Q6 -- 否 --> A2
```

## 常见生命周期错误速查（真实报错）

以下报错文字都来自本机 `rustc 1.97.1`（edition 2024）。

| 错误 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| **E0106** missing lifetime specifier | 签名/字段里的引用没法补全生命周期 | `fn longest(x: &str, y: &str) -> &str`；`struct S { r: &str }` | 加 `<'a>`；或返回拥有的类型 |
| **E0107** wrong number of lifetime/generic args | 给的生命周期/泛型实参个数不对 | `fn f(_: Foo<'static, 'static>)`（`Foo<'a>` 只有一个） | 对照定义补齐/删除 |
| **E0261** use of undeclared lifetime name | 用了 `'a` 但没在 `<>` 声明 | `fn f(x: &'a str)` | `fn f<'a>(x: &'a str)` |
| **E0262** invalid lifetime parameter name | 生命周期名字不合法（如把 `'static` 当参数名） | `fn f<'static>(..)` | 换个名字 |
| **E0403**（旧 E0263） the name `'a` is already used | 同一个声明里重复 | `fn f<'a, 'a>(..)` | 改名。**E0263 已不再使用**，现统一为 E0403 |
| **E0309** `T` may not live long enough | 需要 `T: 'a` | `fn f<'a, T: Debug>(t: T) -> Box<dyn Debug + 'a>` | `T: Debug + 'a` |
| **E0310** `T` may not live long enough (static) | 需要 `T: 'static` | `struct Foo<T> { foo: &'static T }`；`Box<dyn Debug>` | `T: 'static` |
| **E0373** closure may outlive the current function | 闭包借用局部变量却要被 `'static` 使用 | `thread::spawn(|| println!("{v:?}"))` | `move`，或 `thread::scope` |
| **E0495** | **已废弃**，不再产生。现代 rustc 报 `lifetime may not live long enough`（无错误码）或 E0521 | — | 看下面一行 |
| **`lifetime may not live long enough`**（无错误码） | 签名承诺的生命周期关系，函数体里证明不了 | `fn f<'a,'b>(x:&'a str, y:&'b str)->&'a str { y }` | 加 `'b: 'a`，或让两个参数共用 `'a`，或改变返回值 |
| **E0499** | 同时两个 `&mut` | `let a = &mut s; let b = &mut s;` | 缩短借用，或拆结构 |
| **E0502** | 可变借用与不可变借用重叠 | `let f = &v[0]; v.push(2); use(f)` | 先用完 `f`；或 `clone`；或用索引 |
| **E0505** | 借用期间 move/drop 了所有者 | `let r = &s; drop(s); use(r)` | 先结束借用；或 clone |
| **E0515** | 返回了指向局部变量的引用 | `fn f() -> &'static String { let s = ..; &s }` | 返回拥有的值 |
| **E0521** borrowed data escapes outside of function | 把短命引用交给要求 `'static` 的地方 | `fn f(s: &str) { thread::spawn(move \|\| s) }` | `s.to_owned()`；`thread::scope` |
| **E0597** `x` does not live long enough | 引用比被借用的值活得久 | 内层变量的引用在外层使用 | 延长被引用者作用域；或拥有 |
| **E0621** explicit lifetime required in the type of `y` | 参数缺 `'a` | `fn f<'a>(x:&'a i32, y:&i32)->&'a i32` 返回 `y` | 给 `y` 加 `'a` |
| **E0623** | **已废弃**（同 E0495），现为 `lifetime may not live long enough` | — | 同上 |
| **E0700** hidden type captures lifetime | `impl Trait` 捕获了未声明的生命周期 | 2021 版 `-> impl Iterator<Item=char>` 返回 `s.chars()`；或 2024 的 `+ use<>` | `+ '_` / `use<'a>` |
| **E0392** parameter never used | 声明了 `'a`/`T` 没用 | `struct S<'a> { x: i32 }` | 删参数或加 `PhantomData<&'a ()>` |
| **E0038** | dyn 不兼容（见 trait 篇） | — | — |
| `static_mut_refs` lint（2024 默认 deny） | 创建指向 `static mut` 的引用 | `let r = &mut N;` | 用 `AtomicXxx`/`Mutex`/`OnceLock` |

读错误信息的三步法：

1. 找 **`borrowed value does not live long enough`**/**`dropped here while still borrowed`**/**`borrow later used here`** 三行：谁被借用、在哪儿释放、之后在哪儿又被用。
2. 如果是 *may not live long enough*：找 **`'1`、`'a`、`'b`** 的定义位置，看签名是否缺 bound 或标注。
3. 编译器的 **`help:`** 通常给出能编译的最小修改；先试它，再判断设计上是否合理。

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 函数返回借用 | `fn f<'a>(x: &'a T) -> &'a U` | 函数签名中的生命周期标注 |
| 返回值只借自一个参数 | 只对那个参数和返回值标 `'a` | 从生命周期的角度思考 |
| 结构体里存引用 | `struct S<'a> { r: &'a T }` | 结构体定义中的生命周期标注 |
| 给带生命周期的结构体写方法 | `impl<'a> S<'a> { .. }` / `impl S<'_>` | 方法定义中的生命周期标注 |
| 方法返回比 `&self` 活得久的引用 | `fn get(&self) -> &'a T` | 方法定义中的生命周期标注 |
| 字符串字面量 / 全局 | `&'static str` | 静态生命周期 |
| 类型不含短命借用 | `T: 'static` | 静态生命周期 |
| 类型含借用时至少活 `'a` | `T: 'a` | 约束 |
| 两个生命周期的长短关系 | `'a: 'b` / `where 'a: 'b` | 约束 |
| 对任意生命周期成立 | `for<'a> Fn(&'a str) -> &'a str` | HRTB |
| 懒得起名 | `'_` | 匿名生命周期 |
| trait 对象装借用 | `Box<dyn Trait + 'a>` | trait 对象的生命周期 |
| 返回借用 `self` 的迭代器 | `-> impl Iterator<Item = &T>`（2024） | `impl Trait` 的生命周期捕获 |
| 不让返回值捕获参数借用 | `+ use<>` / `+ use<T>` | `impl Trait` 的生命周期捕获 |
| 线程里借用局部变量 | `thread::scope` | `thread::spawn` 为什么要 `'static` |
| 全局配置 | `OnceLock` / `Box::leak` | `'static` 的来源 |
| 借出型迭代器 | GAT `type Item<'a>` | 带生命周期的 trait 与自定义迭代器 |
| 自引用 | 索引/arena/`Rc`/`ouroboros` | 自引用结构体 |
| 偶尔才需要修改的借用数据 | `Cow<'a, str>` | 什么时候别再和借用检查器较劲 |

## 常见编译错误

见上面 **“常见生命周期错误速查（真实报错）”** 的大表（E0106/E0107/E0261/E0262/E0403/E0309/E0310/E0373/E0499/E0502/E0505/E0515/E0521/E0597/E0621/E0700 与无错误码的 *lifetime may not live long enough*），每一项都附了最小触发代码和修复。

补充三个“看起来不像生命周期问题的生命周期问题”：

| 现象 | 实际原因 | 修复 |
|---|---|---|
| `E0502` 在循环里：`for x in &v { v.push(*x); }` | 迭代器持有 `&v` 的借用 | 先收集需要的改动再应用；或用索引循环 |
| 把 `&mut self` 方法的结果存起来后，其他方法调不了 | 返回的引用借自 `&mut self`，整个 `self` 被锁住 | 返回拥有的值；或拆成多个字段分别借用 |
| `Mutex::lock().unwrap()` 的结果不能返回出函数 | `MutexGuard` 借用了锁 | 在函数内用完；或返回克隆的数据 |

## 动手实验

1. `cargo run -p lab --bin c10_lifetime_fn`：按文件头改动，亲手拿到 E0597、E0106、E0502。
2. `cargo run -p lab --bin c10_lifetime_struct`：为 `Tokens` 迭代器去掉 `Item` 里的 `'a`，读那条 *“you can't create an `Iterator` that borrows each `Item` from itself”* 的提示。
3. `cargo run -p lab --bin c10_lifetime_elision`：对着三条规则，把每个函数手写展开，再让编译器验证。
4. `cargo run -p lab --bin c10_lifetime_impl_trait_object`：去掉 `Logger` 里的 `+ 'a`，读 *“object lifetime defaults”* 的提示。
5. `cargo run -p lab --bin c10_lifetime_hrtb`：用 `fn apply<'a, F: Fn(&'a str) -> &'a str>` 替换 HRTB，亲眼看到 E0597。
6. `cargo run -p lab --bin c10_lifetime_variance`：取消注释 `shrink_inv`，对比协变的 `shrink_cov`。
7. `cargo run -p lab --bin c10_lifetime_static`：把 `move` 去掉得到 E0373；改用 `thread::scope` 修复。
8. `cargo run -p lab --bin c10_lifetime_capture`：删掉 `+ use<>`，对比 2024 规则带来的 E0597 提示。
9. `cargo run -p lab --bin c10_lifetime_own_or_borrow`：给 `Arena` 换成 `&'a Node` 版本，体会为什么社区用索引。
10. `cargo run -p lab --bin p04_plugin_inventory`：把 `log` 的声明挪到 `registry` 之后，读 *“values in a scope are dropped in the opposite order they are defined”* 的提示（实测是 E0597，因为 `Vec<Box<dyn Plugin + '_>>` 的 drop 可能还会用到借用）。

## 自测题

**1. 生命周期标注 `'a` 会延长引用的寿命吗？**

<details><summary>答案</summary>

不会。标注只是**描述**多个引用之间的关系，供借用检查器验证。数据的真实寿命由所有者的作用域决定。

</details>

**2. 为什么 `fn longest(x: &str, y: &str) -> &str` 编译不过，而 `fn first_word(s: &str) -> &str` 可以？**

<details><summary>答案</summary>

省略规则：规则 1 给每个输入引用独立生命周期；规则 2 在**恰好一个**输入生命周期时把它赋给输出。`first_word` 只有一个输入，所以可以；`longest` 有两个且不是方法（没有 `&self`），输出借自谁不确定，E0106。

</details>

**3. 说出三条省略规则。**

<details><summary>答案</summary>

(1) 每个被省略的输入引用得到独立的生命周期；(2) 若恰好只有一个输入生命周期，赋给所有输出；(3) 若有 `&self`/`&mut self`，`self` 的生命周期赋给所有输出。

</details>

**4. `fn part(&self) -> &str` 与 `fn part(&self) -> &'a str`（在 `impl<'a> S<'a>` 里）有什么区别？**

<details><summary>答案</summary>

前者返回值借自 `&self`（寿命 ≤ 这次对 `self` 的借用）；后者借自 `S` 内部引用指向的**原数据**，可以比 `self` 活得更久（`self` 被 drop 后依然有效）。

</details>

**5. `T: 'static` 是否意味着 `T` 必须永远存在？`&'static T` 呢？**

<details><summary>答案</summary>

`T: 'static` 只表示 `T` 里没有短命借用（如 `String`、`Vec<i32>` 满足），实例照样会在作用域结束时 drop。`&'static T` 是引用，指向永不释放的数据（字面量、`static`、`Box::leak`）。

</details>

**6. `thread::spawn` 为什么要求闭包 `'static`？有哪几种满足方式？**

<details><summary>答案</summary>

新线程可能比创建它的函数活得久，闭包不能借用局部变量。方式：`move` 所有权进去；`Arc` 共享；`clone` 一份；或改用 `thread::scope`（作用域结束前自动 join，允许借用）。

</details>

**7. `for<'a> Fn(&'a str) -> &'a str` 与 `F: Fn(&'a str) -> &'a str`（`'a` 在函数上声明）有何区别？**

<details><summary>答案</summary>

前者（HRTB）：`F` 对**任意**生命周期都成立，函数内部可以用不同生命周期的局部变量多次调用；后者：`'a` 由调用者**固定**为一个，函数内部创建的局部引用生命周期不够长，会 E0597。`Fn(&str) -> &str` 是前者的简写。

</details>

**8. 为什么 `&mut T` 对 `T` 不变？不变会带来什么现象？**

<details><summary>答案</summary>

若允许协变，就能把 `&mut &'static str` 当 `&mut &'short str`，再写入短命引用，使原本 `'static` 的位置存着悬垂引用。不变性禁止这种转换。现象：带 `&mut`/`Cell`/`RefCell` 的结构体里引用的生命周期无法被“缩短”，常见 *lifetime may not live long enough*。

</details>

**9. Rust 2024 里 `fn f<'a>(s: &'a str) -> impl Iterator<Item = char>` 需要手写 `+ 'a` 吗？什么时候要 `use<..>`？**

<details><summary>答案</summary>

不需要，2024 起返回位置 `impl Trait` 自动捕获作用域内所有生命周期。需要“**不**捕获”某个生命周期（避免返回值被无谓绑到参数借用上）时用 `+ use<..>` 精确列出要捕获的泛型/生命周期；`use<>` 表示什么都不捕获。

</details>

**10. 为什么自引用结构体写不出来？有哪些替代方案？**

<details><summary>答案</summary>

Rust 的 move 是按位拷贝，结构体搬家后内部指向自己的指针就悬垂，借用检查器无法表达“借自自己”。替代：存索引/范围、arena + 索引、拆成拥有者与视图、`Rc`/`Weak`、`Pin`+unsafe、`ouroboros`/`self_cell` 等宏 crate。

</details>

## 关键词索引

- `'_`（匿名生命周期）→ 匿名生命周期 `'_`
- `'a: 'b`（outlives）→ 约束
- `'static` / `&'static` / `T: 'static` → 静态生命周期
- `Box::leak` → `'static` 的来源
- `Cow<'a, T>` → 什么时候别再和借用检查器较劲
- E0106 / E0107 / E0261 / E0262 / E0403 / E0309 / E0310 / E0373 / E0499 / E0502 / E0505 / E0515 / E0521 / E0597 / E0621 / E0700 → 常见生命周期错误速查
- `dyn Trait + 'a` → trait 对象的生命周期
- `for<'a>`（HRTB）→ 高阶 trait 约束
- GAT / `type Item<'a>` → 带生命周期的 trait 与自定义迭代器
- `impl Trait + '_` / `use<..>` → `impl Trait` 的生命周期捕获
- NLL → NLL 与重借用
- `OnceLock` → `'static` 的来源
- `PhantomData<&'a T>` → 型变
- reborrow（重借用）→ NLL 与重借用
- self-referential struct → 自引用结构体
- `thread::scope` → `thread::spawn` 为什么要 `'static`
- variance（协变/逆变/不变）→ 型变
- 省略规则（elision）→ 生命周期省略

## 扩展阅读

- 官方：[10.3 Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- Reference：[Lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html)、[Trait object lifetime bounds](https://doc.rust-lang.org/reference/types/trait-object.html#trait-object-lifetime-bounds)、[Subtyping and variance](https://doc.rust-lang.org/reference/subtyping.html)、[Use bound / precise capturing](https://doc.rust-lang.org/reference/types/impl-trait.html#precise-capturing)
- Rustonomicon：[Lifetimes](https://doc.rust-lang.org/nomicon/lifetimes.html)、[Subtyping and Variance](https://doc.rust-lang.org/nomicon/subtyping.html)、[HRTB](https://doc.rust-lang.org/nomicon/hrtb.html)
- Rust 2024 Edition Guide：[RPIT lifetime capture rules](https://doc.rust-lang.org/edition-guide/rust-2024/rpit-lifetime-capture.html)
- 博客：Niko Matsakis 《Non-lexical lifetimes》系列、《Polonius》；Jon Gjengset《Crust of Rust: Lifetime Annotations》（视频）
- 社区 crate：`ouroboros`、`self_cell`、`yoke`（自引用/借用数据的持有）、`slotmap`/`generational-arena`（索引代替指针）、`beef`/`Cow`（廉价克隆）
- 上一篇：[ch10-traits.md](ch10-traits.md) ｜ 下一章：[ch11-testing.md](ch11-testing.md)
