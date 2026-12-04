# 第 15 章 智能指针（Smart Pointers）

> 对应官方：[The Rust Programming Language 第 15 章](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html)（15.1 Box、15.2 Deref、15.3 Drop、15.4 Rc、15.5 RefCell、15.6 引用循环）
>
> 配套演示（在仓库根目录运行）：
> - `cargo run -p lab --bin c15_box_basics`
> - `cargo run -p lab --bin c15_cons_list`
> - `cargo run -p lab --bin c15_box_dyn_trait`
> - `cargo run -p lab --bin c15_deref_mybox`
> - `cargo run -p lab --bin c15_deref_asref_borrow`
> - `cargo run -p lab --bin c15_drop_order`
> - `cargo run -p lab --bin c15_drop_guard`
> - `cargo run -p lab --bin c15_rc_basics`
> - `cargo run -p lab --bin c15_cell_refcell`
> - `cargo run -p lab --bin c15_rc_refcell_graph`
> - `cargo run -p lab --bin c15_ref_cycle_weak`
> - `cargo run -p lab --bin c15_tree_arena`
> - `cargo run -p lab --bin c15_linked_list`
> - `cargo run -p lab --bin c15_once_lazy`
> - `cargo run -p lab --bin c15_pin_cow_brief`
> - `cargo run -p lab --bin c15_p_doc_tree`（综合演示）
>
> 难度：进阶。阅读时间：约 90 分钟（含动手）。本章是 Rust 区别于 Swift / ObjC / Java 的核心：**所有权怎么在堆上、在多个持有者之间、在运行时被管理**。

## 本章你会学到

- 指针、引用、智能指针三者的区别；`String` 和 `Vec` 其实就是智能指针
- `Box<T>`：把数据放到堆上；用它造递归类型；`Box<dyn Trait>`、`Box::leak`、`Box<[T]>`、`Box<str>`
- `Deref` / `DerefMut`：让自己的类型能用 `*` 和自动转换；`Deref`、`AsRef`、`Borrow` 三兄弟怎么分
- `Drop`：析构顺序的全部规则、`mem::drop` / `forget` / `ManuallyDrop`、RAII 守卫
- `Rc<T>`：单线程共享所有权，`strong_count`、`make_mut`、`try_unwrap`、`new_cyclic`
- `Cell<T>` / `RefCell<T>`：内部可变性；运行时借用检查；`Rc<RefCell<T>>` 以及它的「坏味道」
- 引用循环如何泄漏内存；`Weak<T>` 怎么打破它；树、双向链表、图在 Rust 里怎么写（`Box`、`Rc`+`Weak`、arena+下标）
- 速览：`OnceCell` / `LazyCell` / `OnceLock` / `LazyLock`、`Cow`、`Pin`；以及「该选哪个智能指针」的速查表

## 15.0 概览：指针、引用、智能指针

**指针**（pointer）是一个装着内存地址的变量。Rust 里最常见的指针是**引用**（reference，`&`）：它只借用数据，除了「指向」以外什么都不会，也没有任何额外开销。

**智能指针**（smart pointer）是「长得像指针，但带着额外元数据和额外能力」的数据结构。这个概念来自 C++，别的语言也有。Rust 的特别之处是：引用只**借**数据，智能指针大多数时候**拥有**数据。

你其实早就用过智能指针了：

- `String`：一个指向堆上 UTF-8 字节的指针 + 长度 + 容量，并且拥有这块内存
- `Vec<T>`：指针 + 长度 + 容量，拥有堆上的元素

```rust
fn main() {
    let s = String::from("hello");
    let v = vec![1, 2, 3];
    // 都是「指针 + 长度 + 容量」三个机器字
    assert_eq!(std::mem::size_of_val(&s), 3 * std::mem::size_of::<usize>());
    assert_eq!(std::mem::size_of_val(&v), 3 * std::mem::size_of::<usize>());
    println!("{s} {v:?}");
}
// 输出: hello [1, 2, 3]
```

智能指针通常用 struct 实现，并且实现了两个 trait：

| trait | 干什么 | 本章位置 |
|---|---|---|
| `Deref` | 让智能指针的实例能像引用一样被 `*`、被自动转换 | [15.2](#152-derefdereference-trait把智能指针当引用用) |
| `Drop` | 在离开作用域时，运行你定制的清理代码 | [15.3](#153-drop-trait离开作用域时自动清理) |

本章覆盖标准库里最常用的几个：

| 类型 | 一句话 |
|---|---|
| `Box<T>` | 把值放到堆上，**独占**所有权 |
| `Rc<T>` | 引用计数，**单线程**里多个所有者共享 |
| `Ref<T>` / `RefMut<T>`（通过 `RefCell<T>` 拿到） | **运行时**检查借用规则 |

再加上内部可变性（interior mutability）模式：外面看是不可变的，里面能改。以及引用循环：怎么泄漏、怎么避免。

> 🧠 对比：Swift 里 `class` 的实例永远是「堆上对象 + ARC 计数」，也就是说 Swift 默认就给你一个 `Rc` 式的东西（线程安全的版本，更像 `Arc`）。Rust 反过来：默认值直接放栈上、独占所有权，**要用堆、要共享、要运行时检查，必须自己点名**，每个能力对应一个类型。你写下 `Rc`、`RefCell` 时，等于在代码里亲手标记「这里有额外开销，也有额外风险」。

> 🔍 想不起名字时：「智能指针」英文 smart pointer；`Box` 的别名有「装箱」「堆分配」；`Rc` = Reference Counted；`RefCell` 的关键词是「内部可变性」(interior mutability)、「运行时借用检查」。

## 15.1 用 `Box<T>` 指向堆上的数据

`Box<T>` 是最简单的智能指针：数据放在堆上，栈上只留一个指针。除了「放堆上」以外**没有任何性能损耗，也没有额外能力**。

什么时候用？官方列了三种：

1. 类型的大小在编译期**不知道**，但又要在需要「确切大小」的上下文里用它（递归类型，见下文）
2. 有一大块数据，想**转移所有权**但不想复制（只复制 8 字节指针）
3. 想拥有一个值，只关心它**实现了某个 trait**，不关心具体类型（`Box<dyn Trait>`，trait 对象）

### 在堆上存数据（Storing Data on the Heap）

```rust
fn main() {
    let b = Box::new(5);
    println!("b = {b}");
}
// 输出: b = 5
```

`b` 这个变量在**栈**上，是一个指针；`5` 在**堆**上。`b` 离开作用域时，先释放堆上的数据，再弹出栈上的指针。

用 `*` 取里面的值，用法和引用一样：

```rust
fn main() {
    let b = Box::new(5);
    assert_eq!(*b + 1, 6);
    let mut counter = Box::new(10);
    *counter += 1;
    assert_eq!(*counter, 11);
}
```

`Box<i32>` 放一个整数其实没什么意义（栈上放 `i32` 更快），这只是为了演示语法。运行 `c15_box_basics` 能看到栈地址和堆地址确实不同：

```text
── [1] 最小例子：Box::new(5) ──
    b = 5，*b + 1 = 6
    栈上的 b 在 0x16f710d00，它指向的堆数据在 0x100771d80
```

（地址每次运行不同。）

> 💡 小知识：`Box<T>` 自己的大小永远是一个指针（`T` 是 sized 时 8 字节，`T` 是 `dyn Trait` / `[T]` / `str` 这类**动态大小类型**时是 16 字节的「胖指针」）。更妙的是 `Option<Box<T>>` 和 `Box<T>` 一样大：`None` 直接用空指针表示，这叫**空指针优化**（null pointer optimization / niche optimization）。

```rust
use std::mem::size_of;

fn main() {
    assert_eq!(size_of::<Box<i32>>(), size_of::<usize>());
    assert_eq!(size_of::<Option<Box<i32>>>(), size_of::<Box<i32>>()); // None = 空指针，零开销
    assert!(size_of::<Option<i32>>() > size_of::<i32>());             // i32 没有无效值可借，要多存标签
    assert_eq!(size_of::<Box<str>>(), 2 * size_of::<usize>());        // 胖指针：地址 + 长度
}
```

> 🧠 对比：
> - **C++**：`Box<T>` ≈ `std::unique_ptr<T>`，独占、离开作用域自动 `delete`。区别是 Rust 的移动是编译器检查的，不存在「移动后的 `unique_ptr` 变成空指针」这种运行时状态。
> - **Swift**：`class` 实例永远在堆上；要把 `struct` 放到堆上或做递归 `enum`，用 `indirect enum`——它在编译器里就是 `Box`。
> - **Java / Python / JS / Go**：对象默认都是堆上的引用，没有「选不选堆」的问题；也因此有 GC 的成本。
> - **ObjC**：所有对象都是 `NSObject *` 指针。

> ⚠️ 坑：`Box::new([0u8; 100_000_000])` 在 debug 构建里会**先在栈上构造整个数组再搬到堆上**，直接栈溢出（`thread 'main' has overflowed its stack`）。大数据用 `vec![0u8; N].into_boxed_slice()` 直接在堆上分配（这在 `c15_box_basics` 的「试着改改」里有）。

> ⚠️ 坑：给 `Box` 里的值赋新值要求变量是 `mut`，和普通变量一致：

```rust,compile_fail,E0594
fn main() {
    let b = Box::new(5);
    *b = 6;
}
```

```text
error[E0594]: cannot assign to `*b`, as `b` is not declared as mutable
 --> e14_box_not_mut.rs:3:5
  |
3 |     *b = 6;
  |     ^^^^^^ cannot assign
  |
help: consider changing this to be mutable
  |
2 |     let mut b = Box::new(5);
  |         +++
```

### 用 Box 实现递归类型（Enabling Recursive Types with Boxes）

**递归类型**（recursive type）是「自己的值里面又包含自己」的类型。Rust 要在编译期知道每个类型占多少字节，而递归类型的大小理论上是无穷的。`Box` 的指针大小固定，正好把环断开。

#### 认识 cons list（Understanding the Cons List）

cons list 是 Lisp 家族的基本数据结构：每个节点是 `(值, 剩下的列表)`，最后以 `Nil` 结束。`(1 2 3)` 写成 `(1, (2, (3, Nil)))`。

> 💡 小知识：cons list 在 Rust 里**几乎不实用**，日常用 `Vec<T>`。官方用它是因为它是最小的递归类型。表达式树（AST）、JSON 值这类才是现实里 `Box` 递归类型的常见用法，见下面和 `c15_cons_list`。

#### 计算非递归类型的大小（Computing the Size of a Non-Recursive Type）

编译器怎么算 `enum` 的大小？看**最大的变体**再加一个判别标签。官方例子：

```rust
#[allow(dead_code)]
enum Message {
    Quit,                       // 不占空间
    Move { x: i32, y: i32 },    // 两个 i32
    Write(String),              // 一个 String（24 字节）
    ChangeColor(i32, i32, i32), // 三个 i32
}

fn main() {
    // 最大的变体是 Write(String)，所以 Message 至少和 String 一样大
    assert!(std::mem::size_of::<Message>() >= std::mem::size_of::<String>());
}
```

（编译器只会取「最大变体」那一份空间，因为任何时刻只有一个变体存在。）

现在来写 cons list。直接递归会怎样？

```rust,compile_fail,E0072
enum List {
    Cons(i32, List),
    Nil,
}

fn main() {}
```

```text
error[E0072]: recursive type `List` has infinite size
 --> e01_recursive.rs:1:1
  |
1 | enum List {
  | ^^^^^^^^^
2 |     Cons(i32, List),
  |               ---- recursive without indirection
  |
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
2 |     Cons(i32, Box<List>),
  |               ++++    +
```

`Cons` 的大小 = `i32` + `List` 的大小，而 `List` 的大小又包含 `Cons`……无穷。编译器甚至直接告诉你要加 `Box`、`Rc` 或 `&`。

#### 得到已知大小的递归类型（Getting a Recursive Type with a Known Size）

`Box<List>` 是一个指针，大小固定，递归就被「间接层」切断了：

```rust
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

fn main() {
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("{list:?}");
}
// 输出: Cons(1, Cons(2, Cons(3, Nil)))
```

`Cons` 现在是 `i32` + 一个指针；`Nil` 不占额外空间。不管链表多长，**`List` 值本身永远一样大**，后面的节点都在堆上：

```text
── [2] List 的大小不随长度变化 ──
    size_of::<List>() = 16 字节（i32 + Box 指针 + 标签，对齐后）
    short 与 list 的 size_of_val 相同：16 / 16
```

`Box` 只提供「间接」和「堆分配」，除此之外没有任何特殊能力（比如下一节讲的 `Rc` 的计数、`RefCell` 的借用检查）。它实现了 `Deref` 和 `Drop`，所以才算智能指针。

`c15_cons_list` 还演示了同样的 `Box` 模式在**表达式树**上的应用：

```rust
enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}
use Expr::{Add, Mul, Num};

fn eval(e: &Expr) -> f64 {
    match e {
        Num(n) => *n,
        Add(a, b) => eval(a) + eval(b), // a 是 &Box<Expr>，自动解引用成 &Expr
        Mul(a, b) => eval(a) * eval(b),
    }
}

fn main() {
    // (1 + 2) * 4
    let e = Mul(Box::new(Add(Box::new(Num(1.0)), Box::new(Num(2.0)))), Box::new(Num(4.0)));
    println!("{}", eval(&e));
}
// 输出: 12
```

> 🧠 对比：Swift 里等价写法是 `indirect enum Expr { case num(Double); case add(Expr, Expr) }`，`indirect` 关键字就是让编译器自动给你装箱。Rust 要你手写 `Box`，好处是**装箱的位置完全由你控制**（只在需要的地方付钱）。

> ⚠️ 坑：很长的 `Box` 链（上万节点）在默认的**递归 drop** 下会栈溢出：释放头节点要先释放 `next`，`next` 又要释放它的 `next`……每层一个栈帧。`c15_cons_list` 的步骤 5 演示了手写迭代 `Drop`（`take()` 一个一个摘）来解决：

```rust
struct Node {
    #[allow(dead_code)]
    val: u32,
    next: Option<Box<Node>>,
}

struct Stack {
    head: Option<Box<Node>>,
}

impl Drop for Stack {
    fn drop(&mut self) {
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take(); // 先把下一个摘走，当前节点销毁时 next 已经是 None，不再递归
        }
    }
}

fn main() {
    let mut s = Stack { head: None };
    for i in 0..1_000_000 {
        let old = s.head.take();
        s.head = Some(Box::new(Node { val: i, next: old }));
    }
    drop(s); // 一百万个节点，不会栈溢出
}
```

我实测：同样的链表**不写**这个 `Drop`，在 debug 构建里一百万节点会 `thread 'main' has overflowed its stack`。

### 模式匹配穿过 Box

匹配 `Box` 里面的东西，需要先解引用。常见写法是 `&**x`（`x: &Box<T>` → `**x: T` → 再 `&` 取引用，不搬走）：

```rust
enum Expr {
    Num(i32),
    Add(Box<Expr>, Box<Expr>),
}
use Expr::{Add, Num};

fn main() {
    let e = Add(Box::new(Num(1)), Box::new(Num(2)));
    if let Add(left, _) = &e {
        match &**left {
            Num(n) => println!("左边是常量 {n}"),
            Add(..) => println!("左边又是加法"),
        }
    }
}
// 输出: 左边是常量 1
```

（直接在模式里匹配 `Box` 的「box 模式」一直没稳定。）

### `Box<dyn Trait>`：trait 对象

`Box` 的第三种用途：**只关心「能做什么」，不关心「是什么」**。

```rust
trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
}

struct Circle(f64);
struct Rect(f64, f64);

impl Shape for Circle {
    fn area(&self) -> f64 { std::f64::consts::PI * self.0 * self.0 }
    fn name(&self) -> String { "圆".into() }
}
impl Shape for Rect {
    fn area(&self) -> f64 { self.0 * self.1 }
    fn name(&self) -> String { "矩形".into() }
}

// 返回类型在编译期不确定：只能 Box<dyn Trait>（或 enum / impl Trait 单一类型）
fn make_shape(kind: &str) -> Box<dyn Shape> {
    match kind {
        "circle" => Box::new(Circle(1.0)),
        _ => Box::new(Rect(2.0, 3.0)),
    }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![make_shape("circle"), make_shape("rect")];
    for s in &shapes {
        println!("{}：面积 {:.2}", s.name(), s.area());
    }
}
// 输出:
// 圆：面积 3.14
// 矩形：面积 6.00
```

**为什么必须有 `Box`？** `dyn Shape` 是动态大小类型（DST），`Circle` 占 8 字节、`Rect` 占 16 字节，编译器不知道 `dyn Shape` 到底多大，所以不能直接放进 `Vec`、不能作为局部变量、不能作为返回值：

```rust,compile_fail,E0277
trait Shape { fn area(&self) -> f64; }
fn main() {
    let v: Vec<dyn Shape> = Vec::new();
}
```

```text
error[E0277]: the size for values of type `dyn Shape` cannot be known at compilation time
 --> e11_vec_dyn.rs:3:12
  |
3 |     let v: Vec<dyn Shape> = Vec::new();
  |            ^^^^^^^^^^^^^^ doesn't have a size known at compile-time
  |
  = help: the trait `Sized` is not implemented for `dyn Shape`
```

```rust,compile_fail,E0746
trait T {}
struct A;
impl T for A {}
fn f() -> dyn T { A }
fn main() {}
```

```text
error[E0746]: return type cannot be a trait object without pointer indirection
 --> e35_dyn_no_box_return.rs:3:11
  |
3 | fn f() -> dyn T { A }
  |           ^^^^^ doesn't have a size known at compile-time
  |
help: consider returning an `impl Trait` instead of a `dyn Trait`
help: alternatively, box the return type, and wrap all of the returned values in `Box::new`
```

#### 胖指针（fat pointer）：`Box<dyn Trait>` 里到底装了什么

`Box<dyn Shape>` 是**两个指针**：一个指向数据，一个指向**虚表**（vtable，里面是 `area`、`name`、`drop`、size、align 的函数指针和元数据）。所以它是 16 字节。方法调用通过 vtable 间接跳转，叫**动态分发**（dynamic dispatch）。

```text
── [2] 胖指针的大小 ──
    Box<i32>            = 8 字节（瘦指针）
    Box<dyn Shape>      = 16 字节（数据指针 + vtable 指针）
    &dyn Shape          = 16 字节
    &[i32]              = 16 字节（指针 + 长度）
    Box<[i32]>          = 16 字节
    Vec<i32>            = 24 字节（指针 + 长度 + 容量）
    Box<dyn Fn(i32)->i32> = 16 字节
    Box<dyn Debug + Send> = 16 字节（Send 是标记，不增加指针）
    Circle / Rect / Unit 本身 = 8 / 16 / 0 字节（所以 dyn 的大小在运行时才知道）
```

`Box<dyn Trait>` 被释放时，也是通过 vtable 里的 `drop` 条目找到**真实类型**的析构函数。运行 `c15_box_dyn_trait` 的步骤 3 可以看到每个元素按各自类型正确销毁。

#### dyn 兼容（dyn compatibility，旧称对象安全 object safety）

不是所有 trait 都能做成 `dyn Trait`。大致规则（官方 Reference 有完整列表）：

- 方法里不能有泛型类型参数（编译器没法为无限多个实例化都放进 vtable）
- 方法不能返回 `Self`（擦除类型后不知道返回什么）
- trait 不能要求 `Self: Sized`（比如继承 `Clone`，因为 `Clone::clone` 返回 `Self`）

```rust,compile_fail,E0038
trait Shape {
    fn scale<T>(&self, t: T);
}
struct C;
impl Shape for C {
    fn scale<T>(&self, _t: T) {}
}
fn main() {
    let v: Vec<Box<dyn Shape>> = vec![Box::new(C)];
}
```

```text
error[E0038]: the trait `Shape` is not dyn compatible
 --> e10_dyn_generic.rs:5:24
  |
5 |     let v: Vec<Box<dyn Shape>> = vec![Box::new(C)];
  |                        ^^^^^ `Shape` is not dyn compatible
  |
note: for a trait to be dyn compatible it needs to allow building a vtable
 --> e10_dyn_generic.rs:1:18
  |
1 | trait Shape { fn scale<T>(&self, t: T); }
  |       -----      ^^^^^ ...because method `scale` has generic type parameters
  |       |
  |       this trait is not dyn compatible...
```

给该方法加上 `where Self: Sized`，这个方法就从 vtable 里排除，trait 又变回 dyn 兼容了（只是不能通过 `dyn` 调用它）。

> 🧠 对比：
> - Swift：`any Protocol`（存在类型）+ 装箱，规则类似（含 `Self` / 关联类型的协议要用 `some` 或 `any` 小心处理）。
> - C++：`unique_ptr<Base>` + `virtual`；Rust 没有继承，vtable 只由 trait 提供。
> - Java：接口引用天然就是 `Box<dyn Interface>` + GC。
> - Go：接口值就是 `(类型指针, 数据指针)` 的胖指针，和 Rust 的 `&dyn Trait` 几乎一样。

> 🛠️ 社区实践：能用 enum 就别用 `Box<dyn Trait>`——闭集合（变体已知）用 enum 更快、可穷尽匹配；开集合（插件、用户扩展）才用 trait 对象。详见 `c18_enum_vs_dyn`。

#### `Box<dyn Fn>` 与 `Box<dyn Error>`

两个最常见的 trait 对象：

```rust
use std::error::Error;

fn parse_and_double(s: &str) -> Result<i32, Box<dyn Error>> {
    let n: i32 = s.trim().parse()?; // ParseIntError 自动转成 Box<dyn Error>
    if n > 1000 {
        return Err("数字太大".into()); // &str 也能转
    }
    Ok(n * 2)
}

fn main() {
    // 不同的闭包类型各不相同，只有装箱才能放进同一个 Vec
    let offset = 100;
    let pipeline: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|x| x + 1),
        Box::new(|x| x * 2),
        Box::new(move |x| x + offset),
    ];
    let out = pipeline.iter().fold(5, |acc, f| f(acc));
    println!("{out}");
    println!("{:?}", parse_and_double("21").unwrap());
    println!("{}", parse_and_double("abc").unwrap_err());
    println!("{}", parse_and_double("5000").unwrap_err());
}
// 输出:
// 112
// 42
// invalid digit found in string
// 数字太大
```

> 🛠️ 社区实践：`Box<dyn Error>` 适合小工具、示例、main；库代码用 `thiserror` 定义具体错误类型，应用代码常用 `anyhow::Error`（它内部就是一个更高级的 `Box<dyn Error + Send + Sync>`）。详见 [ch09-error-handling.md](ch09-error-handling.md)。

### `Box::leak`：故意泄漏，换 `&'static mut`

```rust
fn leak_config(name: &str) -> &'static mut Vec<String> {
    let boxed = Box::new(vec![format!("config:{name}")]);
    Box::leak(boxed) // 放弃所有权，永远不释放，返回 &'static mut
}

fn main() {
    let cfg = leak_config("app");
    cfg.push("debug=true".to_string());
    println!("{cfg:?}");
    let shared: &'static Vec<String> = cfg; // 降级成共享引用，可随意复制
    let a = shared;
    let b = shared;
    assert!(std::ptr::eq(a, b));
}
// 输出: ["config:app", "debug=true"]
```

用途：进程生命周期内只初始化一次的全局数据（配置、字符串 interner、需要 `'static` 引用的第三方 API）。**泄漏在 Rust 里是安全的**（见 15.3 的 `mem::forget`），只是内存直到进程退出都不释放。不要在循环里 leak。

> 🔍 想不起名字时：想要「把 `String` / `Vec` 变成 `&'static str` / `&'static [T]`」→ `Box::leak(s.into_boxed_str())` / `Box::leak(v.into_boxed_slice())`；或者用 `LazyLock`、`OnceLock`（见 15.8）。

### `Box<[T]>` 与 `Box<str>`：「不会再长」的容器

```rust
fn main() {
    let v = vec![1, 2, 3, 4, 5];
    let bs: Box<[i32]> = v.into_boxed_slice(); // 丢掉多余容量
    assert_eq!(bs.len(), 5);
    let back: Vec<i32> = bs.into_vec();        // 零成本转回 Vec
    assert_eq!(back, [1, 2, 3, 4, 5]);

    let s = String::from("hello");
    let bstr: Box<str> = s.into_boxed_str();   // String → Box<str>
    let lit: Box<str> = "字面量".into();
    println!("{bstr} {lit}");

    let arr: Box<[i32]> = Box::new([10, 20, 30]); // Box<[i32; 3]> 经「未定长转换」变 Box<[i32]>
    println!("{arr:?}");
}
// 输出:
// hello 字面量
// [10, 20, 30]
```

为什么用？`Vec<T>` 是 24 字节（指针 + 长度 + 容量），`Box<[T]>` 是 16 字节，**没有 capacity 字段**，并且从类型上承诺「不会再增长」。适合装「构造完就不变」的大量小对象（比如 AST 里的字符串）。`Box<str>` 同理。

### 解引用移动：`*b` 把值搬出来（`Box` 独有）

`Box` 是编译器**特殊对待**的类型：`*b` 可以把里面的值**移动**出来，之后 `b` 整个失效，堆内存随之释放。`Rc`、`Vec` 等其他智能指针的 `*` 只给你「位置」，不允许搬出。

```rust
fn main() {
    let boxed = Box::new(String::from("hello"));
    let s: String = *boxed; // 搬出来。boxed 之后不能再用
    println!("{s}");
}
// 输出: hello
```

```rust,compile_fail,E0382
fn main() {
    let boxed = Box::new(String::from("hello"));
    let s = *boxed;
    println!("{boxed}");
}
```

```text
error[E0382]: borrow of moved value: `boxed`
 --> e13_box_moved.rs:4:16
  |
3 |     let s = *boxed;
  |             ------ value moved here
4 |     println!("{boxed}");
  |                ^^^^^ value borrowed here after move
  |
  = note: move occurs because `*boxed` has type `String`, which does not implement the `Copy` trait
```

对比 `Rc`：

```rust,compile_fail,E0507
use std::rc::Rc;
fn main() {
    let r = Rc::new(String::from("x"));
    let s: String = *r;
}
```

```text
error[E0507]: cannot move out of an `Rc`
 --> e12_move_out_rc.rs:4:21
  |
4 |     let s: String = *r;
  |                     ^^ move occurs because value has type `String`, which does not implement the `Copy` trait
  |
help: consider cloning the value if the performance cost is acceptable
```

> 💡 小知识：想从 `Rc` 里把值拿出来，用 `Rc::try_unwrap`（见 15.4）。

> 🧠 对比：这是 Rust 里「编译器魔法」最大的一处：`*b` 对 `Box` 是**内建**的解引用，不是调用 `Deref::deref`；其他类型的 `*x` 都等价于 `*Deref::deref(&x)`。


## 15.2 `Deref`：把智能指针当引用用

实现 `Deref` trait 后，你可以自定义 `*`（**解引用运算符**，dereference operator）的行为，让智能指针的**使用方式和普通引用一样**。这样同一份代码既能处理引用，也能处理智能指针。

### 顺着引用找到值（Following the Reference to the Value）

普通引用是一种指针，指向别处的值。`*` 顺着指针走到值：

```rust
fn main() {
    let x = 5;
    let y = &x;
    assert_eq!(5, x);
    assert_eq!(5, *y);
}
```

不写 `*`，比较的是「整数」和「整数的引用」，类型不同，没有 `PartialEq` 实现：

```rust,compile_fail,E0277
fn main() {
    let x = 5;
    let y = &x;
    assert_eq!(5, y);
}
```

```text
error[E0277]: can't compare `{integer}` with `&{integer}`
 --> g1.rs:4:5
  |
4 |     assert_eq!(5, y);
  |     ^^^^^^^^^^^^^^^^ no implementation for `{integer} == &{integer}`
  |
  = help: the trait `PartialEq<&{integer}>` is not implemented for `{integer}`
```

### 像引用一样使用 `Box<T>`（Using `Box<T>` Like a Reference）

上面的 `&x` 换成 `Box::new(x)`，`*` 用法完全不变：

```rust
fn main() {
    let x = 5;
    let y = Box::new(x); // y 指向 x 的一份拷贝（堆上）
    assert_eq!(5, x);
    assert_eq!(5, *y);
}
```

区别：引用 `y` 指向 `x` 本身；`Box` 的 `y` 指向堆上**拷贝**出来的值。

### 自己定义智能指针（Defining Our Own Smart Pointer）

写一个 `MyBox<T>`（元组结构体，装一个 `T`；它没有真的放堆上，只为演示 `Deref`）：

```rust,compile_fail,E0614
struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

fn main() {
    let x = 5;
    let y = MyBox::new(x);
    assert_eq!(5, x);
    assert_eq!(5, *y);
}
```

```text
error[E0614]: type `MyBox<{integer}>` cannot be dereferenced
 --> e03_no_deref.rs:4:19
  |
4 |     assert_eq!(5, *y);
  |                   ^^ can't be dereferenced
```

`MyBox` 没有实现 `Deref`，编译器不知道 `*` 怎么走。

### 实现 `Deref` trait（Implementing the Deref Trait）

```rust
use std::ops::Deref;

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;              // 关联类型：解引用之后得到什么

    fn deref(&self) -> &Self::Target {
        &self.0                    // 返回的是引用，不是值
    }
}

fn main() {
    let x = 5;
    let y = MyBox::new(x);
    assert_eq!(5, x);
    assert_eq!(5, *y);             // 实际执行的是 *(y.deref())
}
```

- `type Target = T;`：**关联类型**（associated type），声明解引用后的类型。（第 10/20 章会细讲。）
- `deref` 返回 `&Self::Target`：**一个引用，而不是值本身**。如果返回值本身，所有权就会从 `self` 搬走，那不是我们想要的。
- `*y` 在编译期被改写成 `*(y.deref())`：`deref()` 返回 `&T`，外面那层 `*` 是普通引用的解引用。**只调用一次，不会无限递归。**

运行 `c15_deref_mybox` 的步骤 1，我在 `deref` 里打印了一句话，能亲眼看到 `*m` 调用了 `deref`：

```text
── [1] 普通引用 vs Box vs MyBox ──
    准备执行 *m：
      (deref 被调用)
    三种 * 都得到 5
      (deref 被调用)
    手动展开：*(m.deref()) = 5
```

> 💡 小知识：`Box<T>` 的 `*` 是编译器内建的（所以能把值搬出来，见 15.1 末尾）；其他智能指针（`Rc`、`Vec`、`String`、你自己的类型）走 `Deref::deref`，只能得到引用。

### 函数和方法中的隐式 deref 强制转换（Implicit Deref Coercions with Functions and Methods）

**deref 强制转换**（deref coercion）：当类型 `T` 实现了 `Deref<Target = U>`，编译器会在**参数位置**自动把 `&T` 转成 `&U`，必要时一路转下去，直到类型匹配。这是编译期完成的，**零运行时开销**。

```rust
use std::ops::Deref;

struct MyBox<T>(T);
impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> { MyBox(x) }
}
impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}

fn hello(name: &str) {
    println!("Hello, {name}!");
}

fn main() {
    let m = MyBox::new(String::from("Rust"));
    hello(&m);                  // &MyBox<String> → &String → &str，编译器自动推出来
    hello(&(*m)[..]);           // 没有 deref 强制转换，你得这么写
}
// 输出:
// Hello, Rust!
// Hello, Rust!
```

转换链：`&MyBox<String>` →（`MyBox` 的 `Deref`）→ `&String` →（标准库给 `String` 实现的 `Deref<Target = str>`）→ `&str`。

链可以很长：

```rust
use std::rc::Rc;

fn hello(name: &str) { println!("Hello, {name}!"); }

fn main() {
    let deep: Rc<Box<String>> = Rc::new(Box::new(String::from("deep")));
    hello(&deep);               // Rc<Box<String>> → Box<String> → String → str，三次 deref
    println!("{}", deep.len()); // 方法调用也沿链查找
}
// 输出:
// Hello, deep!
// 4
```

> ⚠️ 坑：deref 强制转换**只作用于引用**。传值（不带 `&`）就报错：

```rust,compile_fail,E0308
use std::ops::Deref;
struct MyBox<T>(T);
impl<T> Deref for MyBox<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
fn hello(name: &str) { println!("{name}"); }
fn main() {
    let m = MyBox(String::from("a"));
    hello(m);
}
```

```text
error[E0308]: mismatched types
 --> e29_value_not_ref.rs:7:11
  |
7 |     hello(m);
  |     ----- ^ expected `&str`, found `MyBox<String>`
  |     |
  |     arguments to this function are incorrect
  |
help: consider borrowing here
  |
7 |     hello(&m);
  |           +
```

#### 方法调用的「自动解引用」（auto-deref）

和 deref 强制转换相关但不是一回事：写 `x.method()` 时，编译器会按顺序尝试接收者类型 `T`、`&T`、`&mut T`；找不到就把 `T` 沿 `Deref` 走一步，再重复。所以 `Rc<Box<String>>` 能直接 `.len()`，`Box<dyn Trait>` 能直接调用 trait 方法。你看不到它，但它是 Rust 里**不需要 C 那样的 `->` 运算符**的原因。

> 🧠 对比：
> - C / C++：访问指针成员要区分 `.` 和 `->`；Rust 全部写 `.`，编译器自动解引用。
> - Swift：没有显式解引用；`class` 引用直接 `.` 访问。
> - C++ 的 `operator*` / `operator->` 重载 ≈ Rust 的 `Deref`；但 Rust 的版本带借用检查（返回引用，生命周期绑在 `self` 上）。

### deref 强制转换与可变性（Handling Deref Coercion with Mutable References）

`Deref` 管不可变引用，**`DerefMut`** 管可变引用。编译器在三种情况下做 deref 强制转换：

| 从 | 到 | 条件 |
|---|---|---|
| `&T` | `&U` | `T: Deref<Target = U>` |
| `&mut T` | `&mut U` | `T: DerefMut<Target = U>` |
| `&mut T` | `&U` | `T: Deref<Target = U>` |

前两条很直观。第三条：**可变引用可以降级为不可变引用**（可变引用是唯一的，降级总是安全的）。**反过来不行**：不可变引用不可能变成可变引用，因为那等于允许别人在你读的时候改，破坏借用规则。

```rust
use std::ops::{Deref, DerefMut};

struct MyBox<T>(T);
impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut T { &mut self.0 }
}

fn shout(text: &mut String) { text.push('!'); }
fn first_item(xs: &[i32]) -> Option<&i32> { xs.first() }

fn main() {
    let mut owned = MyBox(String::from("hi"));
    shout(&mut owned);                       // &mut MyBox<String> → &mut String（规则 2）
    shout(&mut owned);
    println!("{}", *owned);

    let mut words = MyBox(vec![3, 1, 2]);
    let f = first_item(&mut words);          // &mut MyBox<Vec<i32>> → &Vec<i32> → &[i32]（规则 3）
    println!("{f:?}");

    let mut counter = MyBox(1);
    *counter += 10;                          // 赋值需要 DerefMut
    println!("{}", *counter);
}
// 输出:
// hi!!
// Some(3)
// 11
```

只实现 `Deref` 不实现 `DerefMut`，就不能修改：

```rust,compile_fail,E0596
use std::ops::Deref;
struct MyBox<T>(T);
impl<T> Deref for MyBox<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
fn shout(s: &mut String) { s.push('!'); }
fn main() {
    let mut m = MyBox(String::from("a"));
    shout(&mut m);
}
```

```text
error[E0596]: cannot borrow data in dereference of `MyBox<String>` as mutable
 --> e28_only_deref_mut.rs:7:11
  |
7 |     shout(&mut m);
  |           ^^^^^^ cannot borrow as mutable
  |
  = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `MyBox<String>`
```

`Rc` 就是典型的「只有 Deref，没有 DerefMut」：

```rust,compile_fail,E0594
use std::rc::Rc;
fn main() {
    let r = Rc::new(5);
    *r += 1;
}
```

```text
error[E0594]: cannot assign to data in an `Rc`
 --> e07_rc_assign.rs:4:5
  |
4 |     *r += 1;
  |     ^^^^^^^ cannot assign
  |
  = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Rc<i32>`
```

这正是下一章要用 `RefCell` 的原因。

### `Deref`、`AsRef`、`Borrow`：三兄弟怎么分

这三个 trait 都能「从 `T` 看到某个 `U`」，但**意图和使用场合完全不同**。这是 Rust 里最容易混的一组。运行 `c15_deref_asref_borrow` 能一次看完。

| | `Deref` / `DerefMut` | `AsRef<U>` / `AsMut<U>` | `Borrow<U>` / `BorrowMut<U>` |
|---|---|---|---|
| 意图 | 「我就是个指针」 | 「我能便宜地**借出**一个 `&U`」 | 「我借出的 `&U` 与我**等价**（Eq/Ord/Hash 一致）」 |
| 触发方式 | **隐式**（`*`、deref 强制转换、方法自动解引用） | **显式**（`.as_ref()`） | 显式（`.borrow()`），主要给泛型容器用 |
| 一个类型能实现几个 | 只能一个 `Target` | 可以多个 `AsRef<X>` | 可以多个 `Borrow<X>` |
| 典型使用者 | 智能指针 | API 参数：`impl AsRef<str>` / `AsRef<Path>` | `HashMap::get`、`BTreeMap::get` |

**写 API 时用 `AsRef`：让调用者传各种「像 `str` 的东西」**

```rust
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

fn greet(name: impl AsRef<str>) -> String {
    format!("你好，{}！", name.as_ref())
}

fn file_ext(p: impl AsRef<Path>) -> Option<String> {
    p.as_ref().extension().and_then(OsStr::to_str).map(str::to_owned)
}

fn main() {
    let owned = String::from("小明");
    println!("{}", greet(&owned));            // &String
    println!("{}", greet(owned.clone()));     // String
    println!("{}", greet("小红"));            // &str
    let boxed: Box<str> = "小刚".into();
    println!("{}", greet(boxed));             // Box<str>

    println!("{:?}", file_ext("a/b/c.txt"));                    // &str
    println!("{:?}", file_ext(String::from("x.tar.gz")));       // String
    println!("{:?}", file_ext(PathBuf::from("/tmp/photo.jpeg"))); // PathBuf
    println!("{:?}", file_ext(Path::new("Makefile")));          // &Path
}
// 输出:
// 你好，小明！
// 你好，小明！
// 你好，小红！
// 你好，小刚！
// Some("txt")
// Some("gz")
// Some("jpeg")
// None
```

> 🛠️ 社区实践：标准库的 `std::fs::read_to_string(path: impl AsRef<Path>)`、`File::open`、`Command::arg(impl AsRef<OsStr>)` 都是这个写法。**自己写公共函数，参数要 `&str` / `&Path` 时，先想想要不要放宽成 `impl AsRef<..>`**（代价：泛型实例化，函数体里要 `.as_ref()` 一次；如果函数很大，把真正的逻辑放进一个接收 `&str` 的内部函数，避免代码膨胀）。

**只有指针才实现 `Deref`**。给新类型（newtype）加 `Deref` 要慎重：

```rust
use std::ops::Deref;

struct Name(String);
impl Deref for Name {
    type Target = str;
    fn deref(&self) -> &str { &self.0 }
}
impl AsRef<str> for Name {                     // Deref 与 AsRef 并存很常见
    fn as_ref(&self) -> &str { &self.0 }
}

fn takes_str(s: &str) -> usize { s.len() }

fn main() {
    let name = Name("Ferris".into());
    println!("{}", name.len());                // Deref：直接用 str 的方法
    println!("{}", takes_str(&name));          // Deref 强制转换
    println!("{}", name.as_ref());             // AsRef：显式
}
// 输出:
// 6
// 6
// Ferris
```

**`Borrow`：`HashMap<String, V>` 为什么能用 `&str` 查**

```rust
use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<String, i32> = HashMap::new();
    stock.insert("apple".to_string(), 5);
    // get 的签名：fn get<Q>(&self, k: &Q) where K: Borrow<Q>, Q: Hash + Eq + ?Sized
    println!("{:?}", stock.get("apple"));                 // 用 &str 查 String 的 key，不用先分配 String
    println!("{:?}", stock.get(&String::from("apple")));  // 用 &String 也行
}
// 输出:
// Some(5)
// Some(5)
```

因为 `String: Borrow<str>`，并且 `String` 与 `str` 的 `Hash` / `Eq` **行为完全一致**。`Borrow` 比 `AsRef` 多这一条**契约**：`x.borrow()` 与 `x` 的 `Eq` / `Ord` / `Hash` 必须一致。`AsRef` 没有这个要求，所以**不能**拿 `AsRef` 来做 `HashMap` 查询。

违反契约会怎样？`c15_deref_asref_borrow` 的步骤 5 构造了一个「不区分大小写」的 key，却给它实现 `Borrow<str>`：

```text
── [5] 违反 Borrow 契约：Hash / Eq 必须与被借出的类型一致 ──
    用 CaseInsensitive("HELLO") 查：Some(1)（自洽，查得到）
    用 "Hello" 查：None（哈希按小写算，与 str 的哈希对不上）
    用 "hello" 查：None（哈希碰巧对上了，但 str 相等性区分大小写，比较失败）
```

编译器不拦你，错误只在运行时表现为「查不到」。

> ⚠️ 坑：没有 `Borrow<str>` 实现的自定义 key，用 `&str` 查会报 **E0308**（expected `&K`, found `&str`），而不是你可能预期的 trait 约束报错（因为 `K: Borrow<Q>` 只有 `Q = K` 一个候选，类型推断直接定下了 `Q`）。

> ⚠️ 坑：同一个类型实现多个 `AsRef<X>` 后，`m.as_ref()` 的类型推断会歧义，报 **E0283**（type annotations needed），要写 `AsRef::<f64>::as_ref(&m)` 或给结果加类型注解。

**`ToOwned`：`Borrow` 的反方向**：`&str → String`、`&[T] → Vec<T>`、`&Path → PathBuf`。`Cow` 就建立在 `Borrow + ToOwned` 之上（见 15.8）。

**怎么选**：

- 我是个指针/包装，希望被当成 `T` 来用 → `Deref`
- 写 API，让调用者传多种「像 `str` 的东西」→ 参数 `impl AsRef<str>`
- 实现容器的 `get` / `contains`，想接受借来的形式 → `K: Borrow<Q>`
- 要**消耗**输入构造新值 → `From` / `Into`

### `Deref` 多态是反模式（Deref polymorphism anti-pattern）

写 `Dog { animal: Animal }`，再 `impl Deref for Dog { type Target = Animal }`，`dog.speak()` 就能调到 `Animal::speak`，像继承。**不要这么做**：

```rust
use std::ops::Deref;

struct Animal { name: String }
impl Animal {
    fn speak(&self) -> String { format!("{} 在叫", self.name) }
}

struct Dog { animal: Animal }
impl Deref for Dog {
    type Target = Animal;
    fn deref(&self) -> &Animal { &self.animal }
}
impl Dog {
    // 看起来像「重写」，但没有任何多态
    fn speak(&self) -> String { format!("{} 汪汪", self.animal.name) }
}

fn animal_speak(a: &Animal) -> String { a.speak() }

fn main() {
    let d = Dog { animal: Animal { name: "旺财".into() } };
    println!("{}", d.speak());          // Dog 自己的
    println!("{}", animal_speak(&d));   // &Dog → &Animal（deref 强制转换），调到的永远是 Animal::speak
}
// 输出:
// 旺财 汪汪
// 旺财 在叫
```

第二行证明了：**这不是继承，没有虚函数**。`Deref` 是为「指针」设计的，用它模拟继承会让方法解析变得意外（被「继承」的方法太多、遮蔽规则不直观）、让 API 难以演进，社区公认是反模式（Rust API Guidelines 里的 `C-DEREF`：只为智能指针实现 `Deref`）。

> 🛠️ 社区实践：想复用代码，用 **trait + 组合**；想「转发」一堆方法，写 `AsRef` / 手写委托 / 用 `delegate` 之类的宏 crate；想让 newtype 能被当成 `&str` 用，实现 `AsRef<str>` 和 `Borrow<str>`（并保证契约），不要 `Deref`。

> 🔍 想不起名字时：「解引用强制转换」= deref coercion；「自动解引用」= auto-deref；「像继承」→ Deref polymorphism（反模式）；「函数参数既接受 `&String` 又接受 `&str`」→ deref 强制转换；「参数既接受 `String` 又接受 `&str`」→ `impl AsRef<str>` / `impl Into<String>`。


## 15.3 `Drop` trait：离开作用域时自动清理

`Drop` 让你定制**值离开作用域时运行的代码**：释放内存、关文件、解锁、断开网络连接。写 `Drop` 之前没有人要求你手动 `free` / `close` / `unlock`，这就是 **RAII**（Resource Acquisition Is Initialization，资源获取即初始化）。

```rust
struct CustomSmartPointer {
    data: String,
}

impl Drop for CustomSmartPointer {
    fn drop(&mut self) {
        println!("Dropping CustomSmartPointer with data `{}`!", self.data);
    }
}

fn main() {
    let _c = CustomSmartPointer { data: String::from("my stuff") };
    let _d = CustomSmartPointer { data: String::from("other stuff") };
    println!("CustomSmartPointers created.");
}
// 输出:
// CustomSmartPointers created.
// Dropping CustomSmartPointer with data `other stuff`!
// Dropping CustomSmartPointer with data `my stuff`!
```

`Drop` 在 prelude 里，不用 `use`。变量按**声明的逆序**销毁（`_d` 先于 `_c`）。`drop(&mut self)` 接收的是 `&mut self`，所以此时字段都还能访问。

> 🧠 对比：
> - **C++**：`Drop` ≈ 析构函数 `~T()`。Rust 的版本你**不可能忘记调用，也不可能重复调用**（编译器保证）。
> - **Swift**：`class` 的 `deinit`。区别：Swift `deinit` 时机取决于 ARC 计数归零；`struct` 没有 `deinit`（Swift 5.9 起非可复制类型 `~Copyable` 才有）。Rust 的 `struct`、`enum` 都能 `Drop`，而且时机是**静态可预测的作用域结束**。
> - **ObjC**：`dealloc`；ARC 之前要手动 `[super dealloc]`，Rust 里字段会自动销毁，不用你调父类。
> - **Java**：`finalize()`（已废弃）不保证时机；要用 `try-with-resources`（`AutoCloseable`）。Rust 的 `Drop` 就是每个变量自带的 try-with-resources。
> - **Python**：`__del__` 不可靠；`with` 语句 + `__exit__` 才是正路。Rust 不需要 `with`。
> - **Go**：`defer`。区别：`defer` 是函数级的，`Drop` 是变量级的、可以绑在任意值上。

### 通过 `std::mem::drop` 提前释放（Dropping a Value Early with std::mem::drop）

有时想**提前**清理，比如提前释放一把锁。**不能直接调用 `drop` 方法**：

```rust,compile_fail,E0040
struct S;
impl Drop for S {
    fn drop(&mut self) { println!("drop"); }
}
fn main() {
    let s = S;
    s.drop();
}
```

```text
error[E0040]: explicit use of destructor method
 --> e04_explicit_drop.rs:5:7
  |
5 |     s.drop();
  |       ^^^^ explicit destructor calls not allowed
  |
help: consider using `drop` function
  |
5 -     s.drop();
5 +     drop(s);
  |
```

原因：作用域结束时 Rust 还会再调一次 `drop`，会变成 **double free**（重复释放）。用 prelude 里的 `drop` 函数（即 `std::mem::drop`）：

```rust
struct CustomSmartPointer { data: String }
impl Drop for CustomSmartPointer {
    fn drop(&mut self) {
        println!("Dropping CustomSmartPointer with data `{}`!", self.data);
    }
}

fn main() {
    let c = CustomSmartPointer { data: String::from("some data") };
    println!("CustomSmartPointer created.");
    drop(c);                                        // 提前释放
    println!("CustomSmartPointer dropped before the end of main.");
}
// 输出:
// CustomSmartPointer created.
// Dropping CustomSmartPointer with data `some data`!
// CustomSmartPointer dropped before the end of main.
```

`std::mem::drop` 的实现就是一行：`pub fn drop<T>(_x: T) {}`。它接收**所有权**，函数结束时参数离开作用域被销毁。之后再用 `c` 就是「使用已移动的值」：

```rust,compile_fail,E0382
fn main() {
    let s = String::from("a");
    drop(s);
    println!("{s}");
}
```

```text
error[E0382]: borrow of moved value: `s`
 --> e27_use_after_drop.rs:4:16
  |
2 |     let s = String::from("a");
  |         - move occurs because `s` has type `String`, which does not implement the `Copy` trait
3 |     drop(s);
  |          - value moved here
4 |     println!("{s}");
  |                ^ value borrowed here after move
```

> 🔍 想不起名字时：「手动释放」「提前销毁」→ `drop(x)`（不是 `x.drop()`）；「释放引用」`drop(&x)` 什么也不做（引用本身是 `Copy`，drop 的是引用的拷贝）；`clippy::drop_non_drop` 会提醒你对没有 Drop 的类型调 `drop`。

### 析构顺序规则大全

这是比官方书多出来的一节，也是面试和排错的常客。运行 `c15_drop_order` 把下面每条都亲眼验证一遍。

| 场景 | 规则 |
|---|---|
| 局部变量 | 按声明的**逆序**销毁（后声明的先销毁） |
| 结构体 | 先执行结构体自己的 `Drop::drop`，然后字段按**声明顺序**销毁 |
| 元组 / 数组 / `Vec` 元素 | 从前到后 |
| 临时值 | 在**语句末尾的分号**处销毁；同一语句里多个临时值按创建的逆序 |
| `let _ = expr;` | **立刻**销毁（`_` 不绑定） |
| `let _x = expr;` | 绑定到 `_x`，活到作用域结束 |
| 遮蔽（shadowing） | **不销毁**旧值，旧值活到作用域结束 |
| 赋值 `x = new` | **立刻**销毁旧值 |
| 被移动的值 | 只在最终所有者那里销毁一次，原变量不再负责 |
| 块尾表达式的临时值 | edition 2024：在局部变量**之前**销毁（2021 是之后） |
| panic 展开 | 栈上已创建的值依然按上述顺序销毁 |

**局部变量逆序、结构体字段正序：**

```rust
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("  - 销毁 {}", self.0); }
}

struct Holder { a: Noisy, b: Noisy, c: Noisy }
impl Drop for Holder {
    fn drop(&mut self) { println!("  - Holder::drop（字段都还活着：{} {} {}）", self.a.0, self.b.0, self.c.0); }
}

fn main() {
    {
        let _a = Noisy("a");
        let _b = Noisy("b");
        let _c = Noisy("c");
    }
    println!("--");
    {
        let _h = Holder { a: Noisy("h.a"), b: Noisy("h.b"), c: Noisy("h.c") };
    }
}
// 输出:
//   - 销毁 c
//   - 销毁 b
//   - 销毁 a
// --
//   - Holder::drop（字段都还活着：h.a h.b h.c）
//   - 销毁 h.a
//   - 销毁 h.b
//   - 销毁 h.c
```

**元组、`Vec` 元素正序，但它们之间（作为局部变量）逆序**（`c15_drop_order` 步骤 3 的真实输出）：

```text
    + 创建 pair.first        ← 结构体 _p
    + 创建 pair.second
    + 创建 tuple.0           ← 元组 _t
    + 创建 tuple.1
    + 创建 vec[0]            ← Vec _v
    + 创建 vec[1]
    + 创建 vec[2]
    - 销毁 vec[0]            ← _v 最后声明，最先销毁；内部从前到后
    - 销毁 vec[1]
    - 销毁 vec[2]
    - 销毁 tuple.0
    - 销毁 tuple.1
    - 销毁 pair.first
    - 销毁 pair.second
```

**临时值、`let _` 与 `let _x`**（步骤 4 的真实输出）：

```text
语句 `make("临时");`：
    + 创建 临时
    - 销毁 临时                 ← 分号处立刻销毁
语句 `let _ = make("下划线");`：
    + 创建 下划线
    - 销毁 下划线               ← 通配符不绑定，立刻销毁
语句 `let _x = make("具名下划线");`：
    + 创建 具名下划线             ← 活到作用域末尾
一条语句里的多个临时值，在分号处按创建的逆序 drop：
    + 创建 t1
    + 创建 t2
    名字长度之和 = 4
    - 销毁 t2
    - 销毁 t1
```

> ⚠️ 坑：**`let _ = guard;` 与 `let _guard = guard;` 完全不同**。前者立刻销毁，守卫形同虚设。这个错太常见，rustc 对 `Mutex` 锁专门加了一个默认 **deny** 的 lint：

```rust,compile_fail
use std::sync::Mutex;
fn main() {
    let m = Mutex::new(1);
    let _ = m.lock().unwrap();
}
```

```text
error: non-binding let on a synchronization lock
 --> v5.rs:4:9
  |
4 |     let _ = m.lock().unwrap();
  |         ^ this lock is not assigned to a binding and is immediately dropped
  |
  = note: `#[deny(let_underscore_lock)]` (part of `#[deny(let_underscore)]`) on by default
help: consider binding to an unused variable to avoid immediately dropping the value
  |
4 |     let _unused = m.lock().unwrap();
  |          ++++++
```

**遮蔽不销毁、赋值立刻销毁**（步骤 5）：

```rust
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("  - 销毁 {}", self.0); }
}

fn main() {
    let x = Noisy("x(旧)");
    let x = Noisy("x(新，遮蔽)");        // 旧 x 仍活着，只是名字被占用
    let mut y = Noisy("y(旧)");
    println!("准备赋值");
    y = Noisy("y(新)");                   // 旧值此刻销毁
    println!("赋值完成");
    let _ = (&x, &y);
}
// 输出:
// 准备赋值
//   - 销毁 y(旧)
// 赋值完成
//   - 销毁 y(新)
//   - 销毁 x(新，遮蔽)
//   - 销毁 x(旧)
```

#### edition 2024：块尾表达式里的临时值

2024 edition 改了一条：**块最后一个表达式（tail expression）里产生的临时值，在块里的局部变量之前销毁**。（2021 及更早是之后销毁，导致临时值持有对局部变量的借用时，会出现「局部变量活得不够长」的怪错误。）

```rust,edition2021,compile_fail,E0597
use std::cell::RefCell;
fn f() -> usize {
    let c = RefCell::new("..");
    c.borrow().len() // 临时 Ref 在 c 之后才销毁，但它借用着 c
}
fn main() { println!("{}", f()); }
```

```text
error[E0597]: `c` does not live long enough
 --> e21_tail_temp.rs:4:5
  |
3 |     let c = RefCell::new("..");
  |         - binding `c` declared here
4 |     c.borrow().len()
  |     ^---------
  |     |
  |     borrowed value does not live long enough
  |     a temporary with access to the borrow is created here ...
5 | }
  | -
  | |
  | `c` dropped here while still borrowed
  | ... and the borrow might be used here, when that temporary is dropped and runs the destructor for type `Ref<'_, &str>`
```

同一份代码在 2024 里直接编译通过：

```rust
use std::cell::RefCell;
fn f() -> usize {
    let c = RefCell::new("..");
    c.borrow().len()
}
fn main() { println!("{}", f()); }
```

我用同一段 `Drop` 打印代码分别以 `--edition 2021` 与 `--edition 2024` 编译验证了顺序：

```text
== 2021                      == 2024
drop local                   drop temp
drop temp                    drop local
```

#### 移动与部分移动

被移动的值只在最终所有者那里销毁一次，不会 double free。**从实现了 `Drop` 的结构体里搬出字段是禁止的**（否则 `drop` 里 `self.field` 就悬空了）：

```rust,compile_fail,E0509
struct N(String);
struct H { first: N }
impl Drop for H { fn drop(&mut self) {} }
fn main() {
    let h = H { first: N("a".into()) };
    let n = h.first;
}
```

```text
error[E0509]: cannot move out of type `H`, which implements the `Drop` trait
 --> e15_move_out_of_drop.rs:6:13
  |
6 |     let n = h.first;
  |             ^^^^^^^
  |             |
  |             cannot move out of here
  |             move occurs because `h.first` has type `N`, which does not implement the `Copy` trait
  |
help: consider borrowing here
```

没有 `Drop` 实现的结构体可以**部分移动**：搬走一个字段，剩下的字段在作用域结束时各自销毁（`c15_drop_order` 步骤 8）。要从有 `Drop` 的类型里拿东西，用 `Option::take()` / `mem::take` / `mem::replace`：

```rust
use std::mem;

fn main() {
    let mut slot = String::from("原来的");
    let old = mem::replace(&mut slot, String::from("换进去的")); // 拿走旧值，同时留下新值
    println!("{old} / {slot}");

    let mut words = vec![String::from("x"), String::from("y")];
    let taken = mem::take(&mut words);   // 留下 Default::default()，即空 Vec
    println!("{words:?} / {taken:?}");

    let mut a = 1;
    let mut b = 2;
    mem::swap(&mut a, &mut b);
    println!("{a} {b}");
}
// 输出:
// 原来的 / 换进去的
// [] / ["x", "y"]
// 2 1
```

> 🛠️ 社区实践：`mem::take` / `mem::replace` / `Option::take` 是 Rust 里「在 `&mut` 后面取走所有权」的三板斧；写链表、状态机（`self.state = match mem::take(&mut self.state) {..}`）无处不在。

#### `Drop` 与 `Copy` 互斥

```rust,compile_fail,E0184
#[derive(Clone, Copy)]
struct S;
impl Drop for S {
    fn drop(&mut self) {}
}
fn main() {}
```

```text
error[E0184]: the trait `Copy` cannot be implemented for this type; the type has a destructor
 --> e05_drop_copy.rs:2:8
  |
1 | #[derive(Clone, Copy)]
  |                 ---- in this derive macro expansion
2 | struct S;
  |        ^ `Copy` not allowed on types with destructors
```

道理：`Copy` 是按位复制，如果允许，复制出来的两份都会在结束时运行 `drop`，等于 double free。

#### `mem::forget`、`ManuallyDrop`：不让 `Drop` 运行

```rust
use std::mem::{self, ManuallyDrop};

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("销毁 {}", self.0); }
}

fn main() {
    mem::forget(Noisy("被 forget 的"));       // 安全！只是不再运行析构，会泄漏

    let mut md = ManuallyDrop::new(Noisy("ManuallyDrop 的"));
    println!("自动解引用：{}", md.0);
    unsafe { ManuallyDrop::drop(&mut md) };   // 手动销毁，只能做一次，所以是 unsafe
    println!("md 离开作用域：什么也不会发生");
}
// 输出:
// 自动解引用：ManuallyDrop 的
// 销毁 ManuallyDrop 的
// md 离开作用域：什么也不会发生
```

`mem::forget` 是**安全函数**。这点和直觉相反，但这是 Rust 有意的设计决定：**内存泄漏不是内存安全问题**（它不会导致未定义行为），引用循环（15.6）、`Box::leak`、`Rc` 循环都是安全代码。Rust 保证的是「没有悬空引用、没有 use-after-free、没有数据竞争」，**不保证不泄漏、不保证 `Drop` 一定运行**。

> ⚠️ 坑：所以**不要把「安全」建立在 `Drop` 一定会运行上**。`mem::forget`、引用循环、`process::exit`、`abort`、`panic = "abort"`、`static` 里的值（永不 drop）都会让 `Drop` 不执行。需要这种保证的 API（比如 scoped threads）要用别的手段（闭包 + 作用域）而不是靠守卫的 `Drop`。

#### panic 展开（unwinding）时的 `Drop`

panic 默认会**展开栈**：沿调用栈往回走，销毁每一层已创建的局部变量。这就是 RAII 守卫（锁、事务、文件）在 panic 时依然能正确清理的原因：

```rust
use std::panic::{self, AssertUnwindSafe};

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("  - 销毁 {}", self.0); }
}

fn main() {
    panic::set_hook(Box::new(|_| println!("  [panic hook] 开始展开"))); // 屏蔽默认输出，让结果干净
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _g1 = Noisy("unwind-1");
        let _g2 = Noisy("unwind-2");
        panic!("故意 panic");
    }));
    println!("catch_unwind 返回 Err：{}", r.is_err());
}
// 输出:
//   [panic hook] 开始展开
//   - 销毁 unwind-2
//   - 销毁 unwind-1
// catch_unwind 返回 Err：true
```

> 💡 小知识：在 `Cargo.toml` 里设置 `[profile.release] panic = "abort"`，panic 直接终止进程，**不展开、不运行任何 `Drop`**，二进制更小。服务端程序要不要这么做要权衡。另外：**在 `Drop` 里 panic，而此时正在因另一个 panic 展开，进程会直接 abort**，所以 `drop` 里尽量不 panic。

### RAII 守卫（RAII guards）与 scope guard

守卫模式 = 创建时「进入」、`Drop` 时「退出」，无论正常返回、`?` 提前返回还是 panic。**标准库到处都是守卫**：

| 类型 | 守卫的是什么 |
|---|---|
| `MutexGuard` / `RwLockReadGuard` / `RwLockWriteGuard` | 锁（销毁时解锁） |
| `Ref` / `RefMut`（`RefCell`） | 运行时借用标记 |
| `File`、`TcpStream` | 文件描述符 / socket（销毁时关闭） |
| `JoinHandle`（不是 join 的守卫，注意：丢弃它**不会**等待线程） | 对线程的句柄 |
| `Box` / `Vec` / `String` | 堆内存本身 |

自己写守卫很简单。`c15_drop_guard` 有四种：计时、缩进、事务、临时文件。**事务守卫**最能体现价值（默认回滚，显式 `commit()` 才算成功）：

```rust
use std::cell::RefCell;

struct Transaction<'a> {
    log: &'a RefCell<Vec<String>>,
    pending: Vec<String>,
    committed: bool,
}

impl<'a> Transaction<'a> {
    fn begin(log: &'a RefCell<Vec<String>>) -> Self {
        println!("BEGIN");
        Transaction { log, pending: Vec::new(), committed: false }
    }
    fn write(&mut self, row: &str) { self.pending.push(row.to_string()); }

    /// commit 消耗 self：提交之后不可能再继续用这个事务
    fn commit(mut self) {
        self.log.borrow_mut().append(&mut self.pending);
        self.committed = true;
        println!("COMMIT");
    }
}

impl Drop for Transaction<'_> {
    fn drop(&mut self) {
        if !self.committed {
            println!("ROLLBACK（丢弃 {} 条未提交的写入）", self.pending.len());
        }
    }
}

fn process(db: &RefCell<Vec<String>>, ok: bool) -> Result<(), String> {
    let mut tx = Transaction::begin(db);
    tx.write("row-1");
    tx.write("row-2");
    if !ok {
        return Err("中途出错".into()); // 提前返回：tx 被 drop → 自动回滚
    }
    tx.commit();
    Ok(())
}

fn main() {
    let db = RefCell::new(Vec::new());
    println!("{:?}", process(&db, true));
    println!("{:?}", process(&db, false));
    println!("最终：{:?}", db.borrow());
}
// 输出:
// BEGIN
// COMMIT
// Ok(())
// BEGIN
// ROLLBACK（丢弃 2 条未提交的写入）
// Err("中途出错")
// 最终：["row-1", "row-2"]
```

> 🛠️ 社区实践：
> - **`scopeguard`** crate：`defer!` 宏和 `guard(value, |v| ...)`，不用为一次性收尾单独写结构体。
> - **`tempfile`** crate：`NamedTempFile` / `TempDir` 就是「临时文件守卫」，生产环境别自己写。
> - **`tracing`** 的 `span.enter()` 返回守卫；`tokio::sync::MutexGuard` 同理。
> - **Drop 里不能返回错误**：`File` 的 `drop` 会忽略关闭失败。要在乎错误（比如数据落盘），提供显式的 `close()` / `flush()` / `sync_all()`，让调用者拿到 `Result`。

> ⚠️ 坑：**守卫必须有名字**。`let _ = guard();` 立刻销毁。`let _guard = ...;` 才会活到作用域结束。

> 🔍 想不起名字时：「作用域退出时执行」→ `Drop` / RAII / scope guard / `defer`（Go）；「析构」→ destructor；「遍历值之后自动关闭」→ Drop；「是否需要 drop」→ `std::mem::needs_drop::<T>()`。


## 15.4 `Rc<T>`：引用计数智能指针

大多数时候所有权是清晰的：一个变量拥有一个值。但有些结构天生需要**多个所有者**：图里的一个节点可能被多条边指向，只有**最后一条边消失**时节点才该被清理。

`Rc<T>`（**R**eference **c**ounting）在堆上的值旁边记一个**引用计数**：每多一个持有者 +1，每少一个 −1，**归零时才释放值**。

> ⚠️ **`Rc<T>` 只能用在单线程。** 它的计数不是原子的，所以不是线程安全的（多线程请用 `Arc<T>`，见 [ch16-concurrency.md](ch16-concurrency.md)）。
>
> 🧠 对比：Swift / ObjC 的 ARC 本质就是自动插入 retain/release 的线程安全 `Arc`；Rust 的 `Rc` 是你手动选择的、更便宜的单线程版本。

### 共享数据（Sharing Data）

官方的场景：两个列表 `b` 和 `c` 共享同一个尾巴 `a`。

```text
b: 3 ─┐
      ├─▶ a: 5 → 10 → Nil
c: 4 ─┘
```

用 `Box` 写：

```rust,compile_fail,E0382
enum List {
    Cons(i32, Box<List>),
    Nil,
}
use List::{Cons, Nil};

fn main() {
    let a = Cons(5, Box::new(Cons(10, Box::new(Nil))));
    let b = Cons(3, Box::new(a));
    let c = Cons(4, Box::new(a));
}
```

```text
error[E0382]: use of moved value: `a`
 --> e02_box_shared.rs:6:30
  |
4 |     let a = Cons(5, Box::new(Cons(10, Box::new(Nil))));
  |         - move occurs because `a` has type `List`, which does not implement the `Copy` trait
5 |     let b = Cons(3, Box::new(a));
  |                              - value moved here
6 |     let c = Cons(4, Box::new(a));
  |                              ^ value used here after move
```

`Box` 是独占所有权，`a` 搬进 `b` 后就没了。改成 `Rc`：

```rust
use std::rc::Rc;

#[allow(dead_code)]
enum List {
    Cons(i32, Rc<List>),
    Nil,
}
use List::{Cons, Nil};

fn main() {
    let a = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));
    let _b = Cons(3, Rc::clone(&a)); // 克隆的是 Rc（计数 +1），不是整个列表
    let _c = Cons(4, Rc::clone(&a));
}
```

用 `Rc::clone(&a)` 而不是 `a.clone()`：两者行为一样，但 **`Rc::clone` 一眼能看出「这只是计数 +1」**，而不是深拷贝。排查性能问题时，你可以扫一遍代码找「深拷贝的 `.clone()`」而忽略 `Rc::clone`。这是社区约定（`Arc::clone` 同理）。

### 克隆增加引用计数（Cloning an Rc<T> Increases the Reference Count）

`Rc::strong_count(&a)` 读取当前强引用数。运行 `c15_rc_basics` 的步骤 1 与 2，真实输出：

```text
── [1] strong_count：clone +1，离开作用域 -1 ──
    创建 a 之后：count = 1
    clone 成 b 之后：count = 2
    内层作用域里再 clone 成 c：count = 3
    c 离开作用域后：count = 2
    drop(b) 之后：count = 1
    现在 drop(a)，计数归零，才会看到真正的释放：
    （drop）共享数据 真正被释放

── [2] 官方例子：两个列表共享同一个尾巴 ──
    创建 tail 后：count = 1
    创建 b 后：count = 2
    创建 c 后：count = 3
    c 离开作用域后：count = 2
```

官方书上的完整例子：

```rust
use std::rc::Rc;

#[allow(dead_code)]
enum List {
    Cons(i32, Rc<List>),
    Nil,
}
use List::{Cons, Nil};

fn main() {
    let a = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));
    println!("创建 a 后，count = {}", Rc::strong_count(&a));
    let _b = Cons(3, Rc::clone(&a));
    println!("创建 b 后，count = {}", Rc::strong_count(&a));
    {
        let _c = Cons(4, Rc::clone(&a));
        println!("创建 c 后，count = {}", Rc::strong_count(&a));
    }
    println!("c 离开作用域后，count = {}", Rc::strong_count(&a));
}
// 输出:
// 创建 a 后，count = 1
// 创建 b 后，count = 2
// 创建 c 后，count = 3
// c 离开作用域后，count = 2
```

`Rc` 的 `Drop` 自动把计数减 1，我们不用手动调。`main` 结束时 `b`、`a` 离开作用域，计数归零，列表才真正释放。

### `Rc` 是只读的

`Rc<T>` 只给你**不可变引用** `&T`（只有 `Deref`，没有 `DerefMut`）。允许多个可变引用同时存在会违反借用规则（数据竞争）：

```rust,compile_fail,E0596
use std::rc::Rc;
fn main() {
    let r = Rc::new(vec![1]);
    r.push(2);
}
```

```text
error[E0596]: cannot borrow data in an `Rc` as mutable
 --> e08_rc_push.rs:4:5
  |
4 |     r.push(2);
  |     ^ cannot borrow as mutable
  |
  = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Rc<Vec<i32>>`
```

要改里面的值，有三条路：独占时 `Rc::get_mut` / 写时克隆 `Rc::make_mut`（下面），或者用 15.5 的 `RefCell`（`Rc<RefCell<T>>`）。

### `Rc` 常用 API 全家福

#### `ptr_eq`：同一份数据，还是值相等？

```rust
use std::rc::Rc;

#[derive(Debug, PartialEq)]
struct Config { name: String, retries: u32 }

fn main() {
    let x = Rc::new(Config { name: "svc".into(), retries: 3 });
    let y = Rc::clone(&x);
    let z = Rc::new(Config { name: "svc".into(), retries: 3 });
    println!("x == y: {}，ptr_eq(x, y): {}", x == y, Rc::ptr_eq(&x, &y));
    println!("x == z: {}，ptr_eq(x, z): {}", x == z, Rc::ptr_eq(&x, &z));
}
// 输出:
// x == y: true，ptr_eq(x, y): true
// x == z: true，ptr_eq(x, z): false
```

`==` 比较的是**内容**（`Rc<T>` 的 `PartialEq` 转发给 `T`）；`Rc::ptr_eq` 比较**是不是同一份堆数据**。

#### `try_unwrap` / `into_inner` / `get_mut`：什么时候能拿回所有权

```rust
use std::rc::Rc;

fn main() {
    let shared = Rc::new(String::from("data"));
    let other = Rc::clone(&shared);

    // 还有别的持有者：try_unwrap 失败，原来的 Rc 原封不动还给你
    let mut shared = match Rc::try_unwrap(shared) {
        Ok(_) => unreachable!(),
        Err(back) => back,
    };
    println!("get_mut 可用？{}", Rc::get_mut(&mut shared).is_some()); // count = 2：不是唯一所有者

    drop(other);
    if let Some(s) = Rc::get_mut(&mut shared) {  // 唯一所有者：给 &mut T
        s.push_str("+edited");
    }
    let s: String = Rc::try_unwrap(shared).expect("计数为 1，应该成功"); // 拿回 String
    println!("{s}");

    // Rc::into_inner：与 try_unwrap(rc).ok() 类似；
    // 当多个位置同时丢弃最后两个引用时，保证至少一个能拿到值
    let solo = Rc::new(7);
    let dup = Rc::clone(&solo);
    println!("{:?}", Rc::into_inner(solo)); // 还有 dup：None（但 solo 这个引用被消耗了）
    println!("{:?}", Rc::into_inner(dup));  // 现在 dup 是最后一个：Some(7)
}
// 输出:
// get_mut 可用？false
// data+edited
// None
// Some(7)
```

#### `make_mut`：写时克隆（clone-on-write）

`Rc::make_mut(&mut rc)`：如果**只有你**持有，原地修改；如果有别人共享，**先克隆一份数据给自己，再修改**，别人看到的不变。要求 `T: Clone`。

```rust
use std::rc::Rc;

#[derive(Debug, Clone)]
struct Config { name: String, retries: u32 }

fn main() {
    let mut a = Rc::new(Config { name: "base".into(), retries: 1 });
    let b = Rc::clone(&a);
    println!("改之前：ptr_eq = {}", Rc::ptr_eq(&a, &b));

    Rc::make_mut(&mut a).retries = 99; // 有人共享 → 克隆一份给 a，再改
    println!("{a:?}\n{b:?}");
    println!("改之后：ptr_eq = {}，b 的 count = {}", Rc::ptr_eq(&a, &b), Rc::strong_count(&b));

    Rc::make_mut(&mut a).retries += 1; // 现在独占：原地改，不再克隆
    println!("{}", a.retries);
}
// 输出:
// 改之前：ptr_eq = true
// Config { name: "base", retries: 99 }
// Config { name: "base", retries: 1 }
// 改之后：ptr_eq = false，b 的 count = 1
// 100
```

> 🛠️ 社区实践：`Rc::make_mut` / `Arc::make_mut` 是「**持久化 / 不可变共享快照**」的常用手法：很多读者共享一份配置，写者想改就 `make_mut`，读者看到的旧快照不受影响。GUI 状态管理、编辑器 undo 栈里很常见。`T` 没实现 `Clone` 时报错信息略绕（`the trait bound `S: CloneToUninit` is not satisfied` + 提示 `Clone` 未实现，**E0277**）。

#### `Rc<str>` / `Rc<[T]>`：只读共享字符串 / 切片

`Rc<String>` 是「Rc 指向 String，String 再指向堆上字节」，两层间接；`Rc<str>` 一层：

```rust
use std::rc::Rc;

fn main() {
    let name: Rc<str> = Rc::from("shared name");
    let name2 = Rc::clone(&name);
    let nums: Rc<[i32]> = Rc::from(vec![1, 2, 3]);
    println!("{name} {} {nums:?}", Rc::strong_count(&name2));
    println!("{} {}", std::mem::size_of::<Rc<String>>(), std::mem::size_of::<Rc<str>>());
}
// 输出:
// shared name 2 [1, 2, 3]
// 8 16
```

`Rc<str>` 是 16 字节胖指针（地址 + 长度），数据只有一层。标识符、语法树里的名字、字符串驻留（interning）常用 `Rc<str>` / `Arc<str>`。

#### `Rc::new_cyclic`、`downgrade`

`Rc::downgrade(&rc)` 生成**弱引用** `Weak<T>`（不增加强计数，见 15.6）。`Rc::new_cyclic(|weak| ...)` 能在**构造时**就拿到指向自己的 `Weak`，用来建「节点持有指向自己的弱引用」的结构：

```rust
use std::rc::{Rc, Weak};

struct Gadget {
    me: Weak<Gadget>,
    id: u32,
}

fn main() {
    let g = Rc::new_cyclic(|me| Gadget { me: me.clone(), id: 7 });
    println!("{} {}", g.id, g.me.upgrade().is_some());
    println!("strong = {}，weak = {}", Rc::strong_count(&g), Rc::weak_count(&g));
}
// 输出:
// 7 true
// strong = 1，weak = 1
```

> 🔍 想不起名字时：「让两个变量指向同一份堆数据」→ `Rc::clone`；「当前有几个所有者」→ `Rc::strong_count`；「是不是同一个」→ `Rc::ptr_eq`；「只有我独占时才改」→ `Rc::get_mut`；「别人共享就复制再改」→ `Rc::make_mut`；「从 Rc 拿回里面的值」→ `Rc::try_unwrap` / `Rc::into_inner`；「构造时指向自己」→ `Rc::new_cyclic`。

### `Rc` 不是线程安全的：换 `Arc`

```rust,compile_fail,E0277
use std::rc::Rc;
use std::thread;
fn main() {
    let a = Rc::new(5);
    let h = thread::spawn(move || println!("{a}"));
    h.join().unwrap();
}
```

```text
error[E0277]: `Rc<i32>` cannot be sent between threads safely
 --> e09_rc_send.rs:5:27
  |
5 |     let h = thread::spawn(move || println!("{a}"));
  |             ------------- -------^^^^^^^^^^^^^^^^
  |             |             |
  |             |             `Rc<i32>` cannot be sent between threads safely
  |             |             within this `{closure@e09_rc_send.rs:5:27: 5:34}`
  |             required by a bound introduced by this call
  |
  = help: within `{closure@e09_rc_send.rs:5:27: 5:34}`, the trait `Send` is not implemented for `Rc<i32>`
```

`Rc` 的计数不是原子的，两个线程同时 +1 可能丢更新，计数错了就是 use-after-free 或泄漏。**编译器通过 `Send` 标记 trait 在编译期拦下**，这是「无畏并发」的一个具体例子。

| | `Rc<T>` | `Arc<T>` |
|---|---|---|
| 计数 | 普通整数加减 | 原子操作（`fetch_add`） |
| 线程间传递 | ❌（`!Send`） | ✅（`T: Send + Sync` 时） |
| 速度 | 快 | 稍慢（原子指令，竞争时更明显） |
| API | 完全相同 | 完全相同 |
| 推荐 | 单线程默认用 `Rc` | 跨线程用 `Arc`；`Arc<Mutex<T>>` 是共享可变状态的标配 |

> 💡 小知识：先用 `Rc`，编译器在需要线程时会提醒你换 `Arc`；反过来「全部用 `Arc` 以防万一」会让每次 clone/drop 多付原子操作的代价。（Swift 的 ARC 全部是原子的，这是为什么 Rust 的 `Rc` 在单线程场景下可以更快。）

### Clone 约定：`Rc::clone(&a)` vs `a.clone()`

两种写法完全等价。社区**倾向**前者：

- 读代码时一眼区分：`.clone()` 可能是深拷贝（昂贵），`Rc::clone` / `Arc::clone` 一定是计数 +1（廉价）
- 重构时不会因为类型改变（`Rc<T>` → `T`）让 `.clone()` 悄悄从廉价变昂贵

这是约定，不是规则；clippy 有一个默认关闭的 `clippy::clone_on_ref_ptr` lint 可以强制它。


## 15.5 `RefCell<T>` 与内部可变性模式

**内部可变性**（interior mutability）：即使对一个值只有**不可变引用**，也能修改它。正常情况下借用规则禁止这样做，所以这个模式在数据结构内部用了 `unsafe` 代码来绕开，再把安全的 API 包装在外面。编译器无法静态验证，**由你保证借用规则在运行时被遵守**，`RefCell` 帮你做这个检查。

### 在运行时强制借用规则（Enforcing Borrowing Rules at Runtime）

借用规则（第 4 章）：
1. 任意时刻，要么**一个**可变引用，要么**任意多个**不可变引用
2. 引用必须总是有效

|  | 编译期检查 | 运行时检查 |
|---|---|---|
| 引用 `&T` / `&mut T` | ✅ 违反 → 编译错误 | |
| `Box<T>` | ✅ | |
| `RefCell<T>` | | ✅ 违反 → **panic**（程序崩溃） |

| | `Box<T>` | `Rc<T>` | `RefCell<T>` |
|---|---|---|---|
| 所有者数量 | 1 | 多个 | 1 |
| 不可变借用 | 编译期 | 编译期 | **运行时** |
| 可变借用 | 编译期 | ❌ 不能 | **运行时** |
| 线程安全 | 取决于 `T` | ❌ | ❌（`!Sync`） |

**为什么需要运行时检查？** 编译器的静态分析是**保守**的：它宁可拒绝一些实际上安全的程序，也不放过任何不安全的（更深一层的原因是：判断程序的行为属性在一般情况下不可判定，就像停机问题）。有些正确的程序编译器证明不了，`RefCell` 给你一个出口。

> 🧠 对比：
> - **Swift** 的「独占访问强制」(exclusivity enforcement) 就是运行时借用检查：对 `class` 属性、全局变量的重叠写访问，会在运行时 trap（`Simultaneous accesses to ..., but modification requires exclusive access`）。**`RefCell` 是 Rust 里对应的东西**，只是 Rust 默认走编译期、Swift 默认走运行时。
> - **C++**：`const` 方法里要改字段用 `mutable` 关键字，没有检查——`RefCell` 是「带检查的 `mutable`」。
> - **Java / Python**：没有这个概念，一切都可变，数据竞争靠你自己。

### 使用内部可变性（Using Interior Mutability）

一个具体需求：想在**只有 `&self`** 的方法里记录一些东西。比如不可变借用 `&self` 的测试替身（mock object）要记录自己被调用了几次。

```rust,compile_fail,E0596
trait Messenger {
    fn send(&self, msg: &str);
}

struct MockMessenger {
    sent_messages: Vec<String>,
}

impl Messenger for MockMessenger {
    fn send(&self, msg: &str) {
        self.sent_messages.push(String::from(msg));
    }
}

fn main() {}
```

```text
error[E0596]: cannot borrow `self.sent_messages` as mutable, as it is behind a `&` reference
  --> h1.rs:11:9
   |
11 |         self.sent_messages.push(String::from(msg));
   |         ^^^^^^^^^^^^^^^^^^ `self` is a `&` reference, so it cannot be borrowed as mutable
   |
help: consider changing this to be a mutable reference in the `impl` method and the `trait` definition
```

编译器建议把 `send` 改成 `&mut self`，但这会改变 `Messenger` trait 的设计（库用户本来就是 `&self`）。**解决：字段用 `RefCell<Vec<String>>`**。

#### 用 mock 对象做测试（Testing with Mock Objects）

官方例子：`LimitTracker` 追踪一个值相对于上限的比例，超过阈值就通过 `Messenger` 发消息。

```rust
pub trait Messenger {
    fn send(&self, msg: &str);
}

pub struct LimitTracker<'a, T: Messenger> {
    messenger: &'a T,
    value: usize,
    max: usize,
}

impl<'a, T: Messenger> LimitTracker<'a, T> {
    pub fn new(messenger: &'a T, max: usize) -> LimitTracker<'a, T> {
        LimitTracker { messenger, value: 0, max }
    }

    pub fn set_value(&mut self, value: usize) {
        self.value = value;
        let percentage = self.value as f64 / self.max as f64;
        if percentage >= 1.0 {
            self.messenger.send("Error: You are over your quota!");
        } else if percentage >= 0.9 {
            self.messenger.send("Urgent warning: You've used up over 90% of your quota!");
        } else if percentage >= 0.75 {
            self.messenger.send("Warning: You've used up over 75% of your quota!");
        }
    }
}

use std::cell::RefCell;

struct MockMessenger {
    sent_messages: RefCell<Vec<String>>,  // 内部可变性
}

impl MockMessenger {
    fn new() -> MockMessenger {
        MockMessenger { sent_messages: RefCell::new(vec![]) }
    }
}

impl Messenger for MockMessenger {
    fn send(&self, message: &str) {        // 仍然是 &self，trait 不用改
        self.sent_messages.borrow_mut().push(String::from(message));
    }
}

fn main() {
    let mock = MockMessenger::new();
    let mut tracker = LimitTracker::new(&mock, 100);
    tracker.set_value(50);   // 50%：不报
    tracker.set_value(80);   // 80%：Warning
    tracker.set_value(95);   // 95%：Urgent
    tracker.set_value(120);  // 120%：Error
    assert_eq!(mock.sent_messages.borrow().len(), 3);
    for m in mock.sent_messages.borrow().iter() {
        println!("{m}");
    }
}
// 输出:
// Warning: You've used up over 75% of your quota!
// Urgent warning: You've used up over 90% of your quota!
// Error: You are over your quota!
```

（官方书把断言放在 `#[cfg(test)] mod tests` 里的 `#[test]` 函数中；见 [ch11-testing.md](ch11-testing.md)。这里用 `main` 直接跑，`c15_cell_refcell` 步骤 7 是同样代码。）

- `.borrow_mut()` 返回智能指针 `RefMut<T>`，`.borrow()` 返回 `Ref<T>`。它们都实现了 `Deref`，所以 `.push(...)` 直接调。
- 官方书把它称为 **mock 对象**（测试替身）；这种「只读接口 + 内部记录」是 `RefCell` 最经典的用法。

#### 在运行时追踪借用（Keeping Track of Borrows at Runtime）

`RefCell` 内部有两个计数：当前有几个活跃的 `Ref`（不可变借用）、有没有活跃的 `RefMut`。创建时 +1，**销毁（`Drop`）时 −1**。违反规则就 panic：

```rust,should_panic
use std::cell::RefCell;

fn main() {
    let c = RefCell::new(1);
    let _a = c.borrow_mut();
    let _b = c.borrow_mut(); // 第二个 &mut：运行时 panic
}
```

真实输出（rustc 1.97.1）：

```text
thread 'main' panicked at e31_panic_msg.rs:5:16:
RefCell already borrowed
```

> 💡 小知识：官方书（旧版本）写的消息是 `already borrowed: BorrowMutError`；**新版标准库的文本是 `RefCell already borrowed`**（`borrow_mut` 失败）和 `RefCell already mutably borrowed`（`borrow` 失败）。我用 `catch_unwind` 实测了三种违规写法，`c15_cell_refcell` 步骤 3：
>
> ```text
> 两个 borrow_mut：Err("RefCell already borrowed")
> borrow 之后 borrow_mut：Err("RefCell already borrowed")
> borrow_mut 之后 borrow：Err("RefCell already mutably borrowed")
> ```

**编译通过、运行时崩溃**，所以 `RefCell` 的 bug 要靠测试和线上才发现，这是它的真实代价。想**不 panic**，用 `try_borrow()` / `try_borrow_mut()`，返回 `Result`：

```rust
use std::cell::RefCell;

fn main() {
    let cell = RefCell::new(String::from("x"));
    let guard = cell.borrow_mut();
    println!("{}", cell.try_borrow().is_err());      // true：有写者
    println!("{}", cell.try_borrow_mut().is_err());  // true
    drop(guard);
    println!("{}", cell.try_borrow_mut().is_ok());   // true：释放后可以
}
// 输出:
// true
// true
// true
```

> ⚠️ 坑：**借用守卫（`Ref` / `RefMut`）活得比你以为的久。** 最典型：`for x in queue.borrow().iter() { queue.borrow_mut().push(..) }`，`borrow()` 返回的 `Ref` 一直活到循环结束，循环体里再 `borrow_mut()` 必 panic。写法：**先把需要的数据拷出来 / 收集出来，让借用尽早结束**。

```rust,should_panic
use std::cell::RefCell;

fn main() {
    let queue = RefCell::new(vec![1, 2, 3]);
    for x in queue.borrow().iter() {          // Ref 一直活到循环结束
        if *x == 2 {
            queue.borrow_mut().push(99);      // panic：RefCell already borrowed
        }
    }
}
```

```rust
use std::cell::RefCell;

fn main() {
    let queue = RefCell::new(vec![1, 2, 3]);
    let snapshot: Vec<i32> = queue.borrow().clone();   // 先快照，借用立刻结束
    for x in snapshot {
        if x == 2 {
            queue.borrow_mut().push(99);
        }
    }
    println!("{:?}", queue.borrow());
}
// 输出: [1, 2, 3, 99]
```

> 💡 小知识：edition 2024 之前，`let n = c.borrow().len();` 作为**块的最后一个表达式**时，临时 `Ref` 会活得比局部变量 `c` 还久，引发「`c` does not live long enough」（见 15.3 的 E0597 例子）。2024 起不会了。

### 允许多个所有者持有可变数据：`Rc<RefCell<T>>`

`Rc` 让多个所有者共享（只读），`RefCell` 让内部可变；**组合起来：多个所有者共享一份可变数据**。

```rust
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
enum List {
    Cons(Rc<RefCell<i32>>, Rc<List>),
    Nil,
}
use List::{Cons, Nil};

fn main() {
    let value = Rc::new(RefCell::new(5));

    let a = Rc::new(Cons(Rc::clone(&value), Rc::new(Nil)));
    let b = Cons(Rc::new(RefCell::new(3)), Rc::clone(&a));
    let c = Cons(Rc::new(RefCell::new(4)), Rc::clone(&a));

    *value.borrow_mut() += 10;   // 自动解引用：Rc<RefCell<i32>> → RefCell<i32>.borrow_mut() → *RefMut += 10

    println!("a after = {a:?}");
    println!("b after = {b:?}");
    println!("c after = {c:?}");
}
// 输出:
// a after = Cons(RefCell { value: 15 }, Nil)
// b after = Cons(RefCell { value: 3 }, Cons(RefCell { value: 15 }, Nil))
// c after = Cons(RefCell { value: 4 }, Cons(RefCell { value: 15 }, Nil))
```

改一处，`a`、`b`、`c` 三个列表都看到 15。

> 💡 小知识：标准库里还有 `Cell<T>`、`Mutex<T>`、`RwLock<T>`、`OnceCell<T>` 等内部可变类型。多线程场景用 `Mutex` / `RwLock`（`Mutex` ≈ 线程安全的 `RefCell`，借用冲突时**阻塞等待**而不是 panic）；`Arc<Mutex<T>>` 是 `Rc<RefCell<T>>` 的多线程版本，见 [ch16-concurrency.md](ch16-concurrency.md)。

### `Cell<T>` vs `RefCell<T>`

`Cell<T>` 是 `RefCell` 的「轻量亲戚」：**不借出任何引用**，只通过「整体换进换出」来修改值，所以**根本不需要借用检查**，也没有运行时开销（`size_of::<Cell<i32>>() == 4`，和 `i32` 一样；`RefCell<i32>` 是 16）。

| | `Cell<T>` | `RefCell<T>` |
|---|---|---|
| 如何访问 | `get()`（要求 `T: Copy`）、`set()`、`replace()`、`take()`、`swap()` | `borrow()` / `borrow_mut()` / `try_*` / `replace()` / `take()` / `into_inner()` |
| 借出引用 | ❌ 不借出 | ✅ `Ref<T>` / `RefMut<T>` |
| 运行时检查 | 无 | 有（借用计数），违反即 panic |
| 额外开销 | 0 | 一个借用计数字 |
| 适合 | 小的 `Copy` 值：计数器、标志位、缓存 | 任意类型 `T`，特别是非 `Copy` 的 `Vec`、`String` 等 |
| 线程安全 | ❌ | ❌ |

```rust
use std::cell::Cell;

struct Counter {
    calls: Cell<u32>,    // 给 &self 方法加计数器
}

impl Counter {
    fn hit(&self) -> u32 {             // 注意是 &self
        self.calls.set(self.calls.get() + 1);
        self.calls.get()
    }
}

fn main() {
    let c = Cell::new(5);
    c.set(c.get() + 1);                // c 不是 mut！
    let old = c.replace(100);          // 换进新值，拿到旧值
    println!("{old} {}", c.get());

    let s = Cell::new(String::from("hello"));
    let taken = s.take();              // String 不是 Copy，不能 get，但能 take（留下 Default）
    println!("{taken:?} {:?}", s.take());

    let a = Cell::new(1);
    let b = Cell::new(2);
    a.swap(&b);
    println!("{} {}", a.get(), b.get());

    let counter = Counter { calls: Cell::new(0) };
    counter.hit();
    counter.hit();
    println!("{}", counter.hit());
}
// 输出:
// 6 100
// "hello" ""
// 2 1
// 3
```

对 `String` 这类非 `Copy` 类型调 `Cell::get()` 的报错：

```rust,compile_fail,E0599
use std::cell::Cell;
fn main() {
    let c = Cell::new(String::from("x"));
    let s = c.get();
}
```

```text
error[E0599]: the method `get` exists for struct `Cell<String>`, but its trait bounds were not satisfied
 --> e16_cell_get_string.rs:4:15
  |
4 |     let s = c.get();
  |               ^^^
  |
  = note: the following trait bounds were not satisfied:
          `String: Copy`
```

**怎么选**：值是 `Copy` 的小东西（`bool`、`u32`、`Option<u32>`）→ 先想 `Cell`；需要借出引用、或者里面是 `Vec` / `String` / 结构体 → `RefCell`。

### `Ref::map`：只借出一部分

`RefCell<Big>` 的 `borrow()` 默认借出整个值。想只暴露其中一个字段，又保持借用状态被追踪，用 `Ref::map` / `RefMut::map`：

```rust
use std::cell::{Ref, RefCell, RefMut};

struct Inventory { name: String, items: Vec<String> }
struct Shop { inv: RefCell<Inventory> }

impl Shop {
    fn items(&self) -> Ref<'_, Vec<String>> {
        Ref::map(self.inv.borrow(), |inv| &inv.items)
    }
    fn items_mut(&self) -> RefMut<'_, Vec<String>> {
        RefMut::map(self.inv.borrow_mut(), |inv| &mut inv.items)
    }
}

fn main() {
    let shop = Shop { inv: RefCell::new(Inventory { name: "杂货铺".into(), items: vec!["苹果".into()]}) };
    shop.items_mut().push("梨".into());
    println!("{} {:?}", shop.inv.borrow().name, *shop.items());

    let held = shop.items();                     // 只要这个 Ref 还活着，整个 inv 都算「已借出」
    println!("{}", shop.inv.try_borrow_mut().is_err());
    drop(held);
}
// 输出:
// 杂货铺 ["苹果", "梨"]
// true
```

### `Rc<RefCell<T>>` 的「坏味道」

`Rc<RefCell<T>>` 能解决问题，但它是 **「编译器检查被搬到了运行时」的信号**。看到它时问自己：

| 症状 | 更好的办法 |
|---|---|
| 想要一棵树 / 图，节点互相指 | **arena + 下标**：`Vec<Node>` + `NodeId`（见 15.7、`c15_tree_arena`） |
| 回调里要改外部状态 | 把状态作为 `&mut` 参数传进去；或用 `mpsc` 消息通道，让一处统一处理 |
| 只是想让两个函数都能改一个数据 | 重新规划所有权：调用者拥有，通过 `&mut` 依次借出 |
| 单线程的 GUI 状态 | 状态集中到一个 `struct App`，消息驱动更新（Elm 架构，如 `iced`） |
| 想缓存 / 惰性算一次 | `OnceCell` / `LazyCell`（15.8），不需要 `RefCell` |
| 多线程 | `Arc<Mutex<T>>` / `Arc<RwLock<T>>`，或者通道、`rayon`、原子类型 |

不是说不能用。它在这些场景是正解：**GUI 控件树的共享状态**、**观察者**（持有 `Weak`）、**图算法里确实要共享的节点**、**解释器的环境（作用域链）**、**测试替身**。`c15_rc_refcell_graph` 演示了观察者模式（主题只存 `Weak`，观察者被销毁后自动失效）和共享 DAG。重入陷阱也在那里：持有借用时回调里再次借用同一个 `RefCell`，用 `try_borrow_mut` 才能看到 `Err`，直接 `borrow_mut` 就 panic。

> 🛠️ 社区实践：
> - 看到类型签名里层层嵌套 `Rc<RefCell<Vec<Rc<RefCell<..>>>>>` 是警报。先考虑是否能改成「一个所有者 + 下标」。
> - 给 `Rc<RefCell<T>>` 起类型别名（`type Shared<T> = Rc<RefCell<T>>;`），把构造和 `clone` 封装成函数，让细节只出现一次。
> - **持有 `borrow_mut()` 期间不要调用外部代码**（回调、trait 方法、`Drop` 副作用），重入是最常见的运行时 panic 来源。
> - 单个字段需要内部可变时，只给**那个字段**套 `Cell` / `RefCell`，不要把整个结构体包进去，冲突域更小。

> 🔍 想不起名字时：「`&self` 里也想改字段」→ 内部可变性 / `Cell` / `RefCell` / `Mutex`；「`RefCell` already borrowed」→ 借用守卫没及时释放；「线程安全版的 `RefCell`」→ `Mutex` / `RwLock`；「线程安全版的 `Cell`」→ `AtomicXxx`。


## 15.6 引用循环会泄漏内存（Reference Cycles Can Leak Memory）

Rust 的内存安全保证很强，但**不保证不泄漏**。`Rc<T>` + `RefCell<T>` 可以造出**引用循环**（reference cycle）：A 持有 B，B 又持有 A，两者的强引用计数永远到不了 0，内存永远不释放。这是内存泄漏，不是 UB（未定义行为），所以是安全代码。

### 创建引用循环（Creating a Reference Cycle）

官方例子：列表的尾巴可以被替换（`RefCell<Rc<List>>`），于是可以让 `a` 指向 `b`、`b` 又指向 `a`。

```rust
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
#[allow(dead_code)]
enum List {
    Cons(i32, RefCell<Rc<List>>),
    Nil,
}
use List::{Cons, Nil};

impl List {
    fn tail(&self) -> Option<&RefCell<Rc<List>>> {
        match self {
            Cons(_, item) => Some(item),
            Nil => None,
        }
    }
}

fn main() {
    let a = Rc::new(Cons(5, RefCell::new(Rc::new(Nil))));
    println!("a 创建后：a 强引用 = {}", Rc::strong_count(&a));
    println!("a 的下一项 = {:?}", a.tail());

    let b = Rc::new(Cons(10, RefCell::new(Rc::clone(&a))));
    println!("b 创建后：a 强引用 = {}，b 强引用 = {}", Rc::strong_count(&a), Rc::strong_count(&b));

    if let Some(link) = a.tail() {
        *link.borrow_mut() = Rc::clone(&b);         // 让 a 指回 b：形成环
    }
    println!("环形成后：a 强引用 = {}，b 强引用 = {}", Rc::strong_count(&a), Rc::strong_count(&b));

    // 取消下面一行的注释会无限递归：Debug 打印沿着环永远走不到 Nil → 栈溢出
    // println!("a next item = {:?}", a.tail());
}
// 输出:
// a 创建后：a 强引用 = 1
// a 的下一项 = Some(RefCell { value: Nil })
// b 创建后：a 强引用 = 2，b 强引用 = 1
// 环形成后：a 强引用 = 2，b 强引用 = 2
```

`main` 结束时，先 drop `b`：计数 2 → 1，不是 0，不释放；再 drop `a`：计数 2 → 1，同样不释放。两块堆内存**互相拉着对方，永远留在内存里**。

我实测打开那行 `println!`，得到 `thread 'main' has overflowed its stack / fatal runtime error: stack overflow, aborting`。

**怎么证明泄漏了？** 给节点加一个会说话的 `Drop` 探针（`c15_ref_cycle_weak` 步骤 2）：

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Probe(&'static str);
impl Drop for Probe {
    fn drop(&mut self) { println!("（drop）{} 被释放", self.0); }
}

struct LeakNode {
    _probe: Probe,
    next: RefCell<Option<Rc<LeakNode>>>,
}

fn main() {
    {
        let x = Rc::new(LeakNode { _probe: Probe("LeakNode x"), next: RefCell::new(None) });
        let y = Rc::new(LeakNode { _probe: Probe("LeakNode y"), next: RefCell::new(Some(Rc::clone(&x))) });
        *x.next.borrow_mut() = Some(Rc::clone(&y));          // x → y → x 的环
        println!("x 强引用 = {}，y 强引用 = {}", Rc::strong_count(&x), Rc::strong_count(&y));
    }
    println!("离开作用域后：没有任何 drop 输出，泄漏了");
}
// 输出:
// x 强引用 = 2，y 强引用 = 2
// 离开作用域后：没有任何 drop 输出，泄漏了
```

> 🧠 对比：
> - **Swift / ObjC (ARC)**：**一模一样**的问题，叫 **retain cycle**。两个对象互相强引用，ARC 永远不会释放。解法也一样：一边改成 `weak`（引用自动变 `nil`）或 `unowned`（不增加计数，对象已释放时访问会崩溃）。经典场景：闭包捕获 `self`、`self` 又持有闭包，要写 `[weak self]`。ObjC 的 `__weak` 同理。
> - **C++**：`shared_ptr` 互相持有同样泄漏，用 `weak_ptr` 破环。
> - **Java / Python / JS / Go**：有追踪式垃圾回收器（GC），能识别并回收环（Python 的引用计数 + 循环垃圾回收器、JS/Java 的可达性分析），**没有这个问题**，代价是运行时开销和不确定的暂停。

> 💡 小知识：Rust 不是没有办法造泄漏；`Box::leak`、`mem::forget`、`Rc` 环都是**安全**代码，官方也明确说「内存泄漏不是未定义行为」。真要检测泄漏：给关键类型加 `Drop` 计数（像 `c15_p_doc_tree` 里的「存活元素数」）、用 `valgrind --leak-check=full`、macOS 的 Instruments → Leaks、`dhat` crate、或 `cargo +nightly miri test`。

### 用 `Weak<T>` 防止循环（Preventing Reference Cycles Using Weak<T>）

**弱引用**（weak reference）：指向值，但**不拥有它**，不阻止值被释放。

| | `Rc<T>`（强引用） | `Weak<T>`（弱引用） |
|---|---|---|
| 怎么得到 | `Rc::new` / `Rc::clone` | `Rc::downgrade(&rc)` |
| 影响 | `strong_count` +1 | `weak_count` +1 |
| 值何时释放 | `strong_count == 0` | 与 `weak_count` 无关 |
| 访问 | 直接用 | `weak.upgrade()` → `Option<Rc<T>>` |
| 表达的关系 | **拥有** | **知道 / 观察 / 回指** |

`upgrade()` 返回 `Option<Rc<T>>`：值还在 → `Some(Rc)`（临时把强计数 +1）；值已被释放 → `None`。所以用 `Weak` 必须处理「对方已经没了」。

```rust
use std::rc::Rc;

fn main() {
    let strong = Rc::new(String::from("被观察的值"));
    let weak = Rc::downgrade(&strong);
    println!("{}", weak.upgrade().is_some());               // true
    {
        let tmp = weak.upgrade().unwrap();
        println!("持有升级结果时 strong = {}", Rc::strong_count(&tmp));  // 2
    }
    drop(strong);
    println!("{}", weak.upgrade().is_none());               // true：强引用全没了
    println!("{} {}", weak.strong_count(), weak.weak_count()); // 0 0
}
// 输出:
// true
// 持有升级结果时 strong = 2
// true
// 0 0
```

**修复上面的循环**：反向指针换成 `Weak`（`c15_ref_cycle_weak` 步骤 3 的真实输出）：

```text
── [3] 修复：反向指针用 Weak，drop 正常发生 ──
    x：strong = 1, weak = 1
    y：strong = 2, weak = 0
    y.prev 升级：true
    离开作用域，期待看到两个 drop：
      （drop）SafeNode x 被释放
      （drop）SafeNode y 被释放
```

#### 创建树形数据结构（Creating a Tree Data Structure）

目标：一棵树，节点拥有自己的子节点（**所有权方向：父 → 子**），也能知道自己的父节点（**回指：子 → 父，弱引用**）。

先写只有子节点的版本：`Node` 持有 `Vec<Rc<Node>>`（`RefCell` 让我们能事后修改孩子列表）。

```rust
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Node {
    value: i32,
    children: RefCell<Vec<Rc<Node>>>,
}

fn main() {
    let leaf = Rc::new(Node { value: 3, children: RefCell::new(vec![]) });

    let branch = Rc::new(Node {
        value: 5,
        children: RefCell::new(vec![Rc::clone(&leaf)]),  // leaf 现在有两个所有者：leaf 变量 和 branch
    });
    println!("{}", branch.children.borrow().len());
}
// 输出: 1
```

#### 给子节点加一个指向父节点的引用（Adding a Reference from a Child to Its Parent）

子节点要能找到父节点，但**不能拥有**父节点（否则成环，且父子互相拥有谁也释放不了）。所以 `parent` 字段是 `RefCell<Weak<Node>>`：

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn main() {
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),               // Weak::new() 不指向任何东西
        children: RefCell::new(vec![]),
    });
    println!("leaf 的 parent = {:?}", leaf.parent.borrow().upgrade());

    let branch = Rc::new(Node {
        value: 5,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });
    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);   // 让 leaf 弱引用 branch

    println!("leaf 的 parent = {:?}", leaf.parent.borrow().upgrade().map(|p| p.value));
}
// 输出:
// leaf 的 parent = None
// leaf 的 parent = Some(5)
```

用 `Weak` 的好处：`Debug` 打印 `Node` 时不再无限递归，`Weak<T>` 的 Debug 输出是 `(Weak)`：

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn main() {
    let leaf = Rc::new(Node { value: 3, parent: RefCell::new(Weak::new()), children: RefCell::new(vec![]) });
    let branch = Rc::new(Node { value: 5, parent: RefCell::new(Weak::new()), children: RefCell::new(vec![Rc::clone(&leaf)]) });
    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
    println!("{leaf:?}");
}
// 输出: Node { value: 3, parent: RefCell { value: (Weak) }, children: RefCell { value: [] } }
```

#### 可视化 `strong_count` 与 `weak_count` 的变化（Visualizing Changes to strong_count and weak_count）

下面是官方例子，在每个关键点打印两种计数（`c15_ref_cycle_weak` 步骤 4，我加了 `Drop` 输出看 `branch` 什么时候释放）：

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

impl Drop for Node {
    fn drop(&mut self) { println!("  （drop）Node {} 被释放", self.value); }
}

fn main() {
    let leaf = Rc::new(Node { value: 3, parent: RefCell::new(Weak::new()), children: RefCell::new(vec![]) });
    println!("leaf：strong = {}，weak = {}", Rc::strong_count(&leaf), Rc::weak_count(&leaf));

    {
        let branch = Rc::new(Node {
            value: 5,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![Rc::clone(&leaf)]),
        });
        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);

        println!("branch：strong = {}，weak = {}", Rc::strong_count(&branch), Rc::weak_count(&branch));
        println!("leaf：  strong = {}，weak = {}", Rc::strong_count(&leaf), Rc::weak_count(&leaf));
    } // branch 离开作用域：strong 变 0 → 释放；leaf.parent 是 Weak，不拦着

    println!("leaf 的 parent = {:?}", leaf.parent.borrow().upgrade().map(|p| p.value));
    println!("leaf：strong = {}，weak = {}", Rc::strong_count(&leaf), Rc::weak_count(&leaf));
}
// 输出:
// leaf：strong = 1，weak = 0
// branch：strong = 1，weak = 1
// leaf：  strong = 2，weak = 0
//   （drop）Node 5 被释放
// leaf 的 parent = None
// leaf：strong = 1，weak = 0
//   （drop）Node 3 被释放
```

按步骤读：

1. `leaf` 创建：strong 1，weak 0。
2. `branch` 创建并连接：`branch` 的 strong 1（只有变量）、weak 1（`leaf.parent`）；`leaf` 的 strong 2（`leaf` 变量 + `branch.children` 里那个）。
3. 内层作用域结束：`branch` 的 strong 归零，**不管它的 weak 计数是多少**，值被释放（`Node 5` 的 `drop` 输出）。释放 `branch` 时连带丢掉了它的 `children`，`leaf` 的 strong 回到 1。
4. `leaf.parent.upgrade()` 得到 `None`：父亲已经没了。

> 🔍 想不起名字时：「父子双向引用不泄漏」→ 父→子 `Rc`，子→父 `Weak`；「观察者不泄漏」→ 主题持 `Weak<Observer>`；「缓存不阻止对象释放」→ 缓存里放 `Weak`；「对象释放后自动失效」→ `Weak::upgrade` 返回 `None`。

**记忆规则**：**拥有的方向用 `Rc`，反向（回指、观察、缓存）用 `Weak`**。拥有关系一定无环（树的父→子），回指的边不参与计数，环就破了。

`Weak` 的其他工具：

- `Weak::new()`：不分配内存，永远 `upgrade` 失败，用来做「还没连上」的初值
- `Weak::ptr_eq(&a, &b)`：两个弱引用是否指向同一份数据
- `weak.strong_count()` / `weak.weak_count()`：不升级就看计数
- `Rc::new_cyclic`：构造时拿到指向自己的 `Weak`（15.4）

> 🛠️ 社区实践：`Weak` 的三大用途：①树/图的**回指边**；②**观察者 / 事件订阅**（订阅者被销毁自动失效，不需要显式取消订阅；`c15_rc_refcell_graph`）；③**缓存**（缓存里放 `Weak`，原对象被释放时缓存自动失效）。多线程对应 `std::sync::Weak`（来自 `Arc::downgrade`）。


## 15.7 链表、树、图：所有权怎么摆

本章学完的东西，正好用来回答一个新手必问的问题：**「Rust 里怎么写链表 / 树 / 图？」**答案取决于数据结构里的「箭头」要不要拥有目标。

| 结构 | 箭头的性质 | 推荐写法 |
|---|---|---|
| 单向链表、栈 | 每个节点**独占**下一个 | `Option<Box<Node<T>>>` |
| 树（只往下走） | 父**独占**子 | `Vec<Box<Node>>` 或 `Vec<Node>`（直接内嵌） |
| 树（要往上走） | 父拥有子，子**回指**父 | `Rc<Node>` + `Weak`；或 **arena + 下标** |
| 双向链表 | 前后互相指 | `Rc` + `Weak`（能跑但笨重）；实战用 `VecDeque` |
| 图（可能有环、多入边） | 谁都不独占 | **arena + 下标**（`Vec<Node>` + `NodeId`），或 `petgraph` |

### 单向链表：`Option<Box<Node<T>>>`

`Box` 打破递归，`Option` 的 `None` 当链表尾。**写链表的核心招式：`Option::take()`**，把 `Option` 里的值拿走、原地留下 `None`，绕开「不能从 `&mut` 后面搬走」的限制。

```rust
struct Node<T> {
    elem: T,
    next: Link<T>,
}
type Link<T> = Option<Box<Node<T>>>;

pub struct Stack<T> {
    head: Link<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self { Stack { head: None } }

    pub fn push(&mut self, elem: T) {
        let new = Box::new(Node {
            elem,
            next: self.head.take(),    // 把旧头拿走，成为新节点的 next
        });
        self.head = Some(new);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;     // Box 允许从里面搬出字段
            node.elem
        })
    }

    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.elem)   // as_ref：Option<Box<..>> → Option<&Box<..>>
    }

    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.head.as_mut().map(|node| &mut node.elem)
    }

    /// 反转：逐个摘下挂到新链头，没有新分配
    pub fn reverse(&mut self) {
        let mut prev: Link<T> = None;
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
            node.next = prev;
            prev = Some(node);
        }
        self.head = prev;
    }
}

impl<T> Drop for Stack<T> {
    fn drop(&mut self) {                    // 迭代式释放，避免长链表递归 drop 爆栈
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
        }
    }
}

fn main() {
    let mut s = Stack::new();
    s.push(1);
    s.push(2);
    s.push(3);
    println!("{:?}", s.peek());
    println!("{:?}", s.pop());
    if let Some(v) = s.peek_mut() {
        *v *= 10;
    }
    println!("{:?}", s.peek());
    s.reverse();
    println!("{:?} {:?} {:?}", s.pop(), s.pop(), s.pop());
}
// 输出:
// Some(3)
// Some(3)
// Some(20)
// Some(1) Some(20) None
```

> ⚠️ 坑：`next: self.head`（不 `take`）是 **E0507**：`cannot move out of self.head which is behind a mutable reference`。`self` 只是 `&mut`，不能把字段搬走；`take()` 是在 `&mut` 后面「换出」值的标准手法：

```rust,compile_fail,E0507
struct Node { next: Option<Box<Node>> }
struct Stack { head: Option<Box<Node>> }
impl Stack {
    fn push(&mut self) {
        let n = Node { next: self.head };
        self.head = Some(Box::new(n));
    }
}
fn main() {}
```

```text
error[E0507]: cannot move out of `self.head` which is behind a mutable reference
 --> e26_move_self_head.rs:5:30
  |
5 |         let n = Node { next: self.head };
  |                              ^^^^^^^^^ move occurs because `self.head` has type `Option<Box<Node>>`, which does not implement the `Copy` trait
```

`c15_linked_list` 里有完整版：`len`、`iter`（`&T`）、`iter_mut`（`&mut T`）、`IntoIterator` for `&Stack` / `&mut Stack`、`for` 循环支持；以及三种迭代器的生命周期写法。关键技巧：

- `Iter` 里存 `Option<&'a Node<T>>`，用 `self.head.as_deref()` 把 `Option<Box<Node>>` 变成 `Option<&Node>`
- `IterMut` 里存 `Option<&'a mut Node<T>>`，`next()` 里必须先 `self.next.take()`，因为 `&mut` 不是 `Copy`

真实输出（节选，`c15_linked_list` 步骤 3、7）：

```text
── [3] 三种迭代 ──
    iter（&T，不消耗）：[5, 4, 3, 2, 1]
    iter_mut 全部 ×10 后：[50, 40, 30, 20, 10]
    for 循环（&mut / &）加 1 并求和：total = 155
    into_iter（消耗）按弹出顺序：[51, 41, 31, 21, 11]

── [7] 十万个节点：迭代式 Drop 不会栈溢出 ──
    len = 100000，求和 = 4999950000
    正常释放
```

> 📖 **想真正吃透**：官方之外最推荐的链表教材是 **[Learn Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/)**。它从最坏的栈实现一路写到持久化链表、双向链表、unsafe 队列，把本章的 `Box` / `Rc` / `RefCell` / `Weak` / 生命周期 / `Drop` / `unsafe` 全部串起来。链表是 Rust 所有权难题的「压力测试」，读完你对借用规则的理解会上一个台阶。

> 🛠️ 社区实践：**生产代码极少手写链表**。`Vec`（连续内存、缓存友好）几乎总是比链表快；要双端操作用 `VecDeque`；真需要 O(1) 中间插入删除，用 `std::collections::LinkedList`（内部是 unsafe 裸指针实现）或 `slab` / `slotmap` + 下标。

### 双向链表：`Rc` + `Weak`

双向链表每个节点有**两个**指向它的箭头（前一个的 `next`、后一个的 `prev`），不能用 `Box`。惯用的写法：`next` 用强引用 `Rc`（所有权沿着 `next` 流动），`prev` 用 `Weak`（避免环）：

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

type StrongLink<T> = Option<Rc<RefCell<DNode<T>>>>;

struct DNode<T> {
    elem: T,
    next: StrongLink<T>,                      // 往后：强
    prev: Option<Weak<RefCell<DNode<T>>>>,    // 往前：弱
}

struct Deque<T> {
    head: StrongLink<T>,
    tail: StrongLink<T>,
}

impl<T: Clone> Deque<T> {
    fn new() -> Self { Deque { head: None, tail: None } }

    fn push_back(&mut self, elem: T) {
        let node = Rc::new(RefCell::new(DNode { elem, next: None, prev: None }));
        match self.tail.take() {
            Some(old_tail) => {
                node.borrow_mut().prev = Some(Rc::downgrade(&old_tail));
                old_tail.borrow_mut().next = Some(Rc::clone(&node));
                self.tail = Some(node);
            }
            None => {
                self.head = Some(Rc::clone(&node));
                self.tail = Some(node);
            }
        }
    }

    fn to_vec(&self) -> Vec<T> {
        let mut out = vec![];
        let mut cur = self.head.clone();
        while let Some(node) = cur {
            out.push(node.borrow().elem.clone());
            cur = node.borrow().next.clone();
        }
        out
    }
}

fn main() {
    let mut d = Deque::new();
    d.push_back(1);
    d.push_back(2);
    d.push_back(3);
    println!("{:?}", d.to_vec());
}
// 输出: [1, 2, 3]
```

`c15_linked_list` 的步骤 8 有完整版（`push_front`、`pop_front`、`pop_back`，用 `Rc::try_unwrap(..).ok().expect(..).into_inner()` 把值取出来）。代价一目了然：每个节点多一个 `Rc` 计数 + `RefCell` 标志 + `Weak`，API 里到处是 `borrow()` / `clone()` / `try_unwrap`。**这就是社区说「用 `VecDeque`」的原因。**

### 树与图：arena + 下标（`Vec<Node>` + `NodeId`）

**把所有节点放进一个 `Vec`，节点之间只存下标。** 没有 `Rc`、没有 `RefCell`、没有 `Weak`、没有环泄漏，一个 `&mut Tree` 搞定所有修改，借用检查全部在编译期完成。

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NodeId(usize);              // newtype：类型系统帮你区分「节点 ID」和「随便一个数字」

struct Node {
    name: String,
    parent: Option<NodeId>,        // 回指？一个整数就行，没有所有权问题
    children: Vec<NodeId>,
}

#[derive(Default)]
struct Tree {
    nodes: Vec<Node>,
}

impl Tree {
    fn add(&mut self, name: &str, parent: Option<NodeId>) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes.push(Node { name: name.to_string(), parent, children: vec![] });
        if let Some(p) = parent {
            self.nodes[p.0].children.push(id);    // 只需要 &mut self
        }
        id
    }

    fn path_to_root(&self, mut id: NodeId) -> Vec<&str> {
        let mut path = vec![self.nodes[id.0].name.as_str()];
        while let Some(p) = self.nodes[id.0].parent {
            path.push(self.nodes[p.0].name.as_str());
            id = p;
        }
        path
    }
}

fn main() {
    let mut t = Tree::default();
    let root = t.add("/", None);
    let usr = t.add("usr", Some(root));
    let lib = t.add("lib", Some(usr));
    println!("{:?}", t.path_to_root(lib));
}
// 输出: ["lib", "usr", "/"]
```

`c15_tree_arena` 的真实输出：深度优先、广度优先、回溯路径、带环的图：

```text
    /
      usr
        bin
        lib
      etc
        hosts
    BFS 顺序：["/", "usr", "etc", "bin", "lib", "hosts"]
    lib 到根的路径：["lib", "usr", "/"]
    从 A 出发可达：["A", "B", "D", "C"]     ← D → A 成环，没问题：环只是整数的循环，不是所有权环
```

**要删除节点怎么办？** 直接 `Vec::remove` 会让后面所有下标移位，旧 `NodeId` 失效甚至指到别的节点。两种做法：**墓碑**（`Option<Node>`，删除时置 `None`）或**代际下标**（generational index）：`GenId { index, generation }`，槽位被重用时 `generation` +1，旧 ID 对不上就返回 `None`，而不是读到别人的数据（`c15_tree_arena` 步骤 5）：

```text
    get(a) = Some("甲(改过)")
    remove(a) = Some("甲(改过)")
    再 get(a) = None（旧 ID 失效，返回 None，而不是别人的数据）
    c = GenId { index: 0, generation: 1 }（同一个 index，generation 不同）
    用旧 a 访问 = None，用 c 访问 = Some("丙")
```

代价：节点要等整个 arena 释放才一起回收（所以叫 arena）；ID 不会自动保活数据。

> 🛠️ 社区实践：

| 需求 | crate |
|---|---|
| 只增不删的 arena | `id-arena`（返回 ID）、`typed-arena` / `bumpalo`（返回 `&T` 引用，生命周期绑 arena） |
| 带代际、可删除 | `slotmap`、`generational-arena`、`thunderdome` |
| 成熟的图库（有图算法） | `petgraph`（内部就是下标；不要自己重写图算法） |
| 现成的树 | `indextree`、`ego-tree` |
| 简单槽位池 | `slab`（tokio 内部大量使用） |

> 🧠 对比：Swift / Java 里写树，`parent` 字段直接是引用（Swift 里要 `weak var parent`，Java 靠 GC）。Rust 的 arena 方案本质上是**自己做一个小型内存管理器**，用整数取代指针；游戏引擎里的 ECS（entity-component-system）也是这个思路。

> 🔍 想不起名字时：「Rust 里怎么写双向链表 / 树 / 图」→ arena / index-based / `slotmap` / `petgraph`；「节点互相引用」→ `Rc<RefCell<>>` + `Weak` 或下标；「ID 失效」→ generational index。


## 15.8 官方没细讲但天天用到的几个指针类型

### `OnceCell` / `LazyCell` / `OnceLock` / `LazyLock`：一次性初始化

「第一次用到才初始化，之后一直复用」是个极常见需求：全局配置、昂贵的缓存、正则表达式。这四个类型是 2×2（Rust 1.80 起全部稳定）：

|  | **手动**：自己调 `get_or_init(闭包)` | **自动**：创建时给闭包，首次解引用时执行 |
|---|---|---|
| **单线程** `std::cell` | `OnceCell<T>` | `LazyCell<T>` |
| **线程安全** `std::sync` | `OnceLock<T>` | `LazyLock<T>` |

```rust
use std::cell::{Cell, LazyCell, OnceCell};

struct Report {
    rows: Vec<u32>,
    total_cache: OnceCell<u32>,   // 第一次需要时才计算
    computed: Cell<u32>,          // 统计算了几次
}

impl Report {
    fn total(&self) -> u32 {      // 注意是 &self：内部可变性
        *self.total_cache.get_or_init(|| {
            self.computed.set(self.computed.get() + 1);
            println!("（正在计算总和……）");
            self.rows.iter().sum()
        })
    }
}

fn main() {
    let cell: OnceCell<String> = OnceCell::new();
    println!("{:?}", cell.get());                                  // None
    cell.get_or_init(|| { println!("（闭包执行了）"); "第一次".to_string() });
    cell.get_or_init(|| { println!("（不会打印）"); "第二次".to_string() });
    println!("{:?}", cell.get());
    println!("{:?}", cell.set("x".to_string()));                   // 已有值：Err(值还回来)

    let lazy: LazyCell<Vec<u32>> = LazyCell::new(|| {
        println!("（LazyCell 初始化）");
        (1..=5).collect()
    });
    println!("还没碰它");
    println!("{}", lazy.len());                                    // 第一次使用才初始化
    println!("{}", lazy.iter().sum::<u32>());

    let r = Report { rows: vec![10, 20, 30], total_cache: OnceCell::new(), computed: Cell::new(0) };
    println!("{} {}", r.total(), r.total());
    println!("总共计算 {} 次", r.computed.get());
}
// 输出:
// None
// （闭包执行了）
// Some("第一次")
// Err("x")
// 还没碰它
// （LazyCell 初始化）
// 5
// 15
// （正在计算总和……）
// 60 60
// 总共计算 1 次
```

**全局变量（`static`）用线程安全版**，取代老牌的 `lazy_static!` 宏和 `once_cell::sync::Lazy`：

```rust
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};

static CONFIG: LazyLock<HashMap<&'static str, u32>> = LazyLock::new(|| {
    println!("（初始化 CONFIG：只会出现一次）");
    HashMap::from([("timeout", 30), ("retries", 3)])
});

static REGISTRY: LazyLock<Mutex<Vec<String>>> = LazyLock::new(|| Mutex::new(Vec::new()));

static APP_NAME: OnceLock<String> = OnceLock::new();   // 值要等运行时才知道：OnceLock

fn main() {
    println!("main 刚进来，CONFIG 还没初始化");
    println!("timeout = {}", CONFIG["timeout"]);
    println!("retries = {}", CONFIG["retries"]);
    REGISTRY.lock().unwrap().push("module-a".into());
    println!("{:?}", REGISTRY.lock().unwrap());

    println!("{:?}", APP_NAME.set("demo-app".to_string()));  // Ok(())
    println!("{:?}", APP_NAME.set("other".to_string()));     // Err("other")
    println!("{:?}", APP_NAME.get());
}
// 输出:
// main 刚进来，CONFIG 还没初始化
// （初始化 CONFIG：只会出现一次）
// timeout = 30
// retries = 3
// ["module-a"]
// Ok(())
// Err("other")
// Some("demo-app")
```

多线程同时调用 `get_or_init`，**只有一个闭包会执行**，其他线程等待并拿到同一个结果（`c15_once_lazy` 步骤 5：4 个线程竞争，`INIT_COUNT` 为 1）。`LazyCell` 放进 `static` 会被拒绝，因为它不是 `Sync`：

```rust,compile_fail,E0277
use std::cell::LazyCell;
static X: LazyCell<i32> = LazyCell::new(|| 5);
fn main() { println!("{}", *X); }
```

```text
error[E0277]: `UnsafeCell<cell::lazy::State<i32, fn() -> i32>>` cannot be shared between threads safely
 --> e20_lazycell_static.rs:2:11
  |
2 | static X: LazyCell<i32> = LazyCell::new(|| 5);
  |           ^^^^^^^^^^^^^ `UnsafeCell<cell::lazy::State<i32, fn() -> i32>>` cannot be shared between threads safely
  |
  = note: shared static variables must have a type that implements `Sync`
```

> ⚠️ 坑：在 `get_or_init` 的闭包里**重入**同一个 `OnceCell` 会 panic（我实测消息：`reentrant init`）。`OnceCell::get_or_try_init` 目前仍是 unstable。

> 🛠️ 社区实践：新代码直接用 `std::sync::LazyLock` / `OnceLock`，不要再引入 `lazy_static` 或 `once_cell` crate（它们的 API 已经进了标准库）。`regex` 之类编译昂贵的对象放 `static RE: LazyLock<Regex>`。线程安全版详见 [ch16-concurrency.md](ch16-concurrency.md)。

### `Cow<'a, B>`：写时克隆（Clone on Write）

`Cow` 是个 enum：`Borrowed(&'a B)` 或 `Owned(<B as ToOwned>::Owned)`。函数的返回值「**多数时候不用改输入（借用，零分配），少数时候要改（分配）**」时，用它。它建立在 `Borrow` + `ToOwned` 之上，同时实现了 `Deref`，所以能直接当 `&str` 用：

```rust
use std::borrow::Cow;

/// 把空格换成下划线。没有空格时，原样借用，一次分配都没有。
fn normalize(input: &str) -> Cow<'_, str> {
    if input.contains(' ') {
        Cow::Owned(input.replace(' ', "_"))   // 需要修改：才分配
    } else {
        Cow::Borrowed(input)                  // 不需要修改：零成本
    }
}

fn main() {
    let clean = normalize("already_clean");
    let dirty = normalize("needs some cleaning");
    println!("{}", matches!(clean, Cow::Borrowed(_)));   // true：没分配
    println!("{}", matches!(dirty, Cow::Owned(_)));      // true：分配了
    println!("{} {}", clean.len(), dirty.len());         // 当 &str 用

    let mut c = Cow::Borrowed("hello");
    c.to_mut().push_str(", world");   // to_mut()：此刻才克隆，变成 Owned
    c.to_mut().push('!');             // 已经 Owned，原地改，不再克隆
    let owned: String = c.into_owned();
    println!("{owned}");
}
// 输出:
// true
// true
// 13 19
// hello, world!
```

构造函数想同时接受 `&str` 和 `String`：参数写 `impl Into<Cow<'a, str>>`。

> 🛠️ 社区实践：`String::from_utf8_lossy` 返回 `Cow<str>`（合法 UTF-8 时零拷贝）；`serde` 的 `#[serde(borrow)]` 配合 `Cow<'a, str>` 做零拷贝反序列化；`clap`、`url`、`percent_encoding` 也大量使用。`Cow` 不适合装「总是要改」的数据。

### `Pin<P>`：承诺「这个值不会再被移动」

Rust 里值默认可以被随意**移动**（按位搬到别处）。对**自引用结构**（结构体里有指向自己另一个字段的指针），移动会让内部指针悬空。`Pin<P>`（`P` 是 `Box<T>` / `&mut T` 之类的指针）把「不会再移动」变成类型系统里的约束。

- **`Unpin`**：自动实现的标记 trait，表示「我无所谓是否被移动」。`i32`、`String`、`Vec` 等几乎所有类型都是 `Unpin`，`Pin` 对它们没有约束力，`Pin::new(&mut x)` 随便用。
- **`!Unpin`**：含 `PhantomPinned` 的类型，以及 **`async fn` 生成的 Future**（它是自引用状态机）。想把它们放进 `Pin`，要用 `Box::pin` 或 `std::pin::pin!` 宏。

```rust,compile_fail,E0277
use std::marker::PhantomPinned;
use std::pin::Pin;
struct S(PhantomPinned);
fn main() {
    let mut s = S(PhantomPinned);
    let p = Pin::new(&mut s);
}
```

```text
error[E0277]: `PhantomPinned` cannot be unpinned
 --> e25_pin_new.rs:6:22
  |
6 |     let p = Pin::new(&mut s);
  |             -------- ^^^^^^ within `S`, the trait `Unpin` is not implemented for `PhantomPinned`
  |             |
  |             required by a bound introduced by this call
  |
  = note: consider using the `pin!` macro
          consider using `Box::pin` if you need to access the pinned value outside of the current scope
```

```rust
use std::pin::Pin;

fn main() {
    let mut x = 5;
    let p = Pin::new(&mut x);      // i32: Unpin，可以直接 Pin::new
    println!("{}", *p);

    let boxed: Pin<Box<String>> = Box::pin(String::from("固定在堆上"));
    println!("{boxed}");           // Pin<Box<T>> 能 Deref
}
// 输出:
// 5
// 固定在堆上
```

`c15_pin_cow_brief` 步骤 4 手写了一个真正的自引用结构（`unsafe` + `PhantomPinned` + `Pin<Box<SelfRef>>`）演示为什么需要它。**应用层代码几乎不需要自己写 `Pin`**：只会在写 `Future::poll`（签名是 `self: Pin<&mut Self>`）、把 Future 存进 `Vec<Pin<Box<dyn Future>>>` 时遇到，详见 [ch17-async.md](ch17-async.md)。

### 其他你会遇到的「指针」

| 类型 | 一句话 | 见 |
|---|---|---|
| `Arc<T>` | `Rc` 的线程安全版 | ch16 |
| `Mutex<T>` / `RwLock<T>` | 线程安全的内部可变性；借用冲突时**阻塞**而不是 panic | ch16 |
| `AtomicBool` / `AtomicUsize` ... | 线程安全版的 `Cell<整数>` | ch16 |
| `NonNull<T>`、`*const T` / `*mut T` | 裸指针，`unsafe` 世界 | ch20 |
| `PhantomData<T>` | 零大小标记，告诉编译器「我逻辑上拥有/借用 `T`」 | ch10 |
| `Vec<T>` / `String` / `HashMap<K,V>` | 都是拥有堆内存的智能指针 | ch08 |
| `&T` / `&mut T` | 编译期检查的借用，零开销 | ch04 |

## 该选哪个智能指针？速查表

| 类型 | 一句话 | 谁拥有数据 | 线程安全 | 运行时开销 | 会 panic 吗 | 何时用 |
|---|---|---|---|---|---|---|
| `&T` / `&mut T` | 借用 | 别人 | ✅ 取决于 `T` | 无 | 否 | 默认首选，编译期检查 |
| `Box<T>` | 独占堆内存 | 它 | ✅ 若 `T: Send` | 一次堆分配 | 否 | 递归类型、`dyn Trait`、搬大对象、`'static` |
| `Rc<T>` | 单线程共享 | 多个 | ❌ `!Send` | 计数 +/−（非原子） | 否 | 单线程图 / 共享只读数据 |
| `Arc<T>` | 多线程共享 | 多个 | ✅ 需 `T: Send + Sync` | 原子计数 | 否 | 跨线程共享 |
| `Weak<T>` | 弱引用 | 不拥有 | `Rc`→❌ `Arc`→✅ | `upgrade()` 要检查 | 否（返回 `Option`） | 回指、观察者、缓存 |
| `Cell<T>` | 整体换进换出 | 外层 | ❌ | 无 | 否 | 小的 `Copy` 值：计数、标志位 |
| `RefCell<T>` | 运行时借用检查 | 外层 | ❌ | 借用计数 | **是**（违规借用） | `&self` 里改非 `Copy` 数据（单线程） |
| `Mutex<T>` | 互斥锁 | 外层 | ✅ | 加锁（可能阻塞） | 锁中毒时 `lock()` 返回 `Err`；死锁不 panic | 多线程共享可变 |
| `RwLock<T>` | 读写锁 | 外层 | ✅ | 同上 | 同上 | 读多写少 |
| `OnceCell<T>` | 单线程只写一次 | 外层 | ❌ | 无 | 重入初始化 panic | 惰性初始化（单线程） |
| `LazyCell<T>` | 带初始化闭包 | 外层 | ❌ | 无 | 同上 | 惰性值（单线程） |
| `OnceLock<T>` | 线程安全只写一次 | 外层 | ✅ | 一次同步 | 重入 panic | `static` + 运行时才知道的值 |
| `LazyLock<T>` | 线程安全 + 闭包 | 外层 | ✅ | 一次同步 | 同上 | `static` 全局惰性值 |
| `Cow<'a, B>` | 借用或拥有 | 视情况 | ✅ 若数据是 | 要写时才分配 | 否 | 「多数时候不改」的函数返回值 |
| `Pin<P>` | 禁止移动 | 视 `P` | 视 `P` | 无 | 否 | `Future`、自引用结构 |

常见组合：

| 组合 | 含义 |
|---|---|
| `Rc<RefCell<T>>` | 单线程多所有者可变 |
| `Arc<Mutex<T>>` / `Arc<RwLock<T>>` | 多线程多所有者可变 |
| `Rc<[T]>` / `Rc<str>` / `Arc<str>` | 只读共享切片 / 字符串，比 `Rc<Vec<T>>` 少一层 |
| `Option<Box<T>>` | 可空的堆指针，和 `Box<T>` 一样大 |
| `Box<dyn Trait + Send>` | 可跨线程的 trait 对象 |
| `Vec<Box<dyn Fn(..)>>` | 回调列表 |
| `Rc<RefCell<Vec<Weak<RefCell<dyn Observer>>>>>` | 看到这个类型你该停下来想想有没有更好的设计 |

**决策流程：**

1. 值能放栈上、用引用借用就够 → **不用任何智能指针**
2. 要放堆 / 递归 / trait 对象 → `Box`
3. 要多个所有者：
   - 只读：单线程 `Rc<T>`、多线程 `Arc<T>`
   - 要改：单线程 `Rc<RefCell<T>>`、多线程 `Arc<Mutex<T>>`（先想想能不能换成「一个所有者 + 下标 / 通道」）
   - 有环可能：回指边用 `Weak`
4. 只想在 `&self` 里改一个小值 → `Cell`；改大值 / 非 `Copy` → `RefCell`（多线程 `Mutex` / 原子）
5. 想「第一次用才初始化」→ `OnceCell` / `LazyCell`（单线程）、`OnceLock` / `LazyLock`（`static` / 多线程）
6. 函数多数情况下不改输入 → `Cow`

## Swift / ObjC / C++ / Java 对照

| 概念 | Rust | Swift / ObjC (ARC) | C++ | Java / Kotlin |
|---|---|---|---|---|
| 独占堆值 | `Box<T>` | `indirect enum` / 无直接对应 | `unique_ptr<T>` | 所有对象默认 |
| 共享所有权 | `Rc<T>` / `Arc<T>` | **`class` 实例本身**（强引用，原子计数） | `shared_ptr<T>`（原子计数） | GC 引用 |
| 弱引用 | `Weak<T>`，`upgrade()` → `Option` | `weak var`（自动变 `nil`）| `weak_ptr<T>`，`lock()` | `WeakReference` |
| 不增加计数、不检查存活 | 裸指针 / `&T`（有生命周期） | `unowned`（对象已释放则崩溃）/ `unowned(unsafe)` | 裸指针 / 引用 | — |
| 闭包捕获 `self` 防循环 | 捕获 `Weak`：`let w = Rc::downgrade(&self_rc); move \|\| w.upgrade()...` | `[weak self] in guard let self else { return }` | 捕获 `weak_ptr` | 通常 GC 处理，但注意监听器泄漏 |
| 循环引用 | **泄漏**（安全但泄漏） | **retain cycle 泄漏** | **泄漏** | GC 回收，无此问题 |
| 内部可变性 | `Cell` / `RefCell` / `Mutex` | `class` 字段天然可变；`struct` 用 `mutating` | `mutable` 关键字 | 字段天然可变 |
| 运行时借用/独占检查 | `RefCell`（panic） | 独占访问强制（trap） | 无 | 无 |
| 清理时机 | `Drop`，作用域结束，确定 | `deinit`，计数归零，确定 | 析构函数，作用域结束 | `finalize` 不确定；`try-with-resources` |
| 延迟释放池 | 无 | `autorelease pool`（ObjC，把 release 推迟到池排空） | 无 | GC |
| 谁来保证安全 | 编译器（所有权 + 生命周期 + `Send`/`Sync`） | 运行时计数 + 你的纪律 | 你的纪律 | GC + 运行时检查 |

> 🧠 对比：**Rust 的 `Rc` = ARC 手动挡**。Swift 里 `class` 的每次赋值都隐含 retain/release，闭包捕获 `self` 默认强引用。Rust 要你明确写 `Rc::clone`，所以**每一次共享所有权都在代码里可见**；不写 `Rc` 的数据根本没有引用计数开销。`autorelease` 池在 Rust 里没有对应物，因为 `Drop` 是确定性的，不需要延迟。

## 自己实现智能指针的清单

想让自己的包装类型「像智能指针」，按需实现：

1. **`Deref`**（必要；要修改再加 `DerefMut`）：`type Target = T; fn deref(&self) -> &T`
2. **`Drop`**：只有真的持有资源（裸指针、文件描述符）才需要；字段能自动释放的类型不用
3. **`Clone`**：浅拷贝（计数 +1）还是深拷贝，要明确，并在文档里说清
4. **`Debug` / `Display`**：通常**透传**给内部值（标准库的 `Box`、`Rc` 就是这么做的，所以 `println!("{b}")` 打印的是里面的值）
5. **`AsRef<T>` / `Borrow<T>`**：让它能作为泛型参数、能做 `HashMap` 的查询键（保证契约）
6. **`From<T>` / `Default`**：方便构造
7. **`Send` / `Sync`**：用了裸指针时默认是 `!Send` / `!Sync`；确认安全后用 `unsafe impl Send for ..`，**这是安全承诺，必须自己审**
8. 想让它能放进 `Box<dyn Trait>`：别忘了 `?Sized` 约束（`struct MyPtr<T: ?Sized>`）

> ⚠️ 坑：智能指针的方法名容易和内部值的方法名**冲突**（比如你给 `MyBox` 加一个 `.len()`，就遮蔽了 `Vec::len`）。标准库的做法是把自己的操作写成**关联函数**而不是方法：`Rc::strong_count(&a)`、`Box::leak(b)`、`Rc::clone(&a)`、`Rc::ptr_eq(&a, &b)`，这样不会遮蔽内部值的方法（也是为什么要写 `Rc::clone(&a)` 而不是 `a.clone()` 的另一个理由）。

