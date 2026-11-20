# 第 18 章：面向对象特性（Object-Oriented Programming Features）

> 对应官方：<https://doc.rust-lang.org/book/ch18-00-oop.html>、[18.1 面向对象语言的特点](https://doc.rust-lang.org/book/ch18-01-what-is-oo.html)、[18.2 使用 trait 对象抽象共享行为](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)、[18.3 实现面向对象的设计模式](https://doc.rust-lang.org/book/ch18-03-oo-design-patterns.html)
>
> 配套演示：
> - `cargo run -p lab --bin c18_encapsulation`（封装、组合、默认方法当 mixin）
> - `cargo run -p lab --bin c18_trait_objects`（Screen/Draw、动态分派、胖指针）
> - `cargo run -p lab --bin c18_state_pattern`（状态模式三种写法）
> - `cargo run -p lab --bin c18_design_patterns`（策略/观察者/命令/访问者）
> - `cargo run -p lab --bin c18_typestate_builder`（PhantomData 类型状态机）
> - `cargo run -p lab --bin c18_any_downcast`（`Any` 与向下转型）
> - `cargo run -p lab --bin c18_enum_vs_dyn`（enum 还是 `dyn Trait`）
>
> 难度：进阶　阅读时间：约 60 分钟

你写了多年 Swift/ObjC，脑子里的"面向对象"大概是：`class`、继承、`override`、`protocol`、`delegate`。到了 Rust，这套工具箱少了一半：**没有 class，没有继承**。但封装和多态都还在，只是换了零件。这一章就是做"翻译对照"：你熟悉的那个设计，在 Rust 里该怎么拼。

## 本章你会学到

- 官方定义下的 OO 三件套（对象、封装、继承、多态）Rust 各自占了几件
- 没有继承时，代码复用靠什么：trait 默认方法、组合与委托
- `dyn Trait`（trait 对象）：写法、胖指针、虚表、动态分派，以及哪些 trait 做不成对象（dyn 兼容性）
- enum 与 trait 对象怎么选（表达式问题）
- `Any` 向下转型：什么时候是"最后的逃生口"
- 状态模式的 OO 写法与"把状态编码进类型"的 Rust 写法
- 策略、观察者、命令、访问者、类型状态 builder 在 Rust 里的惯用实现
- 和 Swift protocol / ObjC delegate 的对照

---

## 18.1 面向对象语言的特点（Characteristics of Object-Oriented Languages）

### 对象包含数据和行为（Objects Contain Data and Behavior）

《设计模式》（GoF）给对象的定义是：*对象打包了数据和操作这些数据的过程*。按这个定义，Rust 是面向对象的：`struct`/`enum` 装数据，`impl` 块装方法。

```rust
struct Counter {
    n: u32,
}

impl Counter {
    fn bump(&mut self) -> u32 {
        self.n += 1;
        self.n
    }
}

fn main() {
    let mut c = Counter { n: 0 };
    c.bump();
    println!("{}", c.bump()); // 输出: 2
}
```

和 ObjC 的区别：数据（`struct` 字段）与方法（`impl` 块）**分开写**，方法可以在不同的 `impl` 块、甚至不同模块里补充。Swift 的 `extension` 与这里最像。

### 封装隐藏实现细节（Encapsulation that Hides Implementation Details）

封装靠 `pub`：默认私有，要暴露才写 `pub`。**可见性的单位是模块（module），不是类型。** 同一个模块里的代码可以互相访问私有字段，这和 Java/Swift 的 `private`（以类为界）不同，更接近 Swift 的 `fileprivate`。

官方的例子：缓存平均值的集合。`list` 与 `average` 必须同步，所以字段私有，只开放方法。

```rust
mod collection {
    pub struct AveragedCollection {
        list: Vec<i32>,
        average: f64,
    }

    impl AveragedCollection {
        pub fn new() -> Self {
            Self { list: Vec::new(), average: 0.0 }
        }
        pub fn add(&mut self, value: i32) {
            self.list.push(value);
            self.update_average();
        }
        pub fn remove(&mut self) -> Option<i32> {
            let result = self.list.pop();
            if result.is_some() {
                self.update_average();
            }
            result
        }
        pub fn average(&self) -> f64 {
            self.average
        }
        // 私有：实现细节。以后改成增量算法，外部代码一行都不用动
        fn update_average(&mut self) {
            let total: i32 = self.list.iter().sum();
            self.average = if self.list.is_empty() { 0.0 } else { total as f64 / self.list.len() as f64 };
        }
    }
}

use collection::AveragedCollection;

fn main() {
    let mut c = AveragedCollection::new();
    for v in [1, 2, 3, 4] {
        c.add(v);
    }
    println!("{}", c.average()); // 输出: 2.5
    c.remove();
    println!("{}", c.average()); // 输出: 2
}
```

在模块外直接碰私有字段，会得到：

```rust,compile_fail,E0616
mod m {
    pub struct S { list: Vec<i32> }
    impl S { pub fn new() -> S { S { list: vec![] } } }
}
fn main() {
    let mut s = m::S::new();
    s.list.push(1);
}
```

```text
error[E0616]: field `list` of struct `S` is private
 --> e0616.rs:2:40
  |
2 | fn main() { let mut s = m::S::new(); s.list.push(1); }
  |                                        ^^^^ private field
```

> 🧠 对比：Swift 的 `private` 是"本类型（及同文件扩展）"，Rust 的默认是"本模块（含子模块）"。模块通常就是一个文件或一个 `mod {}`，所以"一个文件里的几个类型互相访问字段"在 Rust 里是允许的。想更细：`pub(crate)`（本 crate）、`pub(super)`（父模块）、`pub(in path)`。详见 [第 7 章](ch07-modules-and-packages.md)。

> 💡 小知识：`pub` 字段太多是 Rust 代码的常见坏味道。对外 API 越稳定，越应该用方法而不是 `pub` 字段暴露——这样将来能改内部表示。例外：纯数据结构（如 `Point { pub x, pub y }`）直接公开字段是惯例。

### 继承作为类型系统与代码共享（Inheritance as a Type System and as Code Sharing）

**Rust 没有继承**：结构体不能"继承"另一个结构体的字段和方法。官方的说法是：如果一门语言必须有继承才算 OO，那 Rust 不是 OO。

人们用继承大致有两个理由，Rust 各给了替代品：

| 继承的用途 | Rust 的替代 |
|---|---|
| **复用代码**：子类自动获得父类方法 | trait 的**默认方法**；**组合**（`has-a`）+ **委托**（转发调用） |
| **多态**：子类对象能当父类对象用 | **泛型 + trait bound**（编译期）；**trait 对象** `dyn Trait`（运行期） |

为什么 Rust 不要继承？官方给的理由是：继承容易共享过多——子类被迫带着父类所有东西；而且子类可能做出不适用于父类的行为。Rust 社区的态度更直白："组合优于继承"（GoF 自己也这么说）。

#### 替代 1：trait 默认方法 = mixin

```rust
trait Greeter {
    fn name(&self) -> String; // 必须实现

    fn greet(&self) -> String { // 默认实现：实现者白得
        format!("你好，我是 {}", self.name())
    }
}

struct Dog;
struct Robot(u32);

impl Greeter for Dog {
    fn name(&self) -> String {
        "小狗".into()
    }
}
impl Greeter for Robot {
    fn name(&self) -> String {
        format!("机器人#{}", self.0)
    }
    fn greet(&self) -> String { // 也可以覆盖
        format!("BEEP. {}", self.name())
    }
}

fn main() {
    println!("{}", Dog.greet());      // 输出: 你好，我是 小狗
    println!("{}", Robot(7).greet()); // 输出: BEEP. 机器人#7
}
```

默认方法只能用 trait 里**声明过**的东西（这里是 `name()`），拿不到实现者的字段——这恰好是它比继承"干净"的地方：没有隐藏的数据耦合。覆盖默认方法时，**无法调用被覆盖的那个默认版本**（没有 `super.greet()`）；想复用就把默认逻辑抽成独立函数。

> 🧠 对比：Swift 的 `protocol extension` 提供默认实现，几乎一模一样；ObjC 的 `@optional` 协议方法则是运行时检查 `respondsToSelector:`，Rust 没有这种东西，"可选"就用默认方法表达。

#### 替代 2：组合 + 委托

```rust
#[derive(Default)]
struct Counter {
    n: u32,
}
impl Counter {
    fn bump(&mut self) -> u32 {
        self.n += 1;
        self.n
    }
}

#[derive(Default)]
struct Logger {
    counter: Counter, // has-a，不是 is-a
}
impl Logger {
    fn log(&mut self, msg: &str) {
        let id = self.counter.bump(); // 委托
        println!("[{id}] {msg}");
    }
}

fn main() {
    let mut l = Logger::default();
    l.log("启动"); // 输出: [1] 启动
    l.log("运行"); // 输出: [2] 运行
}
```

缺点是：想把 `Counter` 的 10 个方法都透出去，得手写 10 个转发函数。社区的解法：

> 🛠️ 社区实践：`derive_more`（`#[derive(Deref, From, Display, ...)]`）、`delegate` crate（`delegate! { to self.counter { fn bump(&mut self) -> u32; } }` 自动生成转发）、`ambassador`（把 trait 实现委托给字段）。标准库里的例子：`BufReader<R>` 包着任意 `R: Read`，自己再实现 `Read`。

#### 反面教材：别用 `Deref` 假装继承

`Deref` 能让 `Wrapper` "看起来像"内部类型，方法调用时自动解引用，**很多人第一次见就想拿它模拟继承**。别这么做：

```rust
use std::ops::Deref;

struct Animal {
    name: String,
}
impl Animal {
    fn speak(&self) -> String {
        format!("{} 发出声音", self.name)
    }
}

struct Dog {
    animal: Animal,
}
// ❌ 反模式：用 Deref 模拟"Dog 继承 Animal"
impl Deref for Dog {
    type Target = Animal;
    fn deref(&self) -> &Animal {
        &self.animal
    }
}

fn describe(a: &Animal) -> String {
    a.speak()
}

fn main() {
    let d = Dog { animal: Animal { name: "旺财".into() } };
    println!("{}", d.speak());      // 输出: 旺财 发出声音   ← 看起来像继承
    println!("{}", describe(&d));   // 输出: 旺财 发出声音   ← 甚至能当 &Animal 传
}
```

它能跑，问题在后面：

- `Deref` 是为**智能指针**设计的（`Box<T>`、`Rc<T>`、`String → str`），语义是"这个东西就是指向 T 的指针"，不是"is-a"。
- 不是真正的子类型：泛型 `T: Trait` 不会因为 `Dog: Deref<Target=Animal>` 而满足 `Animal: Trait`；`==`、`Display` 之类也不会自动穿透。
- 方法冲突很隐晦，读代码的人搞不清 `d.speak()` 来自哪。
- Rust API Guidelines 明确：**`Deref` 只用于智能指针**（C-DEREF）。

> ⚠️ 坑：看见 `impl Deref for MyStruct { type Target = OtherStruct }` 又不是智能指针，基本是继承模拟。改成显式委托，或把共同行为抽成 trait。

> 🔍 想不起名字时：mixin / 默认方法 = "trait provided methods"；委托 = delegation / forwarding；"代替继承" = "composition over inheritance"；"Deref polymorphism" 是社区给这个反模式起的名字（Rust 反模式清单里有）。

### 多态（Polymorphism）

官方在这里澄清：多态不等于继承，而是"代码能处理多种类型的数据"。Rust 的做法是**有界参数多态**（bounded parametric polymorphism）：泛型加 trait bound，规定"类型必须有哪些能力"。

```rust
use std::fmt::Display;

fn show_all<T: Display>(items: &[T]) {
    for i in items {
        println!("- {i}");
    }
}

fn main() {
    show_all(&[1, 2, 3]);           // T = i32
    show_all(&["a", "b"]);          // T = &str
}
```

泛型在编译期**单态化**（为每个具体 T 生成一份代码，见 [第 10 章](ch10-generics.md)），快，但一个 `Vec<T>` 里只能放同一种 T。要在一个集合里放"不同类型但有同一能力"的值，就需要下一节的 trait 对象。

---

## 18.2 使用 trait 对象来抽象共享行为（Using Trait Objects to Abstract over Shared Behavior）

### 定义通用行为的 trait（Defining a Trait for Common Behavior）

官方的例子：一个 GUI 库，屏幕上有按钮、选择框、文本框……用户还能自己加新控件。每个控件都得能 `draw`。

用继承的语言会设计一个 `Component` 基类。Rust 里定义 `Draw` trait，然后用 `Box<dyn Draw>` 装"任何实现了 Draw 的东西"：

```rust
pub trait Draw {
    fn draw(&self) -> String;
}

pub struct Screen {
    pub components: Vec<Box<dyn Draw>>,
}

impl Screen {
    pub fn run(&self) {
        for component in self.components.iter() {
            println!("画: {}", component.draw());
        }
    }
}

pub struct Button {
    pub label: String,
}
impl Draw for Button {
    fn draw(&self) -> String {
        format!("[ {} ]", self.label)
    }
}

struct SelectBox {
    options: Vec<String>,
}
impl Draw for SelectBox {
    fn draw(&self) -> String {
        format!("<{}>", self.options.join(" | "))
    }
}

fn main() {
    let screen = Screen {
        components: vec![
            Box::new(SelectBox { options: vec!["是".into(), "否".into()] }),
            Box::new(Button { label: "确定".into() }),
        ],
    };
    screen.run();
    // 输出: 画: <是 | 否>
    // 输出: 画: [ 确定 ]
}
```

对比泛型版本——`Screen<T: Draw>` 里的 `Vec<T>` 只能装**同一种**类型：

```rust
pub trait Draw {
    fn draw(&self) -> String;
}
pub struct Screen<T: Draw> {
    pub components: Vec<T>, // 全都得是同一个 T
}
impl<T: Draw> Screen<T> {
    pub fn run(&self) {
        for c in &self.components {
            println!("{}", c.draw());
        }
    }
}
struct Button;
impl Draw for Button {
    fn draw(&self) -> String { "[button]".into() }
}
fn main() {
    let s = Screen { components: vec![Button, Button] };
    s.run(); // 输出: [button]  [button]（各一行）
}
```

| | 泛型 + trait bound | trait 对象 `dyn Trait` |
|---|---|---|
| 集合里的类型 | 同质（一种具体类型） | 异质（任意实现者） |
| 分派 | 静态（编译期单态化，可内联） | 动态（运行期查虚表） |
| 代码体积 | 每个 T 一份，可能膨胀 | 一份 |
| 性能 | 最快 | 多一次间接调用，一般不是瓶颈 |
| 能否在运行期才决定类型 | 否 | 是 |

> 💡 小知识：`dyn` 前面的 `Box<>` 是必须的，因为 `dyn Draw` 的大小不固定（它是 DST，见 [第 20 章·高级特性](ch20-advanced-features.md)）。引用 `&dyn Draw`、`Rc<dyn Draw>`、`Arc<dyn Draw>` 都行，只要是"指针后面"。

> 🧠 对比：`Box<dyn Draw>` 约等于 Swift 的 `any Drawable`（存在类型），或 ObjC 的 `id<Drawable>`。Swift 5.7 起要求写 `any` 就是为了让"动态"显式——Rust 2021 起同样要求写 `dyn`，不写会报 E0782。

### 实现 trait（Implementing the Trait）

和普通 trait 实现一样。注意**孤儿规则**：你不能给 `Vec<String>` 实现标准库的 `Draw`——除非 `Draw` 或类型之一是你自己的。`Draw` 是你自己的，所以 `impl Draw for String` 是允许的。

放进 `Box<dyn Draw>` 的类型如果没实现 `Draw`，编译器会拒绝：

```rust,compile_fail,E0277
trait Draw { fn draw(&self); }
struct Screen { c: Vec<Box<dyn Draw>> }
fn main() {
    let _s = Screen { c: vec![Box::new(String::from("x"))] };
}
```

```text
error[E0277]: the trait bound `String: Draw` is not satisfied
 --> e0277dyn.rs:3:39
  |
3 | fn main() { let _s = Screen { c: vec![Box::new(String::from("x"))] }; }
  |                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Draw` is not implemented for `String`
  = note: required for the cast from `Box<String>` to `Box<dyn Draw>`
```

这也是 Rust 里的"鸭子类型"：**不需要类型自己声明"我是 Draw"**，只要有 `impl Draw for X` 就行；而且错误在编译期，不是运行期的 `doesNotRecognizeSelector:`。

### trait 对象执行动态分派（Trait Objects Perform Dynamic Dispatch）

**单态化**（静态分派，static dispatch）：编译器为每个具体类型生成代码，调用点直接 `call 某函数`。

**动态分派**（dynamic dispatch）：编译期不知道具体类型，运行期通过**虚表**（vtable）找函数。`&dyn Draw` 是一个**胖指针**（fat pointer）：

```text
&dyn Draw
┌───────────────┬──────────────────┐
│ data ptr  8B  │ vtable ptr  8B   │   共 16 字节
└──────┬────────┴────────┬─────────┘
       │                 └──▶ vtable: [drop_in_place, size, align, draw(), ...]
       └──▶ 具体对象（Button / SelectBox / ...）
```

```rust
use std::mem::size_of;

trait Draw { fn draw(&self) -> String; }
struct Button;
impl Draw for Button { fn draw(&self) -> String { "[ ]".into() } }

fn render_static<T: Draw>(t: &T) -> String { t.draw() }   // 每个 T 一份代码
fn render_dyn(t: &dyn Draw) -> String { t.draw() }        // 只有一份，走虚表

fn main() {
    println!("{}", render_static(&Button));
    println!("{}", render_dyn(&Button));
    println!("&Button       = {}", size_of::<&Button>());
    println!("&dyn Draw     = {}", size_of::<&dyn Draw>());
    println!("Box<dyn Draw> = {}", size_of::<Box<dyn Draw>>());
    println!("&[i32]        = {}", size_of::<&[i32]>());
}
// 输出:
// [ ]
// [ ]
// &Button       = 8
// &dyn Draw     = 16
// Box<dyn Draw> = 16
// &[i32]        = 16
```

（运行 `c18_trait_objects` 可以看到同样的结果。）

动态分派的代价：一次间接跳转，且编译器**无法内联**该调用。通常几纳秒，不要过早优化；但在热循环里每个元素一次虚调用，累积起来可测量。

> ⚠️ 坑：`dyn Trait` 的默认生命周期。`Box<dyn Draw>` 实际是 `Box<dyn Draw + 'static>`；`&'a dyn Draw` 是 `&'a (dyn Draw + 'a)`。要装带借用的对象，得写 `Box<dyn Draw + 'a>`。官方 Reference 的 "default trait object lifetime bounds" 一节有完整规则。

> ⚠️ 坑：要跨线程，写 `Box<dyn Draw + Send>`（或 `+ Send + Sync`）。`dyn Draw` 本身不保证 `Send`，因为不知道里面是什么。

### trait 对象需要类型安全（对象安全 / dyn 兼容性）

官方称 *object safety*，新版术语叫 **dyn 兼容（dyn compatible）**，编译器报错里已经用 "not dyn compatible"。只有 dyn 兼容的 trait 才能做 `dyn Trait`。主要规则（完整见 Reference）：

1. 方法**不能返回 `Self`**（对象擦除了具体类型，不知道返回多大）。
2. 方法**不能带泛型参数**（虚表里无法为每个 `T` 放一项）。
3. 不能有不带 `self` 的关联函数（`fn new() -> Self`），除非加 `where Self: Sized`。
4. trait 不能要求 `Self: Sized`（`trait Foo: Sized`）。
5. 关联常量、`async fn`、返回 `impl Trait` 的方法（RPITIT）同样使 trait 不兼容 dyn。

官方例子是 `Clone`：`fn clone(&self) -> Self` 返回 `Self`，所以 `Box<dyn Clone>` 不行。

```rust,compile_fail,E0038
trait Cloneish {
    fn dup(&self) -> Self;
}
struct A;
impl Cloneish for A {
    fn dup(&self) -> Self { A }
}
fn main() {
    let _v: Vec<Box<dyn Cloneish>> = vec![Box::new(A)];
}
```

```text
error[E0038]: the trait `Cloneish` is not dyn compatible
 --> e0038.rs:4:33
  |
4 | fn main() { let _v: Vec<Box<dyn Cloneish>> = vec![Box::new(A)]; }
  |                                 ^^^^^^^^ `Cloneish` is not dyn compatible
  |
1 | trait Cloneish { fn dup(&self) -> Self; }
  |       --------                    ^^^^ ...because method `dup` references the `Self` type in its return type
  |       |
  |       this trait is not dyn compatible...
  = help: consider moving `dup` to another trait
```

**逃生口：`where Self: Sized`**。给不兼容的方法加这个约束，它就从虚表里被排除，trait 仍然可以做 `dyn`（只是 `dyn Trait` 上调用不了那个方法）：

```rust
trait Draw {
    fn draw(&self) -> String;

    // 只有具体类型才能调；dyn Draw 上看不见它
    fn duplicate(&self) -> Self
    where
        Self: Sized + Clone,
    {
        self.clone()
    }
}

#[derive(Clone)]
struct Button;
impl Draw for Button {
    fn draw(&self) -> String { "[ ]".into() }
}

fn main() {
    let b = Button;
    let _copy = b.duplicate();                 // 具体类型：OK
    let boxed: Box<dyn Draw> = Box::new(b);    // dyn 兼容：OK
    println!("{}", boxed.draw());              // 输出: [ ]
    // boxed.duplicate();  // ← dyn Draw 上没有这个方法
}
```

**想要"可克隆的 trait 对象"怎么办？** 社区做法：加一个 `fn box_clone(&self) -> Box<dyn Draw>`，再给 `Box<dyn Draw>` 手写 `impl Clone`；或直接用 `dyn-clone` crate。

> 🛠️ 社区实践：`dyn-clone`（让 `Box<dyn Trait>` 可克隆）、`erased-serde`（让 `Serialize` 能用于 `dyn`）、`downcast-rs`（给 trait 对象加向下转型，省去 `as_any` 样板）。

#### trait 对象的向上转型（trait upcasting）

`dyn Sub` 转成 `dyn Super`，在 1.86 起稳定：

```rust
trait Shape {
    fn name(&self) -> String;
}
trait Solid: Shape {
    fn volume(&self) -> f64;
}
struct Cube(f64);
impl Shape for Cube {
    fn name(&self) -> String { "立方体".into() }
}
impl Solid for Cube {
    fn volume(&self) -> f64 { self.0 * self.0 * self.0 }
}

fn print_shape(s: &dyn Shape) {
    println!("{}", s.name());
}

fn main() {
    let c: Box<dyn Solid> = Box::new(Cube(2.0));
    println!("{}", c.volume()); // 输出: 8
    print_shape(&*c);           // dyn Solid -> dyn Shape，向上转型  // 输出: 立方体
}
```

> 💡 小知识：在 1.86 之前这行是编译错误，人们要手写 `fn as_shape(&self) -> &dyn Shape`。老教程里的这个样板现在可以丢了。（本机 1.97.1 上验证通过。）

### 一个 trait 对象与泛型 `impl Trait` 的区别（容易混）

| 位置 | 写法 | 含义 |
|---|---|---|
| 参数 | `fn f(x: impl Draw)` | 泛型的语法糖，静态分派 |
| 参数 | `fn f(x: &dyn Draw)` | 动态分派，一份代码 |
| 返回 | `fn f() -> impl Draw` | 返回**一种**具体类型（调用者看不见是什么） |
| 返回 | `fn f() -> Box<dyn Draw>` | 可在运行期返回**不同**类型 |

### 枚举还是 trait 对象？（Enum vs `dyn Trait`）

这是"表达式问题"（Expression Problem）：新增**类型**与新增**操作**，两种方案各擅长一边。

| 需求 | enum | `dyn Trait` |
|---|---|---|
| 类型集合是封闭的（你全知道） | ✅ 首选 | 杀鸡用牛刀 |
| 第三方 crate 需要添加新类型 | ❌ 做不到 | ✅ |
| 新增一个"操作"（如 perimeter） | ✅ 只改一处 match，漏了编译报错 E0004 | ❌ 每个实现者都要改 |
| 新增一个"类型" | ❌ 所有 match 都要改 | ✅ 只写一个 impl |
| 内存 | 内联，无堆分配，大小=最大变体 | 每个对象堆分配 + 16B 胖指针 |
| 能 `match` 拆内部 | ✅ | ❌（要 downcast） |
| 能 `#[derive(PartialEq, Clone, Debug)]` | ✅ 一行 | 需手写/借助 crate |

经验法则：**先用 enum**；当你发现"使用者需要自己扩展类型"（插件、GUI 控件、中间件）才换 `dyn Trait`。

```rust
use std::mem::size_of;

enum ShapeEnum {
    Circle { r: f64 },
    Rect { w: f64, h: f64 },
}
impl ShapeEnum {
    fn area(&self) -> f64 {
        match self {
            ShapeEnum::Circle { r } => std::f64::consts::PI * r * r,
            ShapeEnum::Rect { w, h } => w * h,
        }
    }
}

trait ShapeDyn { fn area(&self) -> f64; }
struct RectD(f64, f64);
impl ShapeDyn for RectD {
    fn area(&self) -> f64 { self.0 * self.1 }
}

fn main() {
    let v = [ShapeEnum::Circle { r: 1.0 }, ShapeEnum::Rect { w: 2.0, h: 3.0 }];
    println!("{:.3}", v.iter().map(ShapeEnum::area).sum::<f64>()); // 输出: 9.142
    let d: Vec<Box<dyn ShapeDyn>> = vec![Box::new(RectD(2.0, 3.0))];
    println!("{}", d[0].area());                                    // 输出: 6
    println!("{} {}", size_of::<ShapeEnum>(), size_of::<Box<dyn ShapeDyn>>()); // 输出: 24 16
}
```

> 🛠️ 社区实践：当 trait 对象的实现者集合"其实是封闭的"，又不想手写 match 转发，用 `enum_dispatch` crate 自动生成 enum + 转发，兼得速度与写法简洁。

### `Any`：运行期问"你是谁"（Downcasting）

有时你持有 `&dyn Trait` 却需要拿回具体类型。标准库的 `std::any::Any` 提供 `is::<T>()` / `downcast_ref::<T>()` / `downcast_mut::<T>()`，对 `Box<dyn Any>` 有 `downcast::<T>()`。`Any` 要求类型是 `'static`。

```rust
use std::any::Any;

fn describe(v: &dyn Any) -> String {
    if let Some(i) = v.downcast_ref::<i32>() {
        format!("i32: {i}")
    } else if let Some(s) = v.downcast_ref::<String>() {
        format!("String: {s}")
    } else {
        "不认识".to_string()
    }
}

fn main() {
    println!("{}", describe(&42_i32));            // 输出: i32: 42
    println!("{}", describe(&String::from("hi"))); // 输出: String: hi
    println!("{}", describe(&2.5_f32));           // 输出: 不认识

    let b: Box<dyn Any> = Box::new(String::from("owned"));
    match b.downcast::<i32>() {
        Ok(i) => println!("i32 {i}"),
        // 失败时把原来的 Box 还给你
        Err(back) => println!("{:?}", back.downcast::<String>().ok()), // 输出: Some("owned")
    }
}
```

trait 对象本身**默认不能** downcast（`Box<dyn Shape>` 没有 `downcast_ref`）。标准做法是在 trait 里加一个 `as_any`：

```rust
use std::any::Any;

trait Shape: Any {
    fn area(&self) -> f64;
    fn as_any(&self) -> &dyn Any; // 手续：让 &dyn Shape 能变成 &dyn Any
}
struct Circle(f64);
struct Square(f64);
impl Shape for Circle {
    fn area(&self) -> f64 { std::f64::consts::PI * self.0 * self.0 }
    fn as_any(&self) -> &dyn Any { self }
}
impl Shape for Square {
    fn area(&self) -> f64 { self.0 * self.0 }
    fn as_any(&self) -> &dyn Any { self }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Square(2.0))];
    for s in &shapes {
        if let Some(c) = s.as_any().downcast_ref::<Circle>() {
            println!("圆 r={} 面积 {:.2}", c.0, s.area()); // 输出: 圆 r=1 面积 3.14
        } else {
            println!("非圆 面积 {:.2}", s.area());          // 输出: 非圆 面积 4.00
        }
    }
}
```

```rust,compile_fail,E0599
trait Shape { fn area(&self) -> f64; }
struct C;
impl Shape for C { fn area(&self) -> f64 { 1.0 } }
fn main() {
    let s: Box<dyn Shape> = Box::new(C);
    let _ = s.downcast_ref::<C>();
}
```

```text
error[E0599]: no method named `downcast_ref` found for struct `Box<dyn Shape>` in the current scope
```

> ⚠️ 坑：大量使用 downcast 意味着抽象漏了——你在绕开 trait 去按具体类型分支。先考虑：能不能给 trait 加一个方法？能不能换成 enum？Downcast 的合理场景：插件系统的 `Box<dyn Any + Send>` 存储（如 ECS、依赖注入容器、`http::Extensions`）、`std::panic::catch_unwind` 返回的 `Box<dyn Any + Send>`（panic payload）。

> 🔍 想不起名字时：`TypeId`（类型的运行期唯一 ID，可比较）；`type_name::<T>()`（给人看的名字，**不保证稳定**，别拿来做 key）；"反射"在 Rust 里几乎只有 `Any` 这一点点能力。

---

## 18.3 实现面向对象的设计模式（Implementing an Object-Oriented Design Pattern）

官方用**状态模式**（state pattern）写一个博客发布流程：文章有 草稿 → 待审 → 已发布 三种状态，只有"已发布"才展示内容。需求：

- 新文章是空草稿
- 草稿请求审核后进入待审
- 审核通过才发布
- 只有已发布文章的 `content()` 返回内容

### 传统 OO 风格的状态模式（Attempting the Traditional State Pattern）

做法：`Post` 持有 `Option<Box<dyn State>>`，每个状态是一个类型。状态转换时，**消耗**旧状态、返回新状态。

三个技巧值得单独拎出来：

1. `state: Option<Box<dyn State>>`：用 `Option` 是为了能用 `take()` 把状态"拿出来"——Rust 不允许从 `&mut self` 里直接移走字段（E0507）。
2. `fn request_review(self: Box<Self>) -> Box<dyn State>`：**`self: Box<Self>`** 表示方法消耗这个盒子，调用后旧状态不能再用。
3. `content` 的默认实现返回 `""`，只有 `Published` 覆盖它，返回 `post.content`。

```rust
pub struct Post {
    state: Option<Box<dyn State>>,
    content: String,
}

impl Post {
    pub fn new() -> Post {
        Post { state: Some(Box::new(Draft)), content: String::new() }
    }
    pub fn add_text(&mut self, text: &str) {
        self.content.push_str(text);
    }
    pub fn content(&self) -> &str {
        // as_ref：Option<Box<..>> -> Option<&Box<..>>，不拿走所有权
        self.state.as_ref().unwrap().content(self)
    }
    pub fn request_review(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.request_review());
        }
    }
    pub fn approve(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.approve());
        }
    }
}

trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;
    fn approve(self: Box<Self>) -> Box<dyn State>;
    fn content<'a>(&self, _post: &'a Post) -> &'a str {
        ""
    }
}

struct Draft;
struct Pending;
struct Published;

impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> { Box::new(Pending) }
    fn approve(self: Box<Self>) -> Box<dyn State> { self }
}
impl State for Pending {
    fn request_review(self: Box<Self>) -> Box<dyn State> { self }
    fn approve(self: Box<Self>) -> Box<dyn State> { Box::new(Published) }
}
impl State for Published {
    fn request_review(self: Box<Self>) -> Box<dyn State> { self }
    fn approve(self: Box<Self>) -> Box<dyn State> { self }
    fn content<'a>(&self, post: &'a Post) -> &'a str { &post.content }
}

fn main() {
    let mut post = Post::new();
    post.add_text("今天吃了沙拉");
    println!("{:?}", post.content()); // 输出: ""
    post.request_review();
    println!("{:?}", post.content()); // 输出: ""
    post.approve();
    println!("{:?}", post.content()); // 输出: "今天吃了沙拉"
}
```

没有 `Option::take()` 时的报错：

```rust,compile_fail,E0507
struct P { state: Option<Box<i32>> }
impl P {
    fn f(&mut self) {
        let _s = self.state.unwrap();
    }
}
fn main() {}
```

```text
error[E0507]: cannot move out of `self.state` which is behind a mutable reference
```

**这个设计的缺点**（官方也承认）：

- 每个状态里都要写一遍"什么都不做、返回 self"的样板（`Draft::approve`、`Pending::request_review`……）。
- 非法操作是**运行期静默忽略**：对草稿调用 `approve()` 什么也不发生，不报错。
- 状态逻辑散落在各个 `impl` 里，想看全局流程得到处跳。

### 把状态编码为类型（Encoding States and Behavior as Types）

Rust 的"原生"思路：**让非法操作写不出来**。每个状态是一个独立类型，只有该状态合法的方法才存在；转换用"消耗 self、返回新类型"表达：

```rust
pub struct Post {
    content: String,
}
pub struct DraftPost {
    content: String,
}
pub struct PendingReviewPost {
    content: String,
}

impl Post {
    pub fn new() -> DraftPost {
        DraftPost { content: String::new() }
    }
    pub fn content(&self) -> &str {
        &self.content
    }
}
impl DraftPost {
    pub fn add_text(&mut self, text: &str) {
        self.content.push_str(text);
    }
    pub fn request_review(self) -> PendingReviewPost {
        PendingReviewPost { content: self.content }
    }
}
impl PendingReviewPost {
    pub fn approve(self) -> Post {
        Post { content: self.content }
    }
}

fn main() {
    let mut draft = Post::new();
    draft.add_text("今天吃了沙拉");
    // draft.content()  ← 编译错误：DraftPost 没有 content 方法
    let pending = draft.request_review();
    // draft.add_text("x")  ← 编译错误：draft 已被移动
    let post = pending.approve();
    println!("{}", post.content()); // 输出: 今天吃了沙拉
}
```

```rust,compile_fail,E0599
struct DraftPost;
struct PendingReviewPost;
impl DraftPost {
    fn request_review(self) -> PendingReviewPost { PendingReviewPost }
}
fn main() {
    DraftPost.content();
}
```

```text
error[E0599]: no method named `content` found for struct `DraftPost` in the current scope
```

代价：调用者必须**重新绑定**变量（`let post = ...`），状态不能放进"需要统一类型"的容器里（例如 `Vec<Post>` 同时装草稿和已发布）。这个时候就看需求：

| 场景 | 选择 |
|---|---|
| 状态在编译期就能确定、顺序固定（builder、协议握手、资源生命周期） | 类型编码（typestate） |
| 状态由运行期输入决定（用户点击、网络消息）、要存进同一个字段 | enum 状态机 |
| 状态集合要开放扩展 | `Box<dyn State>` |

### 用 enum 做状态机（最常用）

大部分真实代码其实用 enum。一个类型，一个 `match`，转换逻辑都在一处：

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum Light {
    Red,
    Green,
    Yellow,
}

impl Light {
    fn next(self) -> Light {
        match self {
            Light::Red => Light::Green,
            Light::Green => Light::Yellow,
            Light::Yellow => Light::Red,
        }
    }
}

fn main() {
    let mut l = Light::Red;
    for _ in 0..3 {
        print!("{l:?} -> ");
        l = l.next();
    }
    println!("{l:?}");
    // 输出: Red -> Green -> Yellow -> Red
}
```

带数据的状态机（每个状态携带自己的数据）是 enum 的强项：

```rust
#[derive(Debug)]
enum Conn {
    Idle,
    Connecting { attempt: u32 },
    Connected { session: String },
    Failed(String),
}

impl Conn {
    fn on_event(self, ev: &str) -> Conn {
        match (self, ev) {
            (Conn::Idle, "connect") => Conn::Connecting { attempt: 1 },
            (Conn::Connecting { attempt }, "timeout") if attempt < 3 => Conn::Connecting { attempt: attempt + 1 },
            (Conn::Connecting { .. }, "timeout") => Conn::Failed("重试次数用完".into()),
            (Conn::Connecting { .. }, "ok") => Conn::Connected { session: "s-1".into() },
            (s, _) => s, // 其它事件：保持不变
        }
    }
}

fn main() {
    let mut c = Conn::Idle;
    for ev in ["connect", "timeout", "timeout", "timeout"] {
        c = c.on_event(ev);
        println!("{ev:>8} -> {c:?}");
    }
}
// 输出:
//  connect -> Connecting { attempt: 1 }
//  timeout -> Connecting { attempt: 2 }
//  timeout -> Connecting { attempt: 3 }
//  timeout -> Failed("重试次数用完")
```

> 🛠️ 社区实践：状态机 crate 有 `statig`、`rust-fsm`；异步世界里 `async fn` 本身就是编译器生成的状态机（每个 `.await` 是一个状态），见 [第 17 章](ch17-async.md)。

---

## 18.4 社区里的常见设计模式

官方到此为止。下面是 GoF 模式在 Rust 里的"惯用翻译"，配套 `c18_design_patterns`。

### 策略（Strategy）：传一个函数

最常见写法不是类层次，而是**闭包/函数**：

```rust
fn total_with<F: Fn(f64) -> f64>(price: f64, strategy: F) -> f64 {
    strategy(price)
}
fn half_off(p: f64) -> f64 { p * 0.5 }

struct Checkout {
    pricing: Box<dyn Fn(f64) -> f64>, // 运行期可替换
}

fn main() {
    println!("{}", total_with(100.0, |p| p - 10.0)); // 输出: 90
    println!("{}", total_with(100.0, half_off));     // 输出: 50
    let mut co = Checkout { pricing: Box::new(|p| p) };
    println!("{}", (co.pricing)(100.0));             // 输出: 100
    co.pricing = Box::new(|p| p * 0.8);
    println!("{}", (co.pricing)(100.0));             // 输出: 80
}
```

选择：编译期已知策略 → 泛型；运行期切换 → `Box<dyn Fn>`；策略需要多个方法 → 自定义 trait。

### 观察者（Observer）：存回调，别存"对象"

经典观察者让主题和观察者互相持有引用，在 Rust 里很难（循环引用、借用冲突）。惯用做法：**订阅就是登记一个闭包**；需要跨线程就用 channel（`mpsc`），见 [第 16 章](ch16-concurrency.md)。

```rust
type Listener<'a> = Box<dyn FnMut(&str) + 'a>;

struct EventBus<'a> {
    listeners: Vec<Listener<'a>>,
}
impl<'a> EventBus<'a> {
    fn new() -> Self { Self { listeners: Vec::new() } }
    fn subscribe(&mut self, f: impl FnMut(&str) + 'a) {
        self.listeners.push(Box::new(f));
    }
    fn publish(&mut self, ev: &str) {
        for l in &mut self.listeners {
            l(ev);
        }
    }
}

fn main() {
    let mut log: Vec<String> = Vec::new();
    let mut count = 0;
    {
        let mut bus = EventBus::new();
        bus.subscribe(|e| log.push(format!("收到 {e}")));
        bus.subscribe(|_| count += 1);
        bus.publish("login");
        bus.publish("logout");
    } // bus 销毁，对 log/count 的借用结束
    println!("{log:?} {count}"); // 输出: ["收到 login", "收到 logout"] 2
}
```

`'a` 的作用是让闭包可以**借用**外部变量。如果在 `bus` 还活着时就打印 `log`：

```rust,compile_fail,E0502
struct Bus<'a> { l: Vec<Box<dyn FnMut(&str) + 'a>> }
fn main() {
    let mut log: Vec<String> = Vec::new();
    let mut bus = Bus { l: Vec::new() };
    bus.l.push(Box::new(|e| log.push(e.to_string())));
    println!("{log:?}");
    for f in &mut bus.l { f("x"); }
}
```

```text
error[E0502]: cannot borrow `log` as immutable because it is also borrowed as mutable
 --> bus.rs:6:16
  |
5 |     bus.l.push(Box::new(|e| log.push(e.to_string())));
```

> 🧠 对比：iOS 里的 `NotificationCenter` / KVO / delegate 在 Rust 里没有一对一替身。最接近的是：闭包回调（`addObserver(forName:using:)` 风格）、channel（`mpsc::Sender`）、`tokio::sync::broadcast`/`watch`。ObjC delegate 模式见本章末尾对照。

### 命令（Command）与撤销：enum + 历史栈

```rust
#[derive(Debug, Clone)]
enum Command {
    Insert(String),
    DeleteLast(usize),
}

struct Editor {
    text: String,
    history: Vec<(Command, String)>, // (命令, 执行前快照)
}

impl Editor {
    fn apply(&mut self, c: Command) {
        let before = self.text.clone();
        match &c {
            Command::Insert(s) => self.text.push_str(s),
            Command::DeleteLast(n) => {
                let keep = self.text.chars().count().saturating_sub(*n);
                self.text = self.text.chars().take(keep).collect();
            }
        }
        self.history.push((c, before));
    }
    fn undo(&mut self) {
        if let Some((_, before)) = self.history.pop() {
            self.text = before;
        }
    }
}

fn main() {
    let mut ed = Editor { text: String::new(), history: vec![] };
    ed.apply(Command::Insert("你好，世界".into()));
    ed.apply(Command::DeleteLast(2));
    println!("{}", ed.text); // 输出: 你好，
    ed.undo();
    println!("{}", ed.text); // 输出: 你好，世界
}
```

命令是 enum，所以新增命令时漏掉 `apply` 里的分支会得到 E0004，编译器替你保证"每个命令都有人处理"。命令需要开放扩展时，把 `Command` 换成 `Box<dyn Command>`（带 `execute`/`undo` 方法）。

### 访问者（Visitor）：先考虑直接 `match`

访问者模式的诞生是因为 OO 语言没有 sum type + 模式匹配。有了 enum，遍历一棵树就是一个递归 `match`：

```rust
enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

fn eval(e: &Expr) -> i64 {
    match e {
        Expr::Num(n) => *n,
        Expr::Add(a, b) => eval(a) + eval(b),
        Expr::Mul(a, b) => eval(a) * eval(b),
    }
}

fn main() {
    let e = Expr::Mul(
        Box::new(Expr::Add(Box::new(Expr::Num(1)), Box::new(Expr::Num(2)))),
        Box::new(Expr::Num(4)),
    );
    println!("{}", eval(&e)); // 输出: 12
}
```

什么时候还值得写 `Visitor` trait？当**同一棵树要被多种遍历（打印、统计、改写）复用**，且你希望把"遍历骨架"和"每个节点做什么"分开，像 `syn::visit::Visit` 那样。完整的 Printer / NodeCounter 访问者见 `c18_design_patterns`，旗舰项目 [`p01_expr_calculator`](../lab/src/bin/p01_expr_calculator/main.rs) 则是 enum + `match` 的完整案例。

### 类型状态 Builder（Typestate Builder）

用泛型参数记录"目前设置到哪一步"，让**缺少必填项**成为编译错误。状态标签是零大小类型，用 `PhantomData<S>` 告诉编译器"我逻辑上用到了 S"：

```rust
use std::marker::PhantomData;
use std::mem::size_of;

struct NoUrl;
struct HasUrl;

struct RequestBuilder<S> {
    url: Option<String>,
    headers: Vec<(String, String)>,
    _state: PhantomData<S>,
}

impl RequestBuilder<NoUrl> {
    fn new() -> Self {
        Self { url: None, headers: vec![], _state: PhantomData }
    }
    // 转换状态：消耗 self，换一个类型参数返回
    fn url(self, u: &str) -> RequestBuilder<HasUrl> {
        RequestBuilder { url: Some(u.into()), headers: self.headers, _state: PhantomData }
    }
}

// 任何状态都能加 header
impl<S> RequestBuilder<S> {
    fn header(mut self, k: &str, v: &str) -> Self {
        self.headers.push((k.into(), v.into()));
        self
    }
}

impl RequestBuilder<HasUrl> {
    fn send(self) -> String {
        format!("GET {} {:?}", self.url.unwrap(), self.headers)
    }
}

struct Door<S>(PhantomData<S>);
struct Open;

fn main() {
    let req = RequestBuilder::new()
        .header("Accept", "text/plain")
        .url("http://127.0.0.1/")
        .header("X-Trace", "1")
        .send();
    println!("{req}");
    // 输出: GET http://127.0.0.1/ [("Accept", "text/plain"), ("X-Trace", "1")]
    println!("{}", size_of::<Door<Open>>()); // 输出: 0   ← 状态标签零成本
}
```

忘了设 URL 就 `.send()`：

```rust,compile_fail,E0599
use std::marker::PhantomData;
struct NoUrl;
struct HasUrl;
struct B<S>(PhantomData<S>);
impl B<NoUrl> {
    fn new() -> Self { B(PhantomData) }
    fn url(self) -> B<HasUrl> { B(PhantomData) }
}
impl B<HasUrl> {
    fn send(self) {}
}
fn main() {
    B::new().send();
}
```

```text
error[E0599]: no method named `send` found for struct `B<NoUrl>` in the current scope
 --> e0599ts.rs:6:22
  |
3 | struct B<S>(PhantomData<S>);
  | ----------- method `send` not found for this struct
...
6 | fn main() { B::new().send(); }
  |                      ^^^^ method not found in `B<NoUrl>`
  = note: the method was found for `B<HasUrl>`
```

忘记 `PhantomData` 字段的错误：

```rust,compile_fail,E0392
struct D<S> {
    x: u8,
}
fn main() {}
```

```text
error[E0392]: type parameter `S` is never used
 --> e0392.rs:1:10
  |
1 | struct D<S> { x: u8 }
  |          ^ unused type parameter
  = help: consider removing `S`, referring to it in a field, or using a marker such as `PhantomData`
```

> 🛠️ 社区实践：两种 builder 流派并存。① **类型状态**（上面这种，必填项编译期检查，代码多）；② 普通 builder + `build() -> Result<T, E>`（运行期检查，代码少）。`derive_builder`、`bon`、`typed-builder` 三个 crate 能自动生成 builder，后两者支持必填项的编译期检查。标准库里的 `std::process::Command`、`reqwest::RequestBuilder` 都是普通 builder。

### RAII 守卫（Guard）：Drop 就是析构函数

`MutexGuard`、`RefMut`、`File`……"拿到资源 → 离开作用域自动释放"。Rust 用 `Drop` 实现，不必写 `defer`：

```rust
struct Guard(&'static str);
impl Drop for Guard {
    fn drop(&mut self) {
        println!("释放 {}", self.0);
    }
}

fn main() {
    let _a = Guard("A");
    {
        let _b = Guard("B");
        println!("内层结束");
    }
    println!("外层结束");
}
// 输出:
// 内层结束
// 释放 B
// 外层结束
// 释放 A
```

> 🧠 对比：Swift 的 `defer {}` 在作用域退出时跑一段代码，ObjC 的 ARC `dealloc` 在引用计数归零时跑。Rust 的 `drop` 是**确定的**——离开作用域（后声明的先释放）就跑，且不会因为被别处引用而延迟。

---

## 与 Swift protocol / ObjC delegate 对照

| 你熟悉的 | Rust 里的对应 | 差别 |
|---|---|---|
| `protocol P { func f() }` | `trait P { fn f(&self); }` | 同 |
| `protocol extension` 默认实现 | trait 默认方法 | 同 |
| `any P`（存在类型） | `Box<dyn P>` / `&dyn P` | 都是动态分派 |
| `some P` / 泛型 `<T: P>` | `impl P` / `<T: P>` | 都是静态分派 |
| `associatedtype` | 关联类型 `type Item;` | 同；带关联类型的 trait 做 `dyn` 时必须指定：`dyn Iterator<Item = i32>`（否则 E0191） |
| `class B: A`（继承） | 无；用组合 + trait | — |
| `override` | 覆盖 trait 默认方法 | 只能覆盖 trait 的，不是 struct 的 |
| `weak var delegate: Foo?` | 传闭包；或 `Weak<RefCell<dyn Foo>>`；或 channel | 手工循环引用要 `Rc`+`Weak` |
| `@objc optional func` | 默认方法 | 无运行期 `respondsToSelector` |
| `as?` / `as!` | `Any::downcast_ref` | 只能 downcast 到具体类型，不是任意协议 |
| `final class` | 默认就没有继承；`pub(crate)` 约束外部实现需要"密封 trait" | 见下 |

**密封 trait（sealed trait）**：想禁止下游 crate 实现你的 trait（类似 Swift 的 `final`/`internal protocol`），社区做法是让 trait 依赖一个私有 supertrait：

```rust
mod private {
    pub trait Sealed {}
}

pub trait Shape: private::Sealed {
    fn area(&self) -> f64;
}

pub struct Square(pub f64);
impl private::Sealed for Square {}
impl Shape for Square {
    fn area(&self) -> f64 { self.0 * self.0 }
}

fn main() {
    println!("{}", Square(3.0).area()); // 输出: 9
}
```

模块 `private` 不对外公开，下游 crate 没法实现 `Sealed`，所以也实现不了 `Shape`。

**用 trait 对象做 ObjC 式 delegate**：

```rust
trait DownloadDelegate {
    fn did_progress(&mut self, percent: u8);
    fn did_finish(&mut self);
}

struct Downloader<'a> {
    delegate: &'a mut dyn DownloadDelegate, // delegate 不拥有，只是借用
}
impl Downloader<'_> {
    fn run(&mut self) {
        for p in [25, 50, 100] {
            self.delegate.did_progress(p);
        }
        self.delegate.did_finish();
    }
}

struct Ui {
    log: Vec<String>,
}
impl DownloadDelegate for Ui {
    fn did_progress(&mut self, p: u8) {
        self.log.push(format!("{p}%"));
    }
    fn did_finish(&mut self) {
        self.log.push("完成".into());
    }
}

fn main() {
    let mut ui = Ui { log: vec![] };
    Downloader { delegate: &mut ui }.run();
    println!("{:?}", ui.log); // 输出: ["25%", "50%", "100%", "完成"]
}
```

这里 `&'a mut dyn Trait` 的借用相当于 Swift 里的 `unowned`——编译器保证 `ui` 活得比 `Downloader` 久，所以不会有 Swift 里的循环引用。

---

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 限制字段访问 | 字段不写 `pub`；`pub(crate)` | 封装 |
| 复用别的类型的行为 | 组合 + 转发 / `delegate` crate | 继承（替代 2） |
| 给一批类型共享行为 | trait 默认方法 | 继承（替代 1） |
| 异质集合 | `Vec<Box<dyn Trait>>` | 定义通用行为的 trait |
| 同质集合、追求速度 | `Vec<T>` + `T: Trait` | 多态 |
| 判断/取回具体类型 | `Any::downcast_ref::<T>()` | `Any` |
| 排除某个方法使 trait 可 dyn | `where Self: Sized` | dyn 兼容性 |
| 在 trait 对象上要 Send | `Box<dyn Trait + Send>` | 动态分派 |
| 封闭集合 + 穷尽检查 | `enum` + `match` | 枚举还是 trait 对象 |
| 编译期强制调用顺序 | 类型状态 + `PhantomData<S>` | 类型状态 Builder |
| 运行期可替换算法 | `Box<dyn Fn>` | 策略 |
| 撤销/重做 | enum 命令 + 历史栈 | 命令 |
| 禁止外部实现 trait | 密封 trait（私有 supertrait） | 与 Swift 对照 |
| 离开作用域自动清理 | `impl Drop` | RAII 守卫 |

## 常见编译错误

| 错误码 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| E0038 | trait 不是 dyn 兼容 | `trait T { fn dup(&self) -> Self; }` 后写 `Box<dyn T>` | 方法加 `where Self: Sized`；拆成两个 trait；改用泛型 |
| E0277 | 类型没实现要求的 trait | `Box::new(String::new())` 放进 `Vec<Box<dyn Draw>>` | 为该类型 `impl Draw` |
| E0599 | 方法不存在（常见于类型状态、对 `dyn` 调 downcast） | `B<NoUrl>.send()` | 先转换到有该方法的状态；trait 里加 `as_any` |
| E0616 | 访问私有字段 | 模块外 `s.list` | 提供方法；或 `pub` |
| E0507 | 从 `&mut` 后面移走值 | `self.state.unwrap()` | `self.state.take()` |
| E0392 | 泛型参数没被使用 | `struct D<S> { x: u8 }` | 加 `PhantomData<S>` |
| E0004 | match 没覆盖所有情况 | 新增变体后 match 漏写 | 补分支（这是编译器在帮你） |
| E0191 | `dyn Trait` 缺关联类型 | `&dyn C` 其中 `C` 有 `type Item` | 写 `&dyn C<Item = T>` |
| E0782 | 裸 trait 当类型 | `fn f(_: &Draw)` | 写 `&dyn Draw` |
| E0046 | 没实现必需方法 | `impl G for D {}` | 补方法 |
| E0053 | 方法签名与 trait 不符 | `n: i32` 对 `n: i64` | 对齐签名 |

E0191 / E0782 / E0053 / E0046 的真实信息：

```text
error[E0191]: the value of the associated type `Item` in `C` must be specified
 --> e0191.rs:2:14
  |
2 | fn f(_: &dyn C) {}
  |              ^
help: specify the associated type
  |
2 | fn f(_: &dyn C<Item = /* Type */>) {}

error[E0053]: method `visit` has an incompatible type for trait
  |
  |                                                 ^^^ expected `i64`, found `i32`

error[E0046]: not all trait items implemented, missing: `name`
  |           ^^^^^^^^^^^^ missing `name` in implementation
```

## 动手实验

1. `cargo run -p lab --bin c18_encapsulation`：在 `main` 里写 `c.list.push(1)`，确认 E0616。
2. `cargo run -p lab --bin c18_trait_objects`：给 `Draw` 加 `fn dup(&self) -> Self;`，看 E0038；再加 `where Self: Sized` 修复。
3. `cargo run -p lab --bin c18_state_pattern`：在第二部分对 `draft` 调 `.content()`，感受"非法状态写不出来"。
4. `cargo run -p lab --bin c18_design_patterns`：给 `Command` 加个变体而不改 `apply`，看 E0004；然后实现一个新的 `Visitor`（统计数字之和）。
5. `cargo run -p lab --bin c18_typestate_builder`：删掉 `.url(...)` 后 `.send()`；再给 `Door` 增加一个 `Broken` 状态并实现 `repair`。
6. `cargo run -p lab --bin c18_any_downcast`：用 `downcast_ref::<i64>()` 去试一个 `i32` 值，观察 `None`。
7. `cargo run -p lab --bin c18_enum_vs_dyn`：为两种方案各加一个 `perimeter` 操作，数一数要改几处。

## 自测题

<details>
<summary>1. Rust 有继承吗？想复用代码、想要多态分别怎么做？</summary>

没有。复用：trait 默认方法、组合 + 委托。多态：泛型 + trait bound（静态分派），或 `dyn Trait`（动态分派）。
</details>

<details>
<summary>2. `Vec<T>` 与 `Vec<Box<dyn Trait>>` 的核心区别？</summary>

前者元素同一种具体类型，编译期单态化；后者可放不同类型，运行期通过虚表分派，每个元素是堆上对象 + 16 字节胖指针。
</details>

<details>
<summary>3. 为什么 <code>trait Foo { fn make(&self) -> Self; }</code> 不能做成 <code>dyn Foo</code>？如何补救？</summary>

对象擦除了具体类型，调用者不知道返回值多大。补救：给该方法加 `where Self: Sized`，它就不进虚表。
</details>

<details>
<summary>4. `self: Box<Self>` 与 `&self` 的区别？为什么状态模式要用前者？</summary>

前者消耗盒子，调用后旧状态不能再用，从而能"换成新状态"；后者只借用。
</details>

<details>
<summary>5. 什么时候选 enum 而不是 trait 对象？</summary>

类型集合封闭、需要穷尽检查、需要 match 内部数据、要避免堆分配时。需要第三方扩展类型才用 `dyn`。
</details>

<details>
<summary>6. 为什么说用 <code>Deref</code> 模拟继承是反模式？</summary>

`Deref` 的语义是"智能指针"。它不产生子类型关系，泛型约束、运算符、`Display` 等都不会穿透；读代码的人也难以判断方法来源。应该用显式委托或 trait。
</details>

<details>
<summary>7. `Box<dyn Any>::downcast::<T>()` 失败时返回什么？</summary>

`Err(原来的 Box<dyn Any>)`，不会丢失所有权。
</details>

<details>
<summary>8. 类型状态 builder 里 <code>PhantomData&lt;S&gt;</code> 的作用与成本？</summary>

向编译器声明泛型参数 `S` 被"逻辑使用"（否则 E0392），运行时大小为 0，没有成本。
</details>

<details>
<summary>9. 想让下游 crate 无法实现你的 trait，怎么做？</summary>

密封 trait：让 trait 继承一个放在私有模块里的 `Sealed` trait。
</details>

## 关键词索引

- `Any`、`downcast`、`downcast_ref`、`TypeId`、`type_name` → `Any`
- `Box<dyn Trait>`、`&dyn Trait`、`dyn` → 18.2
- `Deref`（反模式）→ 继承
- `Drop` → RAII 守卫
- `dyn compatible` / `object safe` → dyn 兼容性
- `enum` 状态机 → 18.3
- `PhantomData` → 类型状态 Builder
- `self: Box<Self>` → 18.3
- `Sealed trait` → 与 Swift 对照
- `trait upcasting` → 向上转型
- `vtable`（虚表）、胖指针 → 动态分派
- `where Self: Sized` → dyn 兼容性
- 策略 / 观察者 / 命令 / 访问者 → 18.4

## 扩展阅读

- 官方：[ch18-00](https://doc.rust-lang.org/book/ch18-00-oop.html)、[Reference: Trait objects](https://doc.rust-lang.org/reference/types/trait-object.html)、[Reference: dyn compatibility](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)
- [Rust Design Patterns（社区反模式/习语手册）](https://rust-unofficial.github.io/patterns/)：含 Deref polymorphism 反模式、newtype、RAII、typestate
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)：C-DEREF、C-SEALED、C-BUILDER
- crates：`dyn-clone`、`downcast-rs`、`enum_dispatch`、`delegate`、`ambassador`、`bon`、`typed-builder`、`derive_builder`、`statig`
- 文章：Cliffle《The Typestate Pattern in Rust》；Rust 官方博客《Announcing Rust 1.86》（trait upcasting）
