# 第 4 章 所有权（Ownership）：Rust 最独特的地方

> 对应官方：[Understanding Ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)（4.1 [What Is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)、4.2 [References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)、4.3 [The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html)）
>
> 配套演示（在仓库根目录运行）：
> - `cargo run -p lab --bin c04_ownership_move`：move / clone / Copy / 函数与所有权
> - `cargo run -p lab --bin c04_copy_vs_clone`：Copy、Clone、Move 对照，`Rc` 引用计数
> - `cargo run -p lab --bin c04_drop_raii`：Drop 顺序、RAII 守卫、panic 展开
> - `cargo run -p lab --bin c04_partial_move_and_mem`：部分移动、`mem::take/replace/swap`
> - `cargo run -p lab --bin c04_borrowing`：引用、可变引用、NLL、两阶段借用、重借用
> - `cargo run -p lab --bin c04_slices_strings`：切片、`&str`/`String`、UTF-8 初探
>
> 难度：入门 → 进阶（本章是全书的「分水岭」）｜阅读时间：约 90 分钟（加上跑 demo）

写 Swift/ObjC 的人对内存管理一点都不陌生：ARC 帮你数引用，`retain`/`release` 在背后跑，偶尔还会被循环引用坑一把。
Rust 走了第三条路：**不数、不扫描，而是在编译期就把「谁负责释放」这件事算清楚**。
运行时没有 GC 暂停，也没有引用计数的开销（除非你主动要 `Rc`/`Arc`），但代价是你得学会跟编译器「对话」。
这一章讲的就是对话的语法。第一次看会别扭，这是正常的。

## 本章你会学到

- 为什么 Rust 要有所有权，以及它和 GC、手动 `free`、ARC 的区别
- 栈（stack）和堆（heap）：为什么 `String` 要分「栈上三个字」和「堆上的内容」
- 所有权三条规则，以及**移动（move）**、**克隆（clone）**、**Copy** 到底各干了什么
- 值怎么被释放：`Drop` 的时机与顺序、RAII 守卫
- 引用与借用：`&T` / `&mut T`、「多读者 XOR 单写者」、悬垂引用、NLL、两阶段借用、重借用
- 切片 `&str` / `&[T]`：字符串、UTF-8、`String` 为什么不能按下标取字符
- 常见坑：部分移动、循环里的 move、`&mut` 后面搬不走东西，以及 `mem::take`/`replace`/`swap`

---

## 4.1 什么是所有权？（What Is Ownership?）

> 官方定义：所有权是一组规则，决定 Rust 程序如何管理内存。所有程序都要管理自己使用计算机内存的方式。
> 有些语言有垃圾回收，有些要程序员显式分配和释放，Rust 选择第三种：通过所有权系统管理内存，编译器在编译时检查一组规则。
> 任何一条规则被违反，程序都不会编译。**所有权的任何功能都不会拖慢程序运行**。

### 先看全景：三种内存管理流派

| 流派 | 代表 | 谁决定何时释放 | 代价 |
|---|---|---|---|
| 垃圾回收（GC） | Java、Go、JS、Python（还有引用计数） | 运行时扫描/计数 | 内存占用更高、偶尔停顿 |
| 手动管理 | C、C++（`new/delete`、`malloc/free`） | 程序员 | 忘了释放→泄漏；释放两次/释放后使用→崩溃或漏洞 |
| 所有权 + 借用检查 | Rust | **编译器静态推导** | 学习曲线；某些结构（图、双向链表）要换写法 |
| 自动引用计数（ARC） | Swift、ObjC | 编译器插入 `retain`/`release`，运行时数 | 每次赋值/传参都可能有原子加减；循环引用要 `weak` |

> 🧠 对比：Swift/ObjC 的 ARC 是「编译器替你写 `retain`/`release`，运行时数数」；
> Rust 是「编译器**直接决定**哪一行释放，不需要运行时计数」。
> 对应关系可以粗略理解成：Rust 里**默认每个堆对象只有一个强引用**，所以根本不需要数。
> 需要多个所有者时，你要主动写 `Rc<T>`（单线程）或 `Arc<T>`（多线程）——这才相当于 Swift 的强引用计数。
> 所以 Rust 的所有权规则也可以看成：「默认是 `unique_ptr`，想要 `shared_ptr` 要明说。」

### 栈与堆（The Stack and the Heap）

大多数语言里你不太需要关心栈和堆，但在 Rust 里，值放在哪里会直接影响语言的行为。

- **栈（stack）**：后进先出（LIFO）。往栈上放叫入栈（push），拿走叫出栈（pop）。
  栈上每个值的大小必须在编译期已知且固定，所以访问极快（只是移动一个栈指针）。
- **堆（heap）**：大小未知或会变化的数据放在堆上。分配器在堆里找一块足够大的空间，标记为「已使用」，返回一个**指针**。
  指针本身大小固定，可以存在栈上；但要拿到真正的数据，就必须顺着指针跳过去。

| | 栈 | 堆 |
|---|---|---|
| 分配速度 | 极快（移动栈指针） | 慢（要找空位、记账） |
| 访问速度 | 快（连续、缓存友好） | 慢（多一次指针跳转，缓存不友好） |
| 大小 | 编译期已知 | 运行期决定，可增长 |
| 谁来清理 | 函数返回自动弹出 | 必须有人负责释放——**这就是所有权要解决的问题** |

所有权要解决的问题归根结底是：**跟踪谁在用堆上的哪块数据、尽量减少重复数据、并且在不再使用时及时清理**。
一旦理解了所有权，你就不太需要老想着栈和堆了，但知道「所有权存在的目的是管理堆数据」有助于理解它为什么这样设计。

> 💡 小知识：`String` 占栈上 24 字节（64 位机器），里面是三个字：`ptr`（指向堆）、`len`（已用字节数）、`cap`（容量）。
> 字符内容在堆里。你可以在 `c04_ownership_move` 的步骤 2 里亲眼看到：`let s2 = s1;` 之后两个变量的 `as_ptr()` 一模一样，
> 因为只复制了那三个字，堆里的 `"hello"` 一动没动。

### 所有权规则（Ownership Rules）

先把规则背下来：

1. Rust 中每一个值都有一个**所有者（owner）**。
2. 同一时刻，一个值**只能有一个**所有者。
3. 当所有者离开作用域，这个值将被**丢弃（drop）**。

三句话，整章都是它们的推论。

### 变量作用域（Variable Scope）

作用域就是一个项在程序里有效的范围。

```rust
fn main() {
    {                           // s 在这里还没声明，不可用
        let s = "hello";        // 从这里开始 s 有效
        println!("{s}");        // 可以用 s 做事
    }                           // 作用域结束，s 不再有效
    // println!("{s}");         // ← 取消注释会 E0425：cannot find value `s` in this scope
}
```

到目前为止，`s`（一个字符串字面量，`&'static str`）和普通局部变量没有区别。关键差异在**堆上的类型**出现时。

### `String` 类型

字符串字面量 `"hello"` 是不可变的、大小在编译期已知，直接写进可执行文件的只读数据段。
但不是所有字符串都能在编译期知道（比如用户输入），所以有 `String`：**拥有所有权、分配在堆上、可增长**。

```rust
fn main() {
    let mut s = String::from("hello");  // 从字面量创建 String；:: 表示 from 是 String 命名空间下的关联函数
    s.push_str(", world!");             // 追加
    println!("{s}");                    // 输出: hello, world!
}
```

> 🧠 对比：`String` ≈ C++ 的 `std::string`、Java 的 `StringBuilder`、Swift 的 `String`（Swift 的 `String` 是值类型，COW 优化）。
> Rust 的字符串字面量 `&str` ≈ C 的 `const char*` + 长度，Swift 里最接近 `Substring`/`StaticString`。

### 内存与分配（Memory and Allocation）

字面量的内容在编译期已知，直接嵌入二进制，所以快。而 `String` 需要：

1. 运行时向分配器请求一块内存（`String::from` 内部做的事）；
2. 用完之后把内存还回去。

第 1 步所有语言都一样。第 2 步差别巨大：GC 语言自动做；C/C++ 靠你手动 `free`/`delete`（忘了就泄漏，多 free 就崩）。
Rust 的答案是：**内存在拥有它的变量离开作用域时自动归还**。

```rust
fn main() {
    {
        let s = String::from("hello"); // s 有效，向分配器申请了堆内存
        println!("{s}");
    } // 作用域结束：Rust 在这里自动调用一个特殊函数 drop，归还内存
}
```

这个模式在 C++ 里叫 **RAII**（Resource Acquisition Is Initialization，资源获取即初始化）：
用对象的生命周期绑定资源的生命周期。Rust 的 `drop` 就是 C++ 的析构函数。看起来很简单，但一旦多个变量指向同一块堆内存，事情就微妙了。

#### 变量与数据交互的方式：移动（Move）

先看整数：

```rust
fn main() {
    let x = 5;
    let y = x; // 把 5 绑定给 x，然后拷贝一份给 y
    println!("x = {x}, y = {y}");
}
```

整数大小固定、在栈上，拷贝一份没成本。再看 `String`：

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;
    println!("{s2}");
}
```

长得几乎一模一样，但行为完全不同。`s1` 在栈上是 `(ptr, len, cap)` 三个字。`let s2 = s1;` 会：

```text
执行前:                              执行后（move）:
 s1 ┌─────┐                           s1 ┌─────┐  ← 已失效（编译器标记为「已移走」）
    │ ptr ├──┐                           │ ptr │
    │ len │  │      ┌───┬───┬───┐        │ len │
    │ cap │  └────► │ h │ e │ l │ ...    └─────┘
    └─────┘         └───┴───┴───┘     s2 ┌─────┐
                                         │ ptr ├──┐
                                         │ len │  │   ← 同一块堆内存，没有复制
                                         │ cap │  └────►  "hello"
                                         └─────┘
```

如果 Rust 允许 `s1` 和 `s2` 同时有效，作用域结束时两个都会尝试释放同一块内存：**double free**，内存安全漏洞的经典来源。
所以 Rust 的做法是：赋值之后，`s1` 就**不再有效**。

```rust,compile_fail,E0382
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;

    println!("{s1}, world!");
}
```

```text
error[E0382]: borrow of moved value: `s1`
 --> ch04_move.rs:5:16
  |
2 |     let s1 = String::from("hello");
  |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
3 |     let s2 = s1;
  |              -- value moved here
4 |
5 |     println!("{s1}, world!");
  |                ^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let s2 = s1.clone();
  |                ++++++++
```

> 🧠 对比：别的语言里叫「浅拷贝」（shallow copy）：复制指针、长度、容量，但不复制堆数据。
> Rust 在浅拷贝之后**让旧变量失效**，所以它有个新名字：**移动（move）**。
> 对应 C++ 的移动语义（`std::move`），但有两点关键区别：
> 1. C++ 的被移动对象仍然「有效但未指定状态」，你还能不小心用它；Rust 的被移动变量编译期直接禁用。
> 2. Rust **默认就是移动**，不需要 `std::move`；想要拷贝才要显式 `.clone()`。

> 💡 小知识：**移动 = `memcpy` + 作废旧名字**。这是理解全章的心智模型。
> 实际生成的机器码就是复制栈上那几个字（有时被优化掉），然后编译器记住「`s1` 已经被搬走了，作用域结束时不要再 drop 它」。
> 没有运行时标志位（除非有条件移动，那时会有一个编译器生成的 drop flag，开销是一个字节）。

> 🔍 想不起名字时：「赋值之后原变量不能用了」→ **move**；报错里的 `borrow of moved value`、`use of moved value`、E0382。

#### 作用域与赋值

当你给一个已有变量赋新值时，旧值会**立即被 drop**：

```rust
fn main() {
    let mut s = String::from("hello");
    s = String::from("ahoy"); // "hello" 的堆内存在这一行被释放
    println!("{s}, world!");  // 输出: ahoy, world!
}
```

没有 GC 等待，没有泄漏。`c04_ownership_move` 的步骤 8 把这个过程打印了出来。

#### 变量与数据交互的方式：克隆（Clone）

真想要一份独立的深拷贝，用 `.clone()`：

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone(); // 堆内存也复制一份

    println!("s1 = {s1}, s2 = {s2}"); // 输出: s1 = hello, s2 = hello
}
```

`clone` 是**显式**的，因为它可能很贵（要分配堆内存、逐字节复制）。看到 `.clone()` 就知道「这里有开销」。
这是 Rust 的设计哲学之一：**昂贵的操作必须看得见**。

> 🛠️ 社区实践：新手被借用检查器逼急了，到处 `.clone()` 当「万能药」。这能编译通过，但会藏性能问题。
> 经验法则：先尝试借用（`&`）；其次看能不能改变数据结构；实在不行再 clone。clippy 的 `redundant_clone` 能抓到一些多余的 clone。
> 但在原型阶段，`.clone()` 解锁进度完全没问题，后面再优化。

#### 只在栈上的数据：Copy

整数的例子为什么没有 move？因为 `i32` 实现了 **`Copy` trait**：这类类型大小固定、完全在栈上，拷贝和移动没有区别，所以赋值后旧变量**仍然有效**。

```rust
fn main() {
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}"); // 两个都可用
}
```

哪些类型是 `Copy`：

- 所有整数类型（`u32`、`i64`…）、浮点（`f32`、`f64`）、`bool`、`char`
- 全部成员都是 `Copy` 的元组和数组：`(i32, f64)`、`[u8; 4]`
- 共享引用 `&T`（引用本身只是个指针）、函数指针、`Option<T>`（当 `T: Copy`）
- **不是** `Copy`：`String`、`Vec<T>`、`Box<T>`、`&mut T`、`Rc<T>` ……（任何需要 `Drop` 的类型都不能是 `Copy`）

规则：**类型或它的任何部分实现了 `Drop` ⇒ 不能再标注 `Copy`**。想给自己的类型加 `Copy`，要求所有字段都是 `Copy`。

```rust
#[derive(Debug, Clone, Copy)] // Copy 要求同时有 Clone
struct Point {
    x: f64,
    y: f64,
}

fn main() {
    let p = Point { x: 1.0, y: 2.0 };
    let q = p; // 按位拷贝
    println!("{p:?} {q:?}"); // 两个都能用
}
```

违反规则时：

```rust,compile_fail,E0204
#[derive(Clone, Copy)]
struct NotCopy {
    name: String,
}

fn main() {}
```

```text
error[E0204]: the trait `Copy` cannot be implemented for this type
 --> ch04_e0204.rs:2:8
  |
1 | #[derive(Clone, Copy)]
  |                 ---- in this derive macro expansion
2 | struct NotCopy {
  |        ^^^^^^^
3 |     name: String,
  |     ------------ this field does not implement `Copy`
```

```rust,compile_fail,E0184
#[derive(Clone, Copy)]
struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {}
}

fn main() {}
```

```text
error[E0184]: the trait `Copy` cannot be implemented for this type; the type has a destructor
 --> ch04_e0184.rs:2:8
  |
1 | #[derive(Clone, Copy)]
  |                 ---- in this derive macro expansion
2 | struct Guard;
  |        ^^^^^ `Copy` not allowed on types with destructors
  |
note: destructor declared here
 --> ch04_e0184.rs:5:5
  |
5 |     fn drop(&mut self) {}
  |     ^^^^^^^^^^^^^^^^^^
```

> 💡 小知识：`Copy` 是**标记 trait**（marker trait），没有方法。它只是告诉编译器「赋值时按位复制，别 move」。
> 你不能重载「拷贝行为」，这和 C++ 的拷贝构造函数不同：Rust 里 `Copy` 永远是 `memcpy`；要自定义复制逻辑只能实现 `Clone`。

### Copy / Clone / Move 对照表

| | Move（默认） | Clone | Copy |
|---|---|---|---|
| 怎么触发 | 赋值、传参、返回，什么都不写 | 显式 `.clone()` | 赋值、传参，什么都不写 |
| 堆数据 | 不复制，只转移所有权 | **深拷贝**（复制堆内容） | 不涉及堆 |
| 旧变量 | **失效** | 依然有效 | 依然有效 |
| 开销 | 一次栈上 `memcpy`，通常很小 | 可能很大（分配 + 复制） | 一次 `memcpy`（`[u8; 1000000]` 也是 Copy，复制仍很贵） |
| 能否自定义 | 否 | 可以手写 `impl Clone` | 否（只能 derive，要求字段都 `Copy`） |
| 例子 | `String`、`Vec`、`Box` | `String`、`Vec`、`Rc`（`Rc::clone` 只加计数） | `i32`、`f64`、`&T`、`(i32, bool)` |

> ⚠️ 坑：「Copy 就等于便宜」是误解。`[u8; 4096]` 也是 `Copy`，每次赋值/传参都拷贝 4 KB。
> 大数组放在栈上并按值传递会拖慢程序甚至栈溢出，应传引用 `&[u8; 4096]` 或放进 `Box`/`Vec`。

在 `c04_copy_vs_clone` 里，`Noisy` 实现了手写的 `Clone`，每次 clone 会打印一行，而 move 一行都不会打印——一眼看出两者的区别。

---

### 所有权与函数（Ownership and Functions）

**把值传给函数 = 赋值**：要么 move，要么 copy。

```rust
fn main() {
    let s = String::from("hello"); // s 进入作用域

    takes_ownership(s);            // s 的值移动进函数……
                                   // ……所以 s 在这里不再有效

    let x = 5;                     // x 进入作用域

    makes_copy(x);                 // i32 是 Copy，x 依然可用
    println!("{x}");               // 输出: 5
}                                  // x 先出作用域，然后 s。但 s 已被移走，什么也不会发生

fn takes_ownership(some_string: String) { // some_string 进入作用域
    println!("{some_string}");
}                                          // some_string 离开作用域，drop 被调用，内存释放

fn makes_copy(some_integer: i32) { // some_integer 进入作用域
    println!("{some_integer}");
}                                  // some_integer 离开作用域，没什么特别的
```

调用 `takes_ownership(s)` 之后再用 `s`，编译器会报 E0382，并且贴心地提示「考虑把参数改成借用」：

```rust,compile_fail,E0382
fn takes(s: String) {
    println!("{s}");
}

fn main() {
    let s = String::from("hi");
    takes(s);
    println!("{s}");
}
```

```text
error[E0382]: borrow of moved value: `s`
 --> ch04_fn.rs:8:16
  |
6 |     let s = String::from("hi");
  |         - move occurs because `s` has type `String`, which does not implement the `Copy` trait
7 |     takes(s);
  |           - value moved here
8 |     println!("{s}");
  |                ^ value borrowed here after move
  |
note: consider changing this parameter type in function `takes` to borrow instead if owning the value isn't necessary
 --> ch04_fn.rs:1:13
  |
1 | fn takes(s: String) {
  |    -----    ^^^^^^ this parameter takes ownership of the value
  |    |
  |    in this function
help: consider cloning the value if the performance cost is acceptable
  |
7 |     takes(s.clone());
  |            ++++++++
```

> 🧠 对比：Swift 里传一个 class 实例给函数，引用计数 +1，调用者还握着自己的引用，两边都能用。
> Rust 默认是「交接」：我给你了，我就没了。想保留就借（`&`）或 clone。
> 这是 Rust 和 Swift/Java 心智模型最大的差别，也是新手最不习惯的地方。

### 返回值与作用域（Return Values and Scope）

返回值同样可以转移所有权：

```rust
fn main() {
    let s1 = gives_ownership();         // 返回值的所有权移给 s1
    let s2 = String::from("hello");     // s2 进入作用域
    let s3 = takes_and_gives_back(s2);  // s2 被移进函数，函数又把返回值移给 s3
    println!("{s1} {s3}");
}                                       // s3、s1 离开作用域被 drop；s2 已被移走，什么也不会发生

fn gives_ownership() -> String {
    let some_string = String::from("yours");
    some_string                         // 返回，所有权移出函数
}

fn takes_and_gives_back(a_string: String) -> String {
    a_string // 原样返回
}
```

变量的所有权每次都遵循同一个模式：**赋给另一个变量时移动；持有堆数据的变量离开作用域时，除非数据已被移走，否则会被 `drop`**。

如果函数只想「用一下」又不想拿走所有权，每次都得把值再返回出来——这很啰嗦：

```rust
fn main() {
    let s1 = String::from("hello");
    let (s2, len) = calculate_length(s1); // 为了拿回 s，只好让函数返回一个元组
    println!("The length of '{s2}' is {len}.");
}

fn calculate_length(s: String) -> (String, usize) {
    let length = s.len(); // len() 返回字符串的字节长度
    (s, length)
}
```

> ⚠️ 坑：这就是书里说的「返回元组还所有权」反模式（`c04_ownership_move` 步骤 7）。
> 真实代码里遇到这种写法，99% 应该改成借用。下一节就是解法：**引用（reference）**。

---

## 补充：值是怎么被释放的——Drop 与 RAII

> 官方书里把 `Drop` 放到第 15 章。但从所有权出发，你马上就会好奇「到底哪一行释放的、什么顺序」。这里先讲清楚。
> 配套 demo：`cargo run -p lab --bin c04_drop_raii`

### `Drop` trait

任何类型都可以实现 `Drop`，在值被销毁的那一刻执行自定义逻辑（关闭文件、解锁、打印日志……）：

```rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("销毁 {}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    let _b = Noisy("b");
    let _c = Noisy("c");
    println!("main 即将结束");
}
// 输出:
// main 即将结束
// 销毁 c
// 销毁 b
// 销毁 a
```

### drop 的顺序规则（背下来，debug 时很有用）

| 场景 | 顺序 |
|---|---|
| 同一作用域的局部变量 | **声明的逆序**（后声明的先 drop）——和 C++ 一致 |
| 结构体 / 元组的字段 | 先执行该类型自己的 `Drop::drop`，然后字段**按声明顺序** drop |
| `Vec` / 数组 / 切片的元素 | **按下标顺序**（0, 1, 2…）——和局部变量相反！ |
| 临时值 | 所在**语句结束**时 drop |
| 被 move 走的变量 | 原变量不再负责；新主人所在作用域结束时才 drop |
| 重新赋值 `x = new` | 旧值**立刻** drop（在新值构造完之后） |
| 遮蔽（shadowing）`let x = …; let x = …;` | 旧值**不会**提前 drop，一直活到作用域结束 |

`c04_drop_raii` 逐条验证了这张表，输出（节选）：

```text
── 步骤 2：结构体：自己的 drop 先，字段按声明顺序 ──
  - Holder 自己的 drop 先执行（此时字段还都在：first / second）
  - 销毁 first
  - 销毁 second

── 步骤 3：Vec / 数组：元素按下标顺序 drop（和局部变量相反！） ──
  - 销毁 v0
  - 销毁 v1
  - 销毁 v2
```

### 手动提前释放：`std::mem::drop`

```rust
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("销毁 {}", self.0);
    }
}

fn main() {
    let early = Noisy("early");
    println!("准备提前释放");
    drop(early); // 就是个空函数 fn drop<T>(_x: T) {}：参数按值移进去，函数结束时被销毁
    println!("early 已经没了，不能再用");
}
// 输出:
// 准备提前释放
// 销毁 early
// early 已经没了，不能再用
```

**你不能直接调用 `x.drop()`**，否则离开作用域时会 double drop：

```rust,compile_fail,E0040
struct Noisy;

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("bye");
    }
}

fn main() {
    let n = Noisy;
    n.drop();
}
```

```text
error[E0040]: explicit use of destructor method
  --> ch04_e0040.rs:11:7
   |
11 |     n.drop();
   |       ^^^^ explicit destructor calls not allowed
   |
help: consider using `drop` function
   |
11 -     n.drop();
11 +     drop(n);
   |
```

### `let _ = x` 与 `let _x = x` 的天壤之别

```rust
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("销毁 {}", self.0);
    }
}

fn main() {
    let _ = Noisy("下划线");   // `_` 不是变量：值没绑定到任何东西，这一行结束就销毁
    println!("上一行已经销毁了");
    let _keep = Noisy("_keep"); // `_keep` 是真变量（只是告诉编译器别警告未使用），活到作用域结束
    println!("上一行还活着");
}
// 输出:
// 销毁 下划线
// 上一行已经销毁了
// 上一行还活着
// 销毁 _keep
```

> ⚠️ 坑：写 RAII 守卫时，如果写成 `let _ = mutex.lock().unwrap();`，**锁立即释放**，保护范围是零！要写 `let _guard = mutex.lock().unwrap();`。

### RAII 守卫：提前返回、`?`、panic 也会清理

```rust
struct Guard(&'static str);

impl Guard {
    fn enter(label: &'static str) -> Guard {
        println!(">> 进入 {label}");
        Guard(label)
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        println!("<< 离开 {}", self.0);
    }
}

fn work(flag: bool) -> &'static str {
    let _g = Guard::enter("work");
    if flag {
        return "提前返回"; // 守卫依然会在这里被 drop
    }
    "走到末尾"
}

fn main() {
    println!("{}", work(true));
    println!("{}", work(false));
}
// 输出:
// >> 进入 work
// << 离开 work
// 提前返回
// >> 进入 work
// << 离开 work
// 走到末尾
```

标准库里 `MutexGuard`（解锁）、`File`（关闭）、`RefMut`（释放可变借用）、`Rc`（计数 -1）、`Vec`（释放缓冲区）都是同一个套路。
panic 展开（unwind）时栈上的值同样会 drop（`c04_drop_raii` 步骤 11 用 `catch_unwind` 演示）。

> 🧠 对比：
> - **C++**：完全等价于 RAII/析构函数。区别是 C++ 的移动后对象还会再被析构（所以要有「moved-from」状态）；Rust 的移走的变量根本不会再 drop。
> - **Swift**：`deinit` 在最后一个强引用消失时调用，时机取决于引用计数；Rust 的 drop 时机在**编译期**就确定（作用域结束）。
> - **ObjC/Swift 的 `defer`**、Go 的 `defer`：Rust 里用 RAII 守卫替代。没有 `defer` 关键字，但社区有 `scopeguard` crate。
> - **Java/Python**：`try-with-resources` / `with`。Rust 不需要语法，作用域结束天然就是 `with` 结束。

> 💡 小知识：`std::mem::forget(x)` 可以让值「不执行 drop」——在 Rust 里**泄漏内存是安全的**（不会引起未定义行为），只是浪费。
> 所以 Rust 不保证「drop 一定被调用」（比如 `Rc` 循环引用、`forget`、进程直接 `exit`）。不要把安全性建立在析构一定会跑上。

> 🔍 想不起名字时：「离开作用域自动清理」→ **RAII / Drop / 析构**；「提前手动释放」→ `drop(x)`；「故意不释放」→ `mem::forget`。

---

## 补充：值的搬运细节——部分移动、循环、闭包、match

> 配套 demo：`cargo run -p lab --bin c04_partial_move_and_mem`

### 部分移动（partial move）

从结构体里搬走一个字段，剩下的字段仍然可用，但整个结构体不能再整体使用：

```rust,compile_fail,E0382
#[derive(Debug)]
struct Person {
    name: String,
    age: u32,
}

fn main() {
    let p = Person { name: String::from("小红"), age: 18 };
    let name = p.name;
    println!("{name} {}", p.age); // OK：age 没被搬走
    println!("{p:?}");            // 错：p 已经被部分移动
}
```

```text
error[E0382]: borrow of partially moved value: `p`
  --> ch04_partial.rs:11:16
   |
 9 |     let name = p.name;
   |                ------ value partially moved here
10 |     println!("{name} {}", p.age);
11 |     println!("{p:?}");
   |                ^ value borrowed here after partial move
   |
   = note: partial move occurs because `p.name` has type `String`, which does not implement the `Copy` trait
```

> ⚠️ 坑：**实现了 `Drop` 的类型不允许部分移动**（E0509），因为 `drop(&mut self)` 需要完整的 `self`：

```rust,compile_fail,E0509
struct Holder {
    first: String,
}

impl Drop for Holder {
    fn drop(&mut self) {}
}

fn main() {
    let h = Holder { first: String::from("a") };
    let f = h.first;
    println!("{f}");
}
```

```text
error[E0509]: cannot move out of type `Holder`, which implements the `Drop` trait
  --> ch04_e0509.rs:11:13
   |
11 |     let f = h.first;
   |             ^^^^^^^
   |             |
   |             cannot move out of here
   |             move occurs because `h.first` has type `String`, which does not implement the `Copy` trait
   |
help: consider borrowing here
   |
11 |     let f = &h.first;
   |             +
help: consider cloning the value if the performance cost is acceptable
   |
11 |     let f = h.first.clone();
   |                    ++++++++
```

### 循环里的 move

`for x in vec` 调用 `vec.into_iter()`，**把整个 `Vec` 搬进迭代器**；循环之后 `vec` 没了：

```rust,compile_fail,E0382
fn main() {
    let names = vec![String::from("a"), String::from("b")];
    for n in names {
        println!("{n}");
    }
    println!("{}", names.len());
}
```

```text
error[E0382]: borrow of moved value: `names`
   --> ch04_loop.rs:6:20
    |
  2 |     let names = vec![String::from("a"), String::from("b")];
    |         ----- move occurs because `names` has type `Vec<String>`, which does not implement the `Copy` trait
  3 |     for n in names {
    |              ----- `names` moved due to this implicit call to `.into_iter()`
...
  6 |     println!("{}", names.len());
    |                    ^^^^^ value borrowed here after move
    |
note: `into_iter` takes ownership of the receiver `self`, which moves `names`
    --> .../library/core/src/iter/traits/collect.rs:312:18
    |
312 |     fn into_iter(self) -> Self::IntoIter;
    |                  ^^^^
help: consider iterating over a slice of the `Vec<String>`'s content to avoid moving into the `for` loop
    |
  3 |     for n in &names {
    |              +
```

三种遍历方式的区别（后面第 13 章还会详细讲）：

| 写法 | 元素类型 | 集合之后还能用吗 |
|---|---|---|
| `for x in &v` / `v.iter()` | `&T` | 能 |
| `for x in &mut v` / `v.iter_mut()` | `&mut T` | 能 |
| `for x in v` / `v.into_iter()` | `T`（拥有） | **不能**（被消耗） |

在循环体里无条件地把外部变量 move 掉，也会被抓到：

```rust,compile_fail,E0382
fn main() {
    let s = String::from("x");
    for _ in 0..2 {
        drop(s);
    }
}
```

```text
error[E0382]: use of moved value: `s`
 --> ch04_e0382_ref_in_loop.rs:4:14
  |
2 |     let s = String::from("x");
  |         - move occurs because `s` has type `String`, which does not implement the `Copy` trait
3 |     for _ in 0..2 {
  |     ------------- inside of this loop
4 |         drop(s);
  |              ^ value moved here, in previous iteration of loop
  |
help: consider cloning the value if the performance cost is acceptable
  |
4 |         drop(s.clone());
  |               ++++++++
```

### 闭包里的 move

`move` 闭包把用到的变量**搬进**闭包；之后外面不能再用（除非是 `Copy`）：

```rust,compile_fail,E0382
fn main() {
    let s = String::from("hi");
    let f = move || println!("{s}");
    f();
    println!("{s}");
}
```

```text
error[E0382]: borrow of moved value: `s`
 --> ch04_closure.rs:5:16
  |
2 |     let s = String::from("hi");
  |         - move occurs because `s` has type `String`, which does not implement the `Copy` trait
3 |     let f = move || println!("{s}");
  |             -------            - variable moved due to use in closure
  |             |
  |             value moved into closure here
4 |     f();
5 |     println!("{s}");
  |                ^ value borrowed here after move
  |
help: consider cloning the value before moving it into the closure
  |
3 ~     let value = s.clone();
4 ~     let f = move || println!("{value}");
  |
```

闭包与所有权的完整故事在[第 13 章](ch13-closures-iterators.md)（`Fn`/`FnMut`/`FnOnce`）和[第 16 章](ch16-concurrency.md)（`thread::spawn` 必须 `move`）。

### `match` 里的 move

模式里绑定非 `Copy` 的内容会**搬走**，绑定引用则不会：

```rust
#[derive(Debug)]
enum Message {
    Text(String),
    Ping,
}

fn main() {
    let msg = Message::Text("你好".to_string());
    match &msg {
        // 匹配 &Message：s 的类型是 &String，不搬走
        Message::Text(s) => println!("借用匹配：{s}"),
        Message::Ping => println!("ping"),
    }
    println!("msg 仍可用：{msg:?}");

    match msg {
        // 直接匹配值：s 是 String，从 msg 里搬了出来
        Message::Text(s) => println!("s 拥有了字符串：{s}"),
        Message::Ping => println!("ping"),
    }
    // println!("{msg:?}"); // ← E0382：msg 已被部分移动
}
```

> 💡 小知识：这里用到的是「**默认绑定模式**（default binding modes，又叫 match ergonomics）」：
> 当你匹配的是引用，编译器自动把模式里的绑定变成引用。旧写法是 `Message::Text(ref s)`，现在只在少数情况才需要。第 19 章详述。

### `&mut` 后面搬不走东西——`mem::take` / `mem::replace` / `mem::swap` / `Option::take`

通过 `&mut T` 你可以**修改**数据，但不能把里面的东西**搬走**，因为搬走之后原位置就是个「空洞」，而这个 `&mut` 的主人期待原位置依然有效：

```rust,compile_fail,E0507
struct Node {
    name: String,
}

fn take_name(n: &mut Node) -> String {
    n.name
}

fn main() {
    let mut n = Node { name: String::from("a") };
    println!("{}", take_name(&mut n));
}
```

```text
error[E0507]: cannot move out of `n.name` which is behind a mutable reference
 --> ch04_e0507.rs:6:5
  |
6 |     n.name
  |     ^^^^^^ move occurs because `n.name` has type `String`, which does not implement the `Copy` trait
  |
help: consider cloning the value if the performance cost is acceptable
  |
6 |     n.name.clone()
  |           ++++++++
```

出路是：**搬走的同时，在原位置留一个替代品**。标准库提供了一组工具（都在 `std::mem` 里，加上 `Option` 自己的方法）：

| 想做什么 | 写法 | 原位置留下 |
|---|---|---|
| 取走，留下默认值 | `mem::take(&mut x)`（要求 `T: Default`） | `T::default()`（`String` 是 `""`，`Vec` 是 `[]`，`Option` 是 `None`） |
| 取走，换上指定值 | `mem::replace(&mut x, new)` | `new` |
| 两个位置互换 | `mem::swap(&mut a, &mut b)` | 对方的值 |
| 取走 `Option` 里的值 | `opt.take()` | `None` |
| 取走并替换 `Option` | `opt.replace(v)` | `Some(v)` |

```rust
use std::mem;

#[derive(Debug, Default)]
struct Node {
    name: String,
    children: Vec<String>,
    next: Option<Box<Node>>,
}

fn main() {
    let mut node = Node { name: "根".to_string(), children: vec!["a".into(), "b".into()], next: None };
    let r = &mut node;

    let old_name = mem::take(&mut r.name); // 取走，原处留下空字符串
    println!("取走 {old_name:?}，原处 {:?}", r.name);

    let old_children = mem::replace(&mut r.children, vec!["新的孩子".to_string()]);
    println!("取走 {old_children:?}，换成 {:?}", r.children);

    let mut other = vec!["x".to_string()];
    mem::swap(&mut r.children, &mut other);
    println!("交换后 node.children = {:?}，other = {other:?}", r.children);

    // Option::take：链表、树、状态机里最常用
    let mut list = Node { name: "头".into(), next: Some(Box::new(Node::default())), ..Default::default() };
    let second = list.next.take();
    println!("take 之后 list.next 是 None 吗？{}，摘下的节点 name = {:?}", list.next.is_none(), second.map(|b| b.name));
}
// 输出:
// 取走 "根"，原处 ""
// 取走 ["a", "b"]，换成 ["新的孩子"]
// 交换后 node.children = ["x"]，other = ["新的孩子"]
// take 之后 list.next 是 None 吗？true，摘下的节点 name = Some("")
```

典型应用——在 `&mut self` 方法里「改状态并取走旧状态」：

```rust
use std::mem;

#[derive(Debug)]
enum Conn {
    Idle,
    Busy(String),
}

impl Conn {
    fn finish(&mut self) -> Option<String> {
        // 想把 Busy 里的 String 搬出来，同时把自己改成 Idle：
        match mem::replace(self, Conn::Idle) {
            Conn::Busy(job) => Some(job),
            Conn::Idle => None,
        }
    }
}

fn main() {
    let mut c = Conn::Busy("下载文件".to_string());
    println!("{:?} → 状态 {c:?}", c.finish());
    println!("{:?}", c.finish());
}
// 输出:
// Some("下载文件") → 状态 Idle
// None
```

> 🛠️ 社区实践：`mem::take` / `mem::replace` 是写状态机、链表、缓冲区交换时的家常便饭。
> 在 [p06_state_machine](ch06-enums-and-match.md) 里，`Order::handle(&mut self, …)` 就是 `mem::take(&mut self.state)` 取出状态、消耗它得到新状态、再放回去。
> 想做「失败时恢复原样」，可以像 p06 那样让错误携带旧状态返回。

> 🔍 想不起名字时：「从 &mut 里拿出一个值」「给结构体字段留个空位」→ `mem::take` / `mem::replace` / `Option::take`。

---

## 4.2 引用与借用（References and Borrowing）

> 配套 demo：`cargo run -p lab --bin c04_borrowing`

上一节末尾那个「啰嗦的元组」问题，Rust 的解法是：**引用（reference）**。
引用像一个指针：它给你一个地址，顺着地址能访问数据；但与裸指针不同，**引用在其生命周期内保证指向某个有效值**。

```rust
fn main() {
    let s1 = String::from("hello");

    let len = calculate_length(&s1); // 传的是 s1 的引用，所有权没动

    println!("The length of '{s1}' is {len}."); // s1 依然可用
}

fn calculate_length(s: &String) -> usize { // s 是 String 的引用
    s.len()
} // s 离开作用域，但它不拥有数据，所以什么也不会被 drop
// 输出: The length of 'hello' is 5.
```

`&s1` 创建一个**指向** `s1` 的引用，但不拥有它。内存布局：

```text
 s (栈, &String)       s1 (栈, String)             堆
┌──────┐            ┌─────────┐
│ ptr  ├──────────► │ ptr ────┼────────────►  ┌───┬───┬───┬───┬───┐
└──────┘            │ len = 5 │               │ h │ e │ l │ l │ o │
                    │ cap = 5 │               └───┴───┴───┴───┴───┘
                    └─────────┘
```

我们把「创建引用」这个动作叫**借用（borrowing）**：就像现实里，你借了别人的东西，用完要还；它依然是别人的。

与 `&` 相反的操作是**解引用（dereference）**，用 `*` 运算符：

```rust
fn main() {
    let x = 5;
    let r = &x;
    assert_eq!(5, *r);  // *r 取出 r 指向的值
    // assert_eq!(5, r); // 编译错误：不能拿 i32 和 &i32 比较（E0277）

    let s = String::from("hello");
    let rs = &&&s;
    println!("{}", rs.len()); // 方法调用会自动解引用，多少层 & 都无所谓
}
```

> 💡 小知识：方法调用 `x.method()` 时，编译器会自动尝试 `x`、`&x`、`&mut x`、`*x`……直到类型匹配（**自动引用/解引用**）。
> 所以 Rust 里没有 C 的 `->`。但 `==`、算术运算符等**不会**自动解引用，需要手动写 `*`。

### 默认不可修改借来的东西

```rust,compile_fail,E0596
fn change(some_string: &String) {
    some_string.push_str(", world");
}

fn main() {
    let s = String::from("hello");
    change(&s);
}
```

```text
error[E0596]: cannot borrow `*some_string` as mutable, as it is behind a `&` reference
 --> ch04_e0596b.rs:2:5
  |
2 |     some_string.push_str(", world");
  |     ^^^^^^^^^^^ `some_string` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
1 | fn change(some_string: &mut String) {
  |                         +++
```

正如变量默认不可变，引用默认也不可变（`&T` 叫**共享引用 / 不可变引用**）。

### 可变引用（Mutable References）

用 `&mut` 创建**可变引用**；被借用的变量本身也必须声明为 `mut`：

```rust
fn main() {
    let mut s = String::from("hello");

    change(&mut s);

    println!("{s}"); // 输出: hello, world
}

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}
```

**关键限制：同一时刻，对同一个值只能有一个可变引用。**

```rust,compile_fail,E0499
fn main() {
    let mut s = String::from("hello");

    let r1 = &mut s;
    let r2 = &mut s;

    println!("{r1}, {r2}");
}
```

```text
error[E0499]: cannot borrow `s` as mutable more than once at a time
 --> ch04_e0499.rs:5:14
  |
4 |     let r1 = &mut s;
  |              ------ first mutable borrow occurs here
5 |     let r2 = &mut s;
  |              ^^^^^^ second mutable borrow occurs here
6 |
7 |     println!("{r1}, {r2}");
  |                -- first borrow later used here
```

这条规则让 Rust 能在**编译期**防止**数据竞争（data race）**。数据竞争发生在三个条件同时满足时：

1. 两个或更多指针同时访问同一数据；
2. 至少有一个指针在写数据；
3. 没有任何机制同步对数据的访问。

数据竞争会导致未定义行为，运行时很难调试。Rust 直接拒绝编译这样的代码。
可以用花括号创建新作用域，让可变引用「先后」存在（而不是「同时」）：

```rust
fn main() {
    let mut s = String::from("hello");

    {
        let r1 = &mut s;
        r1.push('!');
    } // r1 在这里离开作用域，之后可以再借

    let r2 = &mut s;
    r2.push('?');
    println!("{r2}"); // 输出: hello!?
}
```

**不可变引用与可变引用也不能同时存在**：

```rust,compile_fail,E0502
fn main() {
    let mut s = String::from("hello");

    let r1 = &s;
    let r2 = &mut s;

    println!("{r1}, {r2}");
}
```

```text
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
 --> ch04_e0502.rs:5:14
  |
4 |     let r1 = &s;
  |              -- immutable borrow occurs here
5 |     let r2 = &mut s;
  |              ^^^^^^ mutable borrow occurs here
6 |
7 |     println!("{r1}, {r2}");
  |                -- immutable borrow later used here
```

直觉：读者不希望读的过程中，数据被人偷偷改掉。但**多个读者同时读**当然没问题。

### 引用的规则（The Rules of References）

1. 任意时刻，**要么**有**一个**可变引用，**要么**有**任意多个**不可变引用——**读者共享 XOR 写者独占**。
2. 引用必须总是有效（不能悬垂）。

这是借用检查器（borrow checker）的核心。把它刻进脑子里，本章后面所有错误信息都是这两条的变形。

> 🧠 对比：
> - **Swift** 有同源的概念叫「**独占访问法则**（law of exclusivity）」：对一个变量的修改访问不能与其他访问重叠。
>   Swift 对简单情形在编译期检查，复杂情形（class 属性、闭包捕获）退化成**运行时**检查（崩溃报 `Simultaneous accesses`）。
>   Rust 把它全部放在**编译期**，且适用于所有引用，代价是编译器更挑剔。
> - **C++**：`vector<int> v; for (auto& x : v) v.push_back(x);` 是**未定义行为**（迭代器失效），编译器不管。
>   Rust 里同样的写法直接 E0502（见下面）。
> - **Go/Java**：靠 `sync.Mutex`、`synchronized` 和 race detector，在运行期发现问题。
> - **Rust 的 `RefCell<T>`/`Mutex<T>`**：把同样的「共享 XOR 独占」规则挪到**运行期**检查（违反就 panic/阻塞），见第 15、16 章。

### 迭代器失效：这条规则保护你的真实场景

```rust,compile_fail,E0502
fn main() {
    let mut v = vec![1, 2, 3];
    for x in &v {
        v.push(*x);
    }
}
```

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> ch04_e0502_iter.rs:4:9
  |
3 |     for x in &v {
  |              --
  |              |
  |              immutable borrow occurs here
  |              immutable borrow later used here
4 |         v.push(*x);
  |         ^^^^^^^^^^ mutable borrow occurs here
```

同理，持有 `&v[0]` 的时候 `push`——`push` 可能触发扩容、搬走整个缓冲区，`first` 就悬垂了：

```rust,compile_fail,E0502
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> ch04_e0502_push.rs:4:5
  |
3 |     let first = &v[0];
  |                  - immutable borrow occurs here
4 |     v.push(4);
  |     ^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here
```

### 非词法生命周期（NLL, Non-Lexical Lifetimes）

引用的作用域从声明开始，到**最后一次被使用**为止——不是到花括号结束。

```rust
fn main() {
    let mut s = String::from("hello");

    let r1 = &s; // OK
    let r2 = &s; // OK
    println!("{r1} and {r2}"); // r1、r2 在此之后不再使用，借用结束

    let r3 = &mut s; // OK！此时没有活着的不可变引用
    r3.push_str("!");
    println!("{r3}"); // 输出: hello!
}
```

> 💡 小知识：NLL 在 Rust 2018（1.31）之前不存在，早期版本里上面的代码会报错，因为借用一直持续到词法作用域末尾。
> 现在检查器是基于**控制流图**分析「每个引用在哪些程序点之后还会被用到」，所以更聪明。
> 这就是为什么 `c04_borrowing` 步骤 4/5 里把 `println!("{first}")` 挪到 `push` 之后才会报错，挪前面就不会。

> 🔍 想不起名字时：「引用用完就自动释放借用」→ **NLL**；「借用最后一次使用」→ liveness。

### 两阶段借用（Two-Phase Borrows）

```rust
fn main() {
    let mut w = vec![10, 20];
    w.push(w.len()); // 能编译！
    println!("{w:?}"); // 输出: [10, 20, 2]
}
```

朴素分析：`w.push(..)` 先拿 `&mut w`，参数里又读 `w.len()`，应该冲突才对？
实际上编译器把方法调用的 `&mut` 分成两阶段：先「**预约**（reservation）」（此时只相当于共享借用），参数求值完后才「**激活**（activation）」。
但如果你把 `&mut` 提前**激活**（先绑定到变量），就不行了：

```rust,compile_fail,E0502
fn main() {
    let mut w = vec![10, 20];
    let r = &mut w;
    r.push(w.len());
}
```

```text
error[E0502]: cannot borrow `w` as immutable because it is also borrowed as mutable
 --> p2.rs:4:12
  |
3 |     let r = &mut w;
  |             ------ mutable borrow occurs here
4 |     r.push(w.len());
  |       ---- ^ immutable borrow occurs here
  |       |
  |       mutable borrow later used by call
```

### 重借用（Reborrowing）

`&mut T` 不是 `Copy`，传给函数似乎会「搬走」，但你可以连续传两次：

```rust
fn bump(n: &mut i32) {
    *n += 1;
}

fn main() {
    let mut counter = 0;
    let rc = &mut counter;
    bump(rc); // 实际上是 bump(&mut *rc)：编译器自动做了「重借用」
    bump(rc); // 所以 rc 在这里依然可用
    bump(&mut *rc); // 显式写出来是一样的
    *rc += 10;
    println!("{counter}"); // 输出: 13
}
```

`&mut *rc` 的意思是「解引用 `rc` 得到 `counter` 本身，再对它取一次新的 `&mut`」，这个**子借用**活着的时候，**父引用 `rc` 被冻结**；子借用结束，父引用恢复。

### `&mut` 的独占性与 `split_at_mut`

编译器看到 `&mut arr[0]` 和 `&mut arr[3]` 会担心它们重叠（它不知道下标不同意味着内存不重叠）：

```rust,compile_fail,E0499
fn main() {
    let mut arr = [1, 2, 3, 4];
    let a = &mut arr[0];
    let b = &mut arr[3];
    *a += 1;
    *b += 1;
}
```

```text
error[E0499]: cannot borrow `arr[_]` as mutable more than once at a time
 --> ch04_e0499_arr.rs:4:13
  |
3 |     let a = &mut arr[0];
  |             ----------- first mutable borrow occurs here
4 |     let b = &mut arr[3];
  |             ^^^^^^^^^^^ second mutable borrow occurs here
5 |     *a += 1;
  |     ------- first borrow later used here
  |
  = help: use `.split_at_mut(position)` to obtain two mutable non-overlapping sub-slices
```

标准库已经替你证明了安全性：

```rust
fn main() {
    let mut arr = [1, 2, 3, 4, 5, 6];

    // 方法一：split_at_mut 拆成两段互不重叠的 &mut 切片
    let (left, right) = arr.split_at_mut(3);
    left[0] = 100;
    right[0] = 400;
    std::mem::swap(&mut left[1], &mut right[1]);
    println!("{arr:?}"); // 输出: [100, 5, 3, 400, 2, 6]

    // 方法二：get_disjoint_mut（Rust 1.86 起稳定）一次借出多个不同下标
    let mut a = [1, 2, 3, 4];
    if let Ok([x, y]) = a.get_disjoint_mut([0, 3]) {
        std::mem::swap(x, y);
    }
    println!("{a:?}"); // 输出: [4, 2, 3, 1]
}
```

> 🛠️ 社区实践：`iter_mut()`、`chunks_mut()`、`split_first_mut()`、`swap(i, j)`、`slice::swap_with_slice` 也是「拿多个 `&mut` 又不违反规则」的常用工具。
> 自己写这类函数需要 `unsafe`——标准库的 `split_at_mut` 内部就是 `unsafe` 包着安全接口，这正是 `unsafe` 的典型用法（第 20 章）。

**结构体不同字段**可以同时可变借用（编译器看得见字段）：

```rust
struct Pair {
    a: String,
    b: String,
}

fn main() {
    let mut pair = Pair { a: "A".into(), b: "B".into() };
    let ra = &mut pair.a;
    let rb = &mut pair.b; // 不同字段：OK
    ra.push('1');
    rb.push('2');
    println!("{} {}", pair.a, pair.b); // 输出: A1 B2
}
```

但如果通过**方法**借（`pair.a_mut()`、`pair.b_mut()`），编译器只看签名，认为整个 `pair` 被借走了——这是 getter 设计里的经典局限（社区常见做法：返回元组 `(&mut A, &mut B)` 或把字段拆成独立结构）。

### 悬垂引用（Dangling References）

指针语言里，**悬垂指针**指向的内存已被释放或分配给了别人。Rust 保证：引用永远不悬垂。

```rust,compile_fail,E0106
fn dangle() -> &String {
    let s = String::from("hello");
    &s
}

fn main() {
    let reference_to_nothing = dangle();
}
```

```text
error[E0106]: missing lifetime specifier
 --> ch04_e0106.rs:1:16
  |
1 | fn dangle() -> &String {
  |                ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
help: consider using the `'static` lifetime, but this is uncommon unless you're returning a borrowed value from a `const` or a `static`
  |
1 | fn dangle() -> &'static String {
  |                 +++++++
help: instead, you are more likely to want to return an owned value
  |
1 - fn dangle() -> &String {
1 + fn dangle() -> String {
  |
```

这个错误涉及**生命周期**（第 10 章）。简单说：返回的引用没有任何参数可以「借自」，所以编译器要你说明它的生命周期。即使加上生命周期，你也过不了：

```rust,compile_fail,E0515
fn dangle<'a>() -> &'a String {
    let s = String::from("hello");
    &s
}

fn main() {
    let r = dangle();
    println!("{r}");
}
```

```text
error[E0515]: cannot return reference to local variable `s`
 --> ch04_e0515.rs:3:5
  |
3 |     &s
  |     ^^ returns a reference to data owned by the current function
```

`s` 在函数末尾被 drop，返回的引用就会悬垂。**解法：直接返回所有权。**

```rust
fn no_dangle() -> String {
    let s = String::from("hello");
    s // 所有权移出函数，没有被释放
}

fn main() {
    println!("{}", no_dangle());
}
```

其他几种常见的「借用与所有权冲突」：

```rust,compile_fail,E0597
fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("{r}");
}
```

```text
error[E0597]: `x` does not live long enough
 --> ch04_e0597.rs:5:13
  |
4 |         let x = 5;
  |             - binding `x` declared here
5 |         r = &x;
  |             ^^ borrowed value does not live long enough
6 |     }
  |     - `x` dropped here while still borrowed
7 |     println!("{r}");
  |                - borrow later used here
```

```rust,compile_fail,E0505
fn main() {
    let s = String::from("hi");
    let r = &s;
    let t = s;
    println!("{r} {t}");
}
```

```text
error[E0505]: cannot move out of `s` because it is borrowed
 --> ch04_e0505.rs:4:13
  |
2 |     let s = String::from("hi");
  |         - binding `s` declared here
3 |     let r = &s;
  |             -- borrow of `s` occurs here
4 |     let t = s;
  |             ^ move out of `s` occurs here
5 |     println!("{r} {t}");
  |                - borrow later used here
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let r = &s.clone();
  |               ++++++++
```

```rust,compile_fail,E0506
fn main() {
    let mut x = 5;
    let r = &x;
    x = 6;
    println!("{r}");
}
```

```text
error[E0506]: cannot assign to `x` because it is borrowed
 --> ch04_e0506.rs:4:5
  |
3 |     let r = &x;
  |             -- `x` is borrowed here
4 |     x = 6;
  |     ^^^^^ `x` is assigned to here but it was already borrowed
5 |     println!("{r}");
  |                - borrow later used here
```

```rust,compile_fail,E0716
fn main() {
    let s: &str = String::from("temp").as_str();
    println!("{s}");
}
```

```text
error[E0716]: temporary value dropped while borrowed
 --> ch04_e0716.rs:2:19
  |
2 |     let s: &str = String::from("temp").as_str();
  |                   ^^^^^^^^^^^^^^^^^^^^         - temporary value is freed at the end of this statement
  |                   |
  |                   creates a temporary value which is freed while still in use
3 |     println!("{s}");
  |                - borrow later used here
  |
help: consider using a `let` binding to create a longer lived value
  |
2 ~     let binding = String::from("temp");
3 ~     let s: &str = binding.as_str();
  |
```

记忆法：

| 报错码 | 白话 |
|---|---|
| E0382 | 值已经被**搬走**了你还想用 |
| E0499 | 同时两个 `&mut` |
| E0502 | 有 `&` 的时候想 `&mut`（或反过来） |
| E0505 | 值被**借着**，你却想把它搬走 |
| E0506 | 值被借着，你却想给它**赋新值** |
| E0507 | 想从引用/借用后面把值**搬出来** |
| E0515 | 想返回指向**局部变量**的引用 |
| E0597 | 引用比它指向的值**活得久** |
| E0716 | 引用指向一个**临时值**，临时值语句末尾就没了 |
| E0106 | 返回引用但编译器不知道它借自谁（缺生命周期） |

> 🛠️ 社区实践：被借用检查器卡住时的「排查顺序」：
> 1. 读报错里的三处标注（「借用发生在这」「冲突发生在这」「后面又用到了」），**缩短**第一处借用的使用范围；
> 2. 把「先读出来、克隆小数据、收集索引」之后再修改；
> 3. 把数据拆成独立字段/独立结构，让借用互不干扰；
> 4. 用 `mem::take` / `Option::take` 取出所有权；
> 5. 最后才考虑 `clone()`、`Rc<RefCell<T>>`（往往是设计信号：也许数据结构需要改）。

### 对比 Swift/ObjC：ARC 的 retain/release 对照

用 `Rc<T>` 可以亲眼看到「引用计数」，和 Swift 里的 `CFGetRetainCount` 对应（`c04_copy_vs_clone` 步骤 5）：

```rust
use std::rc::Rc;

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("销毁 {}", self.0);
    }
}

fn main() {
    let a = Rc::new(Noisy("共享对象"));
    println!("创建后 strong_count = {}", Rc::strong_count(&a)); // 1   ≈ 创建时 retainCount = 1
    let b = Rc::clone(&a);                                      //     ≈ retain
    println!("clone 后 strong_count = {}", Rc::strong_count(&a)); // 2
    drop(b);                                                    //     ≈ release
    println!("drop 一个后 strong_count = {}", Rc::strong_count(&a)); // 1
    println!("main 结束，最后一个 Rc 被 drop 时才销毁对象");
}
// 输出:
// 创建后 strong_count = 1
// clone 后 strong_count = 2
// drop 一个后 strong_count = 1
// main 结束，最后一个 Rc 被 drop 时才销毁对象
// 销毁 共享对象
```

| Swift / ObjC | Rust |
|---|---|
| 所有 class 实例默认 ARC，编译器自动 retain/release | 默认**单一所有者**，无计数；需要共享才用 `Rc`（单线程）/`Arc`（多线程，原子计数） |
| `strong` / `weak` / `unowned` | `Rc<T>` / `Weak<T>`（`Rc::downgrade`）/ 普通引用 `&T`（编译期保证不悬垂，相当于 `unowned` 但有检查） |
| 循环引用泄漏 → 要 `weak` | 同样会泄漏 → 要 `Weak<T>`（第 15 章） |
| `inout` 参数 | `&mut T` |
| 值类型 struct/enum（拷贝语义 + COW） | struct/enum 默认**移动**语义；`Copy` 类型才是拷贝 |
| 独占访问法则（运行时+部分编译期） | 借用检查（全编译期） |
| `@autoreleasepool` | 无（没有自动释放池，drop 是确定性的） |

---

## 4.3 切片类型（The Slice Type）

> 配套 demo：`cargo run -p lab --bin c04_slices_strings`

**切片（slice）**让你引用集合中一段**连续**元素，而不是整个集合。切片是一种引用，所以**没有所有权**。

### 问题：返回「第一个单词」

先写一个不用切片的版本——返回空格的下标：

```rust
fn first_word(s: &String) -> usize {
    let bytes = s.as_bytes(); // String → 字节数组

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i; // 找到空格，返回下标
        }
    }

    s.len() // 没空格：整个字符串就是一个单词
}

fn main() {
    let mut s = String::from("hello world");
    let word = first_word(&s); // word = 5
    println!("{word}");        // 输出: 5

    s.clear(); // 清空字符串，s 现在是 ""

    // word 仍然是 5，但它已经毫无意义——返回的下标和字符串本身「脱钩」了
    println!("{word}"); // 输出: 5
}
```

问题：`word` 和 `s` 的同步只能靠程序员自觉，写出 `second_word` 之类就会越来越容易出错。Rust 的解法是**字符串切片**。

### 字符串切片（String Slices）

```rust
fn main() {
    let s = String::from("hello world");

    let hello = &s[0..5];
    let world = &s[6..11];
    println!("{hello} {world}"); // 输出: hello world
}
```

`&s[0..5]` 是一个 `&str`：**指向第 0 字节、长度 5 的视图**。内部是一个「胖指针」：`(ptr, len)`，16 字节（64 位）。

```text
   s (String)                       堆
┌──────────┐              ┌───┬───┬───┬───┬───┬───┬───┬───┬───┬───┬───┐
│ ptr      ├────────────► │ h │ e │ l │ l │ o │   │ w │ o │ r │ l │ d │
│ len = 11 │              └───┴───┴───┴───┴───┴───┴───┴───┴───┴───┴───┘
│ cap = 11 │                ▲                       ▲
└──────────┘                │                       │
 world (&str)               │              ┌────────┘
┌──────────┐                │              │
│ ptr      ├────────────────┼──────────────┘      ptr 指向下标 6
│ len = 5  │                │
└──────────┘          hello (&str) 的 ptr 指向下标 0，len = 5
```

范围语法（range syntax）`[起点..终点]`，**左闭右开**：

```rust
fn main() {
    let s = String::from("hello");
    let len = s.len();
    assert_eq!(&s[0..2], &s[..2]);      // 从 0 开始可省略起点
    assert_eq!(&s[3..len], &s[3..]);    // 到末尾可省略终点
    assert_eq!(&s[0..len], &s[..]);     // 两头都省略 = 整个字符串
    assert_eq!(&s[1..=2], "el");        // ..= 包含右端点
}
```

> ⚠️ 坑：字符串切片的下标是**字节**下标，而且必须落在 UTF-8 字符边界上，否则**运行时 panic**：

```text
thread 'main' panicked at p1.rs:3:23:
end byte index 1 is not a char boundary; it is inside '你' (bytes 0..3 of string)
```

这是 `&"你好"[0..1]` 的真实输出（汉字每个 3 字节）。想要不 panic 的版本用 `s.get(0..1)`，返回 `Option<&str>`（`c04_slices_strings` 步骤 3）。

#### 用切片重写 `first_word`

```rust
fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

fn main() {
    let s = String::from("hello world");
    let word = first_word(&s);
    println!("the first word is: {word}"); // 输出: the first word is: hello
}
```

现在返回值和原字符串**绑定**在一起了：只要 `word` 活着，`s` 就被借用着。此时再 `s.clear()`（需要 `&mut s`）：

```rust,compile_fail,E0502
fn first_word(s: &String) -> &str {
    match s.find(' ') {
        Some(i) => &s[..i],
        None => &s[..],
    }
}

fn main() {
    let mut s = String::from("hello world");
    let word = first_word(&s);
    s.clear();
    println!("the first word is: {word}");
}
```

```text
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  --> ch04_e0502_clear.rs:11:5
   |
10 |     let word = first_word(&s);
   |                           -- immutable borrow occurs here
11 |     s.clear();
   |     ^^^^^^^^^ mutable borrow occurs here
12 |     println!("the first word is: {word}");
   |                                   ---- immutable borrow later used here
```

一整类「索引失效」bug，被借用规则**在编译期**消灭了。

#### 字符串字面量就是切片

```rust
fn main() {
    let s: &'static str = "Hello, world!"; // 类型是 &str
    println!("{s}");
}
```

`s` 指向二进制里的只读数据段，所以字面量不可变，而且生命周期是 `'static`（程序全程有效）。

#### 字符串切片作为参数

有经验的 Rustacean 会把参数写成 `&str` 而不是 `&String`：

```rust
fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or(s)
}

fn main() {
    let my_string = String::from("hello world");

    // first_word 可以接受 String 的切片（部分或整个）
    let word = first_word(&my_string[0..6]);
    let word = first_word(&my_string[..]);
    // 也可以接受 String 的引用，等价于整个 String 的切片（自动解引用转换 deref coercion）
    let word2 = first_word(&my_string);

    let my_string_literal = "hello world";
    // 可以接受字符串字面量的切片
    let word3 = first_word(&my_string_literal[0..6]);
    // 字符串字面量本身就是 &str
    let word4 = first_word(my_string_literal);

    println!("{word} {word2} {word3} {word4}"); // 输出: hello hello hello hello
}
```

这样 API 更通用，**不损失任何功能**。这依赖「**解引用强制转换（deref coercion）**」：`&String` 在需要 `&str` 的位置会自动转（第 15 章讲原理）。

> 🛠️ 社区实践：clippy 的 `ptr_arg` 规则会警告你把参数写成 `&String` / `&Vec<T>` / `&PathBuf`，建议 `&str` / `&[T]` / `&Path`。
> **参数用借用的最宽泛形式，返回值用拥有的类型**，是 Rust API 设计的第一条经验。

### 其他切片（Other Slices）

不止字符串，数组、`Vec`、任何连续内存都可以切片。类型是 `&[T]`：

```rust
fn main() {
    let a = [1, 2, 3, 4, 5];

    let slice = &a[1..3]; // 类型 &[i32]
    assert_eq!(slice, &[2, 3]);
    println!("{slice:?}"); // 输出: [2, 3]
}
```

函数参数写 `&[i32]`，数组、`Vec`、子切片通吃：

```rust
fn sum(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

fn main() {
    let arr = [1, 2, 3, 4, 5];
    let v = vec![10, 20, 30];
    println!("{} {} {}", sum(&arr), sum(&v), sum(&arr[1..4])); // 输出: 15 60 9
}
```

可变切片 `&mut [T]` 允许就地修改：

```rust
fn double_all(xs: &mut [i32]) {
    for x in xs.iter_mut() {
        *x *= 2;
    }
}

fn main() {
    let mut arr = [1, 2, 3, 4, 5];
    double_all(&mut arr[1..4]); // 只改中间三个
    println!("{arr:?}"); // 输出: [1, 4, 6, 8, 5]
    arr.reverse();
    arr[..3].sort();
    println!("{arr:?}"); // 输出: [5, 6, 8, 4, 1]
}
```

常用切片方法速查：

| 方法 | 作用 | 例 |
|---|---|---|
| `len()` / `is_empty()` | 长度 / 是否为空 | |
| `first()` / `last()` | `Option<&T>` | `a.first() == Some(&1)` |
| `get(i)` / `get(a..b)` | 安全取元素/子切片，越界返回 `None`（`a[i]` 越界会 panic） | |
| `split_at(n)` / `split_at_mut(n)` | 从中间一分为二 | `a.split_at(2)` |
| `split_first()` / `split_last()` | 头/尾元素 + 剩余 | |
| `windows(n)` | 每次滑动一格的长度 n 窗口 | `[1,2,3].windows(2)` → `[1,2] [2,3]` |
| `chunks(n)` / `chunks_exact(n)` | 每 n 个一组 | |
| `iter()` / `iter_mut()` | 遍历 | |
| `contains(&x)` / `binary_search(&x)` | 查找（后者要求已排序） | |
| `sort()` / `sort_by_key(..)` / `reverse()` / `swap(i,j)` | 就地修改 | |
| `concat()` / `join(sep)` | 拼接 `[[T]]` 或 `[String]` | |
| `to_vec()` | 拷贝成 `Vec<T>` | |

切片模式匹配（第 19 章）：

```rust
fn describe(xs: &[i32]) -> String {
    match xs {
        [] => "空".to_string(),
        [x] => format!("一个元素 {x}"),
        [first, .., last] if first == last => format!("首尾相同 {first}"),
        [first, rest @ ..] => format!("首元素 {first}，剩余 {} 个", rest.len()),
    }
}

fn main() {
    println!("{}", describe(&[7, 8, 7])); // 输出: 首尾相同 7
}
```

### `&str` / `String` / `&String` / `Box<str>` 全家福

| 类型 | 是什么 | 谁拥有数据 | 可增长 | 栈上大小（64 位） | 典型用途 |
|---|---|---|---|---|---|
| `&'static str` | 字面量 | 二进制只读段 | 否 | 16 | 常量字符串 |
| `&str` | 字符串切片（视图） | 别人 | 否 | 16（ptr + len） | 函数参数 |
| `String` | 拥有的、可增长的 UTF-8 字符串 | 自己 | 是 | 24（ptr + len + cap） | 构造/修改文本 |
| `&String` | 对 `String` 的引用 | `String` | 否 | 8 | **避免**作参数，用 `&str` |
| `Box<str>` | 拥有的、**定长**字符串 | 自己 | 否 | 16 | 长期保存、不再修改，省 8 字节 |
| `Rc<str>` / `Arc<str>` | 多所有者共享的只读字符串 | 共享 | 否 | 16 | 大量重复使用的标识符、interning |
| `Cow<'a, str>` | 「要么借用，要么拥有」，写时才克隆 | 视情况 | 视情况 | 24 | 函数可能修改也可能原样返回时 |
| `OsString` / `PathBuf` / `CString` | 平台/FFI 相关字符串 | 自己 | 是 | 24 | 文件路径、C 接口 |

`c04_slices_strings` 步骤 1 把这几个类型的 `size_of` 全部打印了出来：`&str=16 String=24 &String=8 Box<str>=16 Rc<str>=16`。

转换速查（`c04_slices_strings` 步骤 5）：

| 从 → 到 | 写法 |
|---|---|
| `&str` → `String` | `s.to_string()` / `s.to_owned()` / `String::from(s)` / `s.into()` |
| `String` → `&str` | `&s` / `s.as_str()` / `&s[..]` |
| `String` → `Box<str>` | `s.into_boxed_str()` |
| `String` → `Vec<u8>` | `s.into_bytes()` |
| `Vec<u8>` → `String` | `String::from_utf8(v)`（`Result`）/ `String::from_utf8_lossy(&v)`（非法字节换成 `�`） |
| 拼接 | `format!("{a}{b}")` / `a + &b`（`a` 被移动！）/ `s.push_str(&b)` |

### UTF-8 初探：为什么 `String` 不能 `s[0]`

```rust,compile_fail,E0277
fn main() {
    let s = String::from("hello");
    let c = s[0];
    println!("{c}");
}
```

```text
error[E0277]: the type `str` cannot be indexed by `{integer}`
   --> ch04_e0277_idx.rs:3:15
    |
  3 |     let c = s[0];
    |               ^ string indices are ranges of `usize`
    |
    = help: the trait `SliceIndex<str>` is not implemented for `{integer}`
    = note: you can use `.chars().nth()` or `.bytes().nth()`
            for more information, see chapter 8 in The Book: <https://doc.rust-lang.org/book/ch08-02-strings.html#indexing-into-strings>
    = note: required for `String` to implement `Index<{integer}>`
```

（上面省略了中间一大段 `SliceIndex` 的实现列表。）

原因：

1. `String` 内部是 UTF-8 字节，每个字符占 1~4 字节。`s[0]` 到底是「第 0 个字节」还是「第 0 个字符」？
2. 要找「第 n 个字符」必须从头扫，不是 O(1)——Rust 不愿意让一个看上去 O(1) 的写法实际 O(n)。
3. 就算按 `char`（Unicode 标量值）算，用户看到的「一个字」（grapheme cluster，比如 👨‍👩‍👧、带声调的字母）也可能由多个 `char` 构成。

```rust
fn main() {
    let zh = "你好，世界";
    println!("{}", zh.len());                 // 输出: 15   字节数
    println!("{}", zh.chars().count());       // 输出: 5    字符（char）数
    println!("{:?}", zh.chars().nth(1));      // 输出: Some('好')
    println!("{:?}", zh.find('世'));          // 输出: Some(9)  是字节偏移，不是字符序号
    println!("{:?}", zh.get(0..3));           // 输出: Some("你")
    println!("{:?}", zh.get(0..1));           // 输出: None    不是字符边界，不 panic
    for (i, c) in "a你b".char_indices() {
        print!("({i},{c}) ");
    }
    println!();                               // 输出: (0,a) (1,你) (4,b)
    println!("{:?}", "Нет".as_bytes());       // 输出: [208, 157, 208, 181, 209, 130]
}
```

三种视角：

| 视角 | 方法 | 单位 |
|---|---|---|
| 字节 | `.bytes()` / `.as_bytes()` / `.len()` | `u8` |
| Unicode 标量值 | `.chars()` / `.char_indices()` | `char`（4 字节） |
| 用户感知的字符（grapheme） | 社区 crate `unicode-segmentation` 的 `.graphemes(true)` | `&str` |

> 🛠️ 社区实践：做文本处理要考虑 Unicode 规范化（`unicode-normalization`）、大小写（`to_lowercase()` 是 Unicode 感知的）、显示宽度（`unicode-width`，CJK 字符占两列）。标准库只给字节与 `char` 两层，其余交给 crate。
> 第 8 章会系统讲 `String` 的方法。

> 🧠 对比：Swift 的 `String` 不允许整数下标，只能用 `String.Index`，原因和这里完全相同（字符是变长的 grapheme cluster）。
> Python 3 的 `str[0]` 按 code point 下标（内部存储是定宽编码，O(1)）；Go 的 `s[0]` 取字节（和 Rust 的 `s.as_bytes()[0]` 一样）；JS 的字符串是 UTF-16 code unit，emoji 会拆成两个。

> 🔍 想不起名字时：「`&s[a..b]`」→ 字符串切片/range slicing；「怎么按字符遍历」→ `chars()`；「按字节」→ `bytes()`；「Unicode 字符不对」→ grapheme/normalization。

---

## 小结

所有权、借用和切片，让 Rust 在**编译期**保证内存安全，且**没有运行时成本**。它们影响了 Rust 的方方面面：
下一章的结构体字段可以拥有数据或借用数据，枚举里的数据有所有权，集合的增删改查要处理借用规则，生命周期（第 10 章）则是给「引用有效多久」加上名字。

三句话总结：

1. **一个值，一个主人**；主人离开作用域，值就被 drop。赋值/传参默认是 **move**；`Copy` 类型是拷贝；想要副本显式 `.clone()`。
2. **借用**不拿所有权：要么**多个 `&`**，要么**一个 `&mut`**，不能混；引用不能活得比它指向的数据久。
3. **切片**是对连续序列的借用视图：`&str`、`&[T]`、`&mut [T]`；函数参数优先用它们。

---

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 转移所有权给另一个变量/函数 | `let b = a;` / `f(a)`（默认 move） | 变量与数据交互的方式：移动 |
| 得到独立的深拷贝 | `a.clone()` | 克隆 |
| 让小类型赋值时自动拷贝 | `#[derive(Clone, Copy)]`（字段都要 Copy） | 只在栈上的数据：Copy |
| 只读借用 | `&a`；参数类型 `&T` | 4.2 引用与借用 |
| 可变借用 | `let mut a`; `&mut a`；参数类型 `&mut T` | 可变引用 |
| 解引用 | `*r` | 4.2 开头 |
| 提前释放一个值 | `drop(x)` | Drop 与 RAII |
| 自定义清理逻辑 | `impl Drop for T { fn drop(&mut self) }` | Drop 与 RAII |
| 让值永远不被 drop（泄漏） | `std::mem::forget(x)` | Drop 与 RAII |
| 从 `&mut` 里取走值留默认值 | `std::mem::take(&mut x)` | `&mut` 后面搬不走东西 |
| 取走并换入指定值 | `std::mem::replace(&mut x, new)` | 同上 |
| 交换两个可变位置 | `std::mem::swap(&mut a, &mut b)` | 同上 |
| 取走 `Option` 里的值 | `opt.take()` | 同上 |
| 不搬走地遍历 | `for x in &v` / `v.iter()` | 循环里的 move |
| 同时拿两个 `&mut` 到同一切片 | `split_at_mut` / `get_disjoint_mut` / `iter_mut` | `&mut` 的独占性与 `split_at_mut` |
| 字符串的一段 | `&s[a..b]` / `s.get(a..b)` | 字符串切片 |
| 数组/Vec 的一段 | `&v[a..b]` | 其他切片 |
| 按字符遍历 / 按字节遍历 | `s.chars()` / `s.bytes()` | UTF-8 初探 |
| 引用计数共享所有权 | `Rc::new(x)` / `Rc::clone(&a)` / `Arc` | 对比 Swift/ObjC |
| 函数参数通用写法 | `&str` / `&[T]` / `&Path` | 字符串切片作为参数 |

## 常见编译错误

| 错误码 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| E0382 | 使用已被移动（或部分移动）的值 | `let a = s; println!("{s}");` | 借用 `&s`；`.clone()`；改成 `Copy` 类型；`for x in &v` |
| E0499 | 同时存在两个可变借用 | `let a = &mut s; let b = &mut s; use(a)` | 缩短第一个借用的使用范围；`split_at_mut` |
| E0502 | 同时存在可变与不可变借用 | `let r = &v[0]; v.push(1); use(r)` | 先用完 `r`；或 `.clone()` 需要的值再改 |
| E0505 | 值被借用时试图移动它 | `let r = &s; let t = s; use(r)` | 先用完借用再 move |
| E0506 | 值被借用时试图赋值 | `let r = &x; x = 6; use(r)` | 同上 |
| E0507 | 试图从借用后面移出值 | `fn f(n: &mut Node) -> String { n.name }` | `mem::take` / `.clone()` / 改成按值接收 |
| E0509 | 试图从实现了 `Drop` 的类型里移出字段 | `let f = holder.first;` | 借用 / `mem::take` / `.clone()` |
| E0515 | 返回指向局部变量的引用 | `fn f() -> &'a String { &local }` | 返回所有权 |
| E0597 | 借用的值活得不够久 | `{ let x = 5; r = &x; } use(r)` | 延长被借用值的作用域 |
| E0716 | 引用指向用完即弃的临时值 | `let s = String::from("a").as_str();` | 先把临时值绑定到变量 |
| E0106 | 缺少生命周期说明符 | `fn f() -> &String` | 返回拥有的值，或加生命周期（第 10 章） |
| E0596 | 通过 `&` 引用试图修改 | `fn f(s: &String) { s.push('a') }` | 改成 `&mut String`；调用方 `let mut` |
| E0384 | 给不可变变量二次赋值 | `let x = 5; x = 6;` | `let mut x` |
| E0204 | 含非 Copy 字段的类型试图 `Copy` | `#[derive(Clone, Copy)] struct S { s: String }` | 去掉 `Copy` |
| E0184 | 带 `Drop` 的类型试图 `Copy` | `derive(Copy)` + `impl Drop` | 二选一 |
| E0040 | 显式调用析构方法 | `x.drop()` | `drop(x)` |
| E0277 | `str` 不能用整数下标 | `s[0]` | `s.chars().nth(0)` / `&s[0..1]`（边界要对） |
| E0308 | 类型不匹配（常见：给 `&str` 传 `String`） | `let s: &str = String::new();` | `&String::new()` / `.as_str()` |

## 动手实验

在仓库根目录依次运行，并按每个文件顶部「试着改改」逐条尝试（故意改坏，对照上面的错误码）：

1. `cargo run -p lab --bin c04_ownership_move`：取消注释步骤 2 的 `println!("{s1}")`，看 E0382；把步骤 4 的 `i32` 换成 `String`，对比 Copy 与 move。
2. `cargo run -p lab --bin c04_copy_vs_clone`：给 `NotCopy` 加 `Copy` 看 E0204；给 `Point` 手写 `Drop` 看 E0184。
3. `cargo run -p lab --bin c04_drop_raii`：调换 `_a/_b/_c` 声明顺序；把 `let _ = …` 改成 `let _keep = …`，观察 drop 时机变化；在 `drop` 里 `println!` 观察 `panic` 展开时的 drop。
4. `cargo run -p lab --bin c04_partial_move_and_mem`：尝试整体 `println!("{person:?}")`；尝试 `let s = r.name;`（`r: &mut Node`）看 E0507。
5. `cargo run -p lab --bin c04_borrowing`：把 `println!("{first}")` 挪到 `v.push(4)` 之后看 E0502；取消注释 `dangle()` 看 E0106。
6. `cargo run -p lab --bin c04_slices_strings`：把 `&s[0..1]` 的 `s` 换成中文字符串，观察 panic；`s.clear()` 放在 `println!("{word}")` 前，看 E0502。
7. **自己写**：实现 `fn longest_word(s: &str) -> &str`（返回最长单词的切片），再试着在返回值使用期间修改原字符串，看编译器怎么拦你。

## 自测题

**1. 为什么 `let s2 = s1;`（`s1: String`）之后不能再用 `s1`，而 `let y = x;`（`x: i32`）之后还能用 `x`？**

<details><summary>答案</summary>

`String` 在栈上是 (ptr, len, cap)，堆上有数据，并且实现了 `Drop`。赋值是浅拷贝并让 `s1` 失效（move），防止 double free。`i32` 实现了 `Copy`，完全在栈上，按位拷贝即可，两个变量互相独立。

</details>

**2. `Clone` 和 `Copy` 的区别？一个类型能同时有 `Copy` 却没有 `Clone` 吗？**

<details><summary>答案</summary>

`Copy` 是隐式的按位复制（赋值时自动发生，不可自定义）；`Clone` 是显式 `.clone()`，可以自定义（深拷贝、引用计数 +1 等）。`Copy` 要求 `Clone` 作为超 trait，所以**不能**有 `Copy` 而没有 `Clone`（会报 E0277）。

</details>

**3. 下面代码能编译吗？为什么？**

```rust,compile_fail,E0502
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

<details><summary>答案</summary>

不能（E0502）。`first` 是 `&v[0]` 的共享借用，之后还要使用；`push` 需要 `&mut v`。`push` 可能触发扩容，把元素搬到新内存，`first` 会变成悬垂指针，所以借用检查器禁止。如果把 `println!` 挪到 `push` 之前，NLL 认为 `first` 已经用完，就能编译。

</details>

**4. 为什么 `v.push(v.len())` 能编译，而 `let r = &mut v; r.push(v.len());` 不能？**

<details><summary>答案</summary>

两阶段借用：方法调用的自动 `&mut v` 先处于「预约」状态（期间允许读 `v`），参数求值完才激活。而手写 `let r = &mut v;` 已经是**激活**的独占借用，再读 `v.len()` 就冲突了（E0502）。

</details>

**5. 局部变量 `a`、`b`、`c` 依次声明，`Vec` 里元素 `v0`、`v1`、`v2`，它们的 drop 顺序分别是什么？**

<details><summary>答案</summary>

局部变量：`c`、`b`、`a`（声明的逆序）。`Vec` 元素：`v0`、`v1`、`v2`（按下标顺序）。结构体字段：先自己的 `Drop::drop`，再字段按声明顺序。

</details>

**6. `&mut self` 方法里怎么把 `self.state`（枚举，持有 `String`）搬出来换成新状态？**

<details><summary>答案</summary>

不能直接 move（E0507）。用 `std::mem::replace(&mut self.state, 新值)` 或 `mem::take`（需要 `Default`）取出旧状态，再 match 它得到所有权；对 `Option` 字段用 `.take()`。

</details>

**7. `&str`、`String`、`&String`、`Box<str>` 在 64 位机器上栈上分别占多大？函数参数该用哪个？**

<details><summary>答案</summary>

16、24、8、16 字节。参数用 `&str`（`&String` 会自动转换为 `&str`，反过来不行），既接受字面量、`String` 的引用，也接受切片。

</details>

**8. `let s = "你好"; &s[0..1]` 会怎样？怎么安全地取？**

<details><summary>答案</summary>

运行时 panic：`byte index 1 is not a char boundary`。汉字占 3 字节，切片下标必须落在字符边界。安全方式：`s.get(0..1)` 返回 `Option<&str>`（这里是 `None`），或 `s.chars().next()`，或先用 `is_char_boundary` 判断。

</details>

**9. `let _ = guard();` 和 `let _g = guard();` 有什么区别？为什么在锁场景里重要？**

<details><summary>答案</summary>

`_` 不绑定任何变量，值在语句结束立刻 drop；`_g` 是真变量，活到作用域结束。`let _ = mutex.lock().unwrap();` 会让锁立刻释放，保护范围为零；应当写 `let _g = ...`。

</details>

**10. 为什么 `for x in v` 之后不能再用 `v`？怎么才能继续用？**

<details><summary>答案</summary>

`for x in v` 调用 `v.into_iter()`（按值接收 `self`），把整个 `Vec` 移进迭代器。想继续用就遍历引用：`for x in &v`（或 `v.iter()`）；需要修改就 `for x in &mut v`。

</details>

## 关键词索引

- `&` / `&mut` → 4.2 引用与借用 / 可变引用
- `*`（解引用） → 4.2 开头
- `@autoreleasepool`/ARC/`retain`/`release`（Swift/ObjC 对照）→ 对比 Swift/ObjC
- `Box<str>` → `&str`/`String` 全家福
- `Clone` / `.clone()` → 克隆
- `Copy` → 只在栈上的数据：Copy
- `drop` / `Drop` → Drop 与 RAII
- `mem::replace` / `mem::swap` / `mem::take` → `&mut` 后面搬不走东西
- `mem::forget` → Drop 与 RAII
- `Option::take` / `Option::replace` → 同上
- `Rc` / `Rc::clone` / `Rc::strong_count` → 对比 Swift/ObjC
- `String` / `&str` → 4.1 String 类型 / 4.3
- `char_indices` / `chars` / `bytes` / `as_bytes` → UTF-8 初探
- `split_at_mut` / `get_disjoint_mut` → `&mut` 的独占性
- `windows` / `chunks` → 其他切片
- data race（数据竞争） → 可变引用
- dangling reference（悬垂引用） → 悬垂引用
- deref coercion（解引用强制转换） → 字符串切片作为参数
- move（移动）、partial move（部分移动） → 4.1 / 补充
- NLL（非词法生命周期）、two-phase borrow（两阶段借用）、reborrow（重借用） → 4.2
- RAII → Drop 与 RAII
- slice（切片）、string slice → 4.3
- stack / heap（栈/堆） → 栈与堆

## 扩展阅读

- 官方：[Understanding Ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)、[Rust Reference: Destructors](https://doc.rust-lang.org/reference/destructors.html)（drop 顺序的权威定义）、[std::mem](https://doc.rust-lang.org/std/mem/index.html)
- 官方：[Rustonomicon: Ownership & Lifetimes](https://doc.rust-lang.org/nomicon/ownership.html)（含 NLL、reborrow 的底层语义，进阶）
- Rust by Example：[Ownership and moves](https://doc.rust-lang.org/rust-by-example/scope/move.html)、[Borrowing](https://doc.rust-lang.org/rust-by-example/scope/borrow.html)
- RFC 2094：[Non-lexical lifetimes](https://rust-lang.github.io/rfcs/2094-nll.html)
- 社区：[Learning Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/)（用链表彻底搞懂所有权/借用）
- 社区：Rust 官方博客的 [Polonius 与借用检查器的未来](https://blog.rust-lang.org/inside-rust/)（条件返回引用等 NLL 目前还拒绝的案例）
- Swift 对照：[Memory Safety（Swift 独占访问法则）](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/memorysafety/)
- crates：[`scopeguard`](https://crates.io/crates/scopeguard)（`defer!` 风格守卫）、[`unicode-segmentation`](https://crates.io/crates/unicode-segmentation)、[`bstr`](https://crates.io/crates/bstr)（字节字符串）
