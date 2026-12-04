# 第 5 章 结构体（Struct）：把相关数据装在一起

> 对应官方：[Using Structs to Structure Related Data](https://doc.rust-lang.org/book/ch05-00-structs.html)（5.1 [Defining and Instantiating Structs](https://doc.rust-lang.org/book/ch05-01-defining-structs.html)、5.2 [An Example Program Using Structs](https://doc.rust-lang.org/book/ch05-02-example-structs.html)、5.3 [Method Syntax](https://doc.rust-lang.org/book/ch05-03-method-syntax.html)）
>
> 配套演示（在仓库根目录运行）：
> - `cargo run -p lab --bin c05_structs_basic`：定义、简写、更新语法、元组结构体、单元结构体
> - `cargo run -p lab --bin c05_rectangle_methods`：长方形三部曲、`{:?}`/`{:#?}`/`dbg!`、`&self`/`&mut self`/`self`、关联函数
> - `cargo run -p lab --bin c05_derives`：`derive` 全家桶（Debug / Clone / Copy / PartialEq / Eq / Hash / PartialOrd / Ord / Default）
> - `cargo run -p lab --bin c05_display_newtype`：手写 `Display`、newtype 模式、孤儿规则
> - `cargo run -p lab --bin c05_default_builder`：`Default`、字段私有、getter/setter 约定、Builder 预览
> - `cargo run -p lab --bin c05_layout_repr`：`size_of`、`repr(C)`、`offset_of!`
>
> 难度：入门｜阅读时间：约 70 分钟

结构体是你在 Rust 里描述「一个东西有哪些属性」的主要工具，对应 Swift 的 `struct`、C 的 `struct`、Java/Python 里「只有字段的类」。
和 Swift 不同的是：Rust 的 `struct` **只放数据**，行为（方法）写在单独的 `impl` 块里；没有继承，也没有构造器语法，「构造函数」只是一个普通的关联函数。

## 本章你会学到

- 具名字段结构体、元组结构体、单元结构体各自什么时候用
- 字段初始化简写、结构体更新语法（`..other`）以及它为什么会「移动」数据
- 结构体的所有权：为什么字段默认用 `String` 而不是 `&str`
- 用 `#[derive(Debug)]` 打印结构体，`{:?}`、`{:#?}`、`dbg!` 三种调试输出
- 方法语法：`&self`、`&mut self`、`self`、关联函数、多个 `impl` 块、`Self`、关联常量
- 书里没展开但社区天天用的东西：`derive` 清单、`Display`、`Default`、newtype、字段私有与 getter/setter 约定、Builder 模式、`#[non_exhaustive]`、内存布局与 `#[repr]`

---

## 5.1 定义与实例化结构体（Defining and Instantiating Structs）

结构体和元组类似：都能把多个不同类型的值打包在一起。区别是结构体给**每个字段起名字**，不用再靠位置去记，也不依赖字段顺序。

```rust
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn main() {
    let user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };
    println!("{}", user1.email); // 输出: someone@example.com
}
```

要点：

- 用 `struct 名字 { 字段: 类型, … }` 定义。名字用**大驼峰**（`UserAccount`），字段名用**蛇形**（`sign_in_count`）。
- 创建实例时 `名字 { 字段: 值, … }`，字段**顺序可以任意**，但必须**全部写齐**，漏了会报 E0063：

```rust,compile_fail,E0063
struct User {
    active: bool,
    username: String,
    email: String,
}

fn main() {
    let u = User { active: true, username: String::from("a") };
}
```

```text
error[E0063]: missing field `email` in initializer of `User`
 --> ch05_e0063.rs:8:13
  |
8 |     let u = User { active: true, username: String::from("a") };
  |             ^^^^ missing `email`
```

- 读取字段用点号 `user1.email`；修改字段要求**整个实例**是 `mut`。Rust **不允许只把某个字段标成可变**：

```rust,compile_fail,E0594
struct User {
    email: String,
}

fn main() {
    let user = User { email: String::from("a@b.com") };
    user.email = String::from("c@d.com");
}
```

```text
error[E0594]: cannot assign to `user.email`, as `user` is not declared as mutable
 --> ch05_e0594.rs:7:5
  |
7 |     user.email = String::from("c@d.com");
  |     ^^^^^^^^^^ cannot assign
  |
help: consider changing this to be mutable
  |
6 |     let mut user = User { email: String::from("a@b.com") };
  |         +++
```

```rust
struct User {
    email: String,
    sign_in_count: u64,
}

fn main() {
    let mut user1 = User { email: String::from("someone@example.com"), sign_in_count: 1 };
    user1.email = String::from("anotheremail@example.com");
    user1.sign_in_count += 1;
    println!("{} {}", user1.email, user1.sign_in_count); // 输出: anotheremail@example.com 2
}
```

> 🧠 对比：Swift 的 `struct` 里 `let` 字段与 `var` 字段可以混着写，实例用 `let` 声明就整体不可变。
> Rust 的可变性是「**绑定**」的属性，不是字段的属性：`let mut` 整个实例可变，`let` 则整个不可变。想要「字段级别的内部可变」要用 `Cell`/`RefCell`（第 15 章）。

函数最后一个表达式可以是结构体字面量，隐式返回：

```rust
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username: username,
        email: email,
        sign_in_count: 1,
    }
}

fn main() {
    let u = build_user("a@b.com".to_string(), "老王".to_string());
    println!("{} {}", u.username, u.sign_in_count); // 输出: 老王 1
}
```

### 字段初始化简写（Using the Field Init Shorthand）

参数名和字段名一样时，没必要写 `username: username`：

```rust
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username, // 等价于 username: username
        email,
        sign_in_count: 1,
    }
}

fn main() {
    let u = build_user("a@b.com".to_string(), "老王".to_string());
    println!("{}", u.username); // 输出: 老王
}
```

这是 Rust 里**极高频**的写法：`Point { x, y }`、`Config { host, port }`。对应 JS 的对象简写 `{ x, y }`。

### 结构体更新语法（Creating Instances with Struct Update Syntax）

想基于已有实例创建新实例、只改几个字段，用 `..旧实例`：

```rust
#[derive(Debug)]
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn main() {
    let user1 = User {
        active: true,
        username: String::from("u1"),
        email: String::from("u1@x.com"),
        sign_in_count: 1,
    };

    let user2 = User {
        email: String::from("u2@x.com"), // 显式给的字段优先
        ..user1                          // 其余字段取自 user1，必须写在最后
    };
    println!("{user2:?}");
    // 输出: User { active: true, username: "u1", email: "u2@x.com", sign_in_count: 1 }
}
```

> ⚠️ 坑：更新语法**本质是赋值**，所以对非 `Copy` 字段是**移动**。上面 `user2` 取走了 `user1.username`（`String`），
> 之后 `user1` 就不能整体使用了（部分移动）；而 `active`、`sign_in_count`（`Copy`）只是拷贝。

```rust,compile_fail,E0382
struct User {
    active: bool,
    username: String,
    email: String,
}

fn main() {
    let user1 = User {
        active: true,
        username: String::from("u1"),
        email: String::from("u1@x.com"),
    };
    let user2 = User {
        email: String::from("u2@x.com"),
        ..user1
    };
    println!("{}", user1.username);
}
```

```text
error[E0382]: borrow of moved value: `user1.username`
  --> ch05_e0382_update.rs:17:20
   |
13 |       let user2 = User {
   |  _________________-
14 | |         email: String::from("u2@x.com"),
15 | |         ..user1
16 | |     };
   | |_____- value moved here
17 |       println!("{}", user1.username);
   |                      ^^^^^^^^^^^^^^ value borrowed here after move
   |
   = note: move occurs because `user1.username` has type `String`, which does not implement the `Copy` trait
```

如果新实例**自己提供了**所有 `String` 字段，只从旧实例取 `Copy` 字段，旧实例就保持完整：

```rust
#[derive(Debug)]
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn main() {
    let user1 = User { active: true, username: "u1".into(), email: "u1@x.com".into(), sign_in_count: 1 };
    let user3 = User { username: "u3".into(), email: "u3@x.com".into(), ..user1 };
    println!("{user3:?}");
    println!("{user1:?}"); // user1 依然完整：只拷贝了 active 与 sign_in_count
}
// 输出:
// User { active: true, username: "u3", email: "u3@x.com", sign_in_count: 1 }
// User { active: true, username: "u1", email: "u1@x.com", sign_in_count: 1 }
```

> 🛠️ 社区实践：更新语法的最大用武之地是 `..Default::default()`——「只写我关心的字段，其余用默认值」。
> 见后面的 [Default 一节](#default缺省值与更新语法)。（Rust 1.97 里「字段默认值」`struct S { a: i32 = 1 }` 与 `S { b: 2, .. }` 仍是**不稳定特性**：实测报 `E0658: default values on fields are experimental`，所以目前继续用 `Default`。）

### 元组结构体（Creating Different Types with Tuple Structs）

字段没有名字、只有类型的结构体。适合「给元组起一个独立的类型名」：

```rust
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

fn main() {
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
    println!("{} {}", black.0, origin.2); // 输出: 0 0
    let Color(r, g, b) = black;           // 解构：要带上结构体名字
    println!("{r} {g} {b}");              // 输出: 0 0 0
}
```

`Color` 与 `Point` 的字段类型完全一样，却是**两个不同的类型**：函数要 `Color`，你传 `Point` 会编译失败（E0308）。
元组结构体不是元组，不能用 `let (r, g, b) = black;` 解构：

```rust,compile_fail,E0308
struct Color(u8, u8, u8);

fn main() {
    let black = Color(0, 0, 0);
    let (r, g, b) = black;
}
```

```text
error[E0308]: mismatched types
 --> ch05_e0308_tuple.rs:5:9
  |
5 |     let (r, g, b) = black;
  |         ^^^^^^^^^   ----- this expression has type `Color`
  |         |
  |         expected `Color`, found `(_, _, _)`
  |
  = note: expected struct `Color`
              found tuple `(_, _, _)`
```

> 💡 小知识：元组结构体的**构造器本身就是一个函数** `fn(i32, i32, i32) -> Color`，所以 `vec.into_iter().map(Meters)` 可以直接把构造器当函数传（枚举的元组变体同理）。
> 只有一个字段的元组结构体叫 **newtype**，是 Rust 里最重要的抽象技巧之一，见后面的 [newtype 一节](#newtype-模式给类型换件外套)。

### 单元结构体（Defining Unit-Like Structs）

没有任何字段的结构体，行为像 `()`（单元类型）。大小是 **0 字节**：

```rust
struct AlwaysEqual;

fn main() {
    let subject = AlwaysEqual; // 没有花括号也没有圆括号
    let _ = subject;
    println!("{}", std::mem::size_of::<AlwaysEqual>()); // 输出: 0
}
```

用处：只想「在某个类型上挂 trait 实现」，又没有数据要存。常见场景：

- 标记类型 / **类型状态模式**：`struct Open; struct Closed;` 配合泛型，让「编译期」区分状态（第 18 章）。
- 实现 trait 的载体：`struct Logger;` + `impl Log for Logger`。
- `PhantomData<T>`、`Infallible` 一类零大小工具类型。

### 结构体数据的所有权（Ownership of Struct Data）

示例里的 `User` 用的是 `String`，而不是 `&str`。这是故意的：我们希望**每个实例拥有自己所有的数据**，数据与结构体同生共死。
结构体也可以存引用，但那就需要**生命周期（lifetime）**——保证引用指向的数据至少和结构体活得一样久。没写生命周期会这样：

```rust,compile_fail,E0106
struct User {
    active: bool,
    username: &str,
    email: &str,
}

fn main() {
    let user1 = User {
        active: true,
        username: "someusername123",
        email: "someone@example.com",
    };
}
```

```text
error[E0106]: missing lifetime specifier
 --> ch05_e0106.rs:3:15
  |
3 |     username: &str,
  |               ^ expected named lifetime parameter
  |
help: consider introducing a named lifetime parameter
  |
1 ~ struct User<'a> {
2 |     active: bool,
3 ~     username: &'a str,
  |
```

（真实输出里 `email` 那一行还有一条同样的错误，这里省略。）生命周期在[第 10 章](ch10-lifetimes.md)详谈。眼下的经验：

> 🛠️ 社区实践：新手阶段让结构体**拥有**数据（`String`、`Vec<T>`、`Box<T>`）。只有在明确做「零拷贝的视图」（解析器、迭代器、借用配置）时才存引用并写 `struct Parser<'a> { input: &'a str }`。
> 性能敏感又想共享：`Rc<str>` / `Arc<str>`、`Cow<'a, str>`。

---

## 5.2 一个使用结构体的示例程序（An Example Program Using Structs）

目标：写一个计算长方形面积的程序，一路重构，体会结构体带来的好处。配套 demo：`cargo run -p lab --bin c05_rectangle_methods`。

### 用元组重构（Refactoring with Tuples）

```rust
fn main() {
    let rect1 = (30, 50);

    println!("The area of the rectangle is {} square pixels.", area(rect1));
    // 输出: The area of the rectangle is 1500 square pixels.
}

fn area(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}
```

能用，但 `.0`/`.1` 哪个是宽哪个是高？以后算「画在屏幕上」就更容易搞反。**意图不清晰**。

### 用结构体重构：赋予意义（Refactoring with Structs）

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let rect1 = Rectangle { width: 30, height: 50 };
    println!("The area of the rectangle is {} square pixels.", area(&rect1));
    // 输出: The area of the rectangle is 1500 square pixels.
}

fn area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}
```

注意 `area` 接收 `&Rectangle`：**借用**，这样 `main` 在调用后仍然拥有 `rect1`。

### 通过派生 trait 增加功能（Adding Functionality with Derived Traits）

想直接 `println!("{rect1}")` 打印结构体？

```rust,compile_fail,E0277
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let rect1 = Rectangle { width: 30, height: 50 };
    println!("rect1 is {rect1}");
}
```

```text
error[E0277]: `Rectangle` doesn't implement `std::fmt::Display`
 --> ch05_e0277_display.rs:8:24
  |
8 |     println!("rect1 is {rect1}");
  |                        ^^^^^^^ `Rectangle` cannot be formatted with the default formatter
  |
help: the trait `std::fmt::Display` is not implemented for `Rectangle`
 --> ch05_e0277_display.rs:1:1
  |
1 | struct Rectangle {
  | ^^^^^^^^^^^^^^^^
  = note: in format strings you may be able to use `{:?}` (or {:#?} for pretty-print) instead
```

`{}` 要求 `Display`（面向最终用户，**必须手写**，因为「用户想看到什么格式」没有唯一答案）。
`{:?}` 要求 `Debug`（面向程序员，可以让编译器自动生成）：

```rust,compile_fail,E0277
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let rect1 = Rectangle { width: 30, height: 50 };
    println!("rect1 is {rect1:?}");
}
```

```text
error[E0277]: `Rectangle` doesn't implement `Debug`
 --> ch05_e0277_debug.rs:8:24
  |
8 |     println!("rect1 is {rect1:?}");
  |                        ^^^^^^^^^ `Rectangle` cannot be formatted using `{:?}` because it doesn't implement `Debug`
  |
  = help: the trait `Debug` is not implemented for `Rectangle`
  = note: add `#[derive(Debug)]` to `Rectangle` or manually `impl Debug for Rectangle`
help: consider annotating `Rectangle` with `#[derive(Debug)]`
  |
1 + #[derive(Debug)]
2 | struct Rectangle {
  |
```

编译器给出了修复建议：加上 `#[derive(Debug)]`：

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let rect1 = Rectangle { width: 30, height: 50 };
    println!("rect1 is {rect1:?}");   // 输出: rect1 is Rectangle { width: 30, height: 50 }
    println!("rect1 is {rect1:#?}");  // 美化输出，字段多时更易读
}
// 第二行输出:
// rect1 is Rectangle {
//     width: 30,
//     height: 50,
// }
```

三种调试输出方式：

| 写法 | 输出 | 说明 |
|---|---|---|
| `{:?}` | 单行 | `Debug` trait |
| `{:#?}` | 多行缩进（pretty-print） | 嵌套结构体、`Vec` 时非常有用 |
| `dbg!(expr)` | `[文件:行:列] 表达式 = 值`（美化格式），输出到 **stderr** | 接收值的**所有权**并原样**返回**，可以嵌在表达式里 |

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let scale = 2;
    let rect1 = Rectangle {
        width: dbg!(30 * scale), // dbg! 打印 [src/main.rs:10:16] 30 * scale = 60，并返回 60
        height: 50,
    };

    dbg!(&rect1); // 传引用：dbg!(rect1) 会把所有权拿走（再作为返回值还给你，但没接住就丢了）
}
```

`c05_rectangle_methods` 步骤 3 运行时 stderr 的真实输出是这样的：

```text
[lab/src/bin/c05_rectangle_methods.rs:121:16] 30 * scale = 60
[lab/src/bin/c05_rectangle_methods.rs:124:5] &rect2 = Rectangle {
    width: 60,
    height: 50,
}
```

> 💡 小知识：`println!` 输出到 **stdout**，`dbg!` / `eprintln!` 输出到 **stderr**。`dbg!` 只适合临时调试，发布前删掉（clippy 的 `dbg_macro` 可以配置成警告）。
> 它在 release 构建里**也会**输出，不像 C 的 `assert` 在 release 里被剔除。

> 🛠️ 社区实践：
> - 几乎所有自定义类型都 `#[derive(Debug)]`，库作者**应该**为公开类型都实现 `Debug`（Rust API 指南 C-DEBUG）。
> - `{:#?}` 对 `HashMap`、嵌套结构体特别好用；`{:>8}`、`{:<8}`、`{:^8}`、`{:08.3}` 之类的格式控制符见[第 2 章](ch02-guessing-game.md)与 `std::fmt` 文档。
> - 调试复杂结构时用 `tracing` / `log` + `{:?}` 而不是满地 `println!`（见 [x05](x05-debugging-and-performance.md)）。

> 🔍 想不起名字时：「打印结构体」→ `#[derive(Debug)]` + `{:?}`；「漂亮打印」→ `{:#?}`；「快速调试某个表达式」→ `dbg!`；「给最终用户看」→ `impl fmt::Display`。

---

## 5.3 方法语法（Method Syntax）

**方法（method）**和函数类似，但定义在**结构体（或枚举、trait 对象）的上下文**里，且第一个参数永远是 `self`，代表调用它的那个实例。

### 定义方法

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

fn main() {
    let rect1 = Rectangle { width: 30, height: 50 };
    println!("The area of the rectangle is {} square pixels.", rect1.area());
    // 输出: The area of the rectangle is 1500 square pixels.
}
```

- `impl Rectangle { … }`（implementation）块里的一切都与 `Rectangle` 关联。
- `&self` 是 `self: &Self` 的简写；`Self` 是 `impl` 目标类型的别名（这里就是 `Rectangle`）。
- 方法**必须**以某种形式的 `self` 开头，三种常见接收者：

| 写法 | 含义 | 调用后原值 | 典型用途 |
|---|---|---|---|
| `&self` | 只读借用 | 仍可用 | 读取、计算、`len()`、`area()`（**最常见**） |
| `&mut self` | 可变借用 | 仍可用（但调用要求实例是 `mut`） | 修改自己：`push()`、`grow()` |
| `self` | 取得所有权（消耗） | **不可用**（move） | 转换/消费：`into_*()`、`build()`、`unwrap()` |

```rust,compile_fail,E0382
struct Rectangle {
    width: u32,
}

impl Rectangle {
    fn into_square(self) -> Rectangle {
        Rectangle { width: self.width }
    }
}

fn main() {
    let r = Rectangle { width: 3 };
    let s = r.into_square();
    println!("{}", r.width);
}
```

```text
error[E0382]: borrow of moved value: `r`
  --> ch05_e0382_self.rs:14:20
   |
12 |     let r = Rectangle { width: 3 };
   |         - move occurs because `r` has type `Rectangle`, which does not implement the `Copy` trait
13 |     let s = r.into_square();
   |               ------------- `r` moved due to this method call
14 |     println!("{}", r.width);
   |                    ^^^^^^^ value borrowed here after move
   |
note: `Rectangle::into_square` takes ownership of the receiver `self`, which moves `r`
  --> ch05_e0382_self.rs:6:20
   |
 6 |     fn into_square(self) -> Rectangle {
   |                    ^^^^
```

在 `&self` 里想改字段、或在非 `mut` 实例上调用 `&mut self` 方法，会分别得到：

```rust,compile_fail,E0594
struct Rectangle {
    width: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width = 1;
        self.width
    }
}

fn main() {}
```

```text
error[E0594]: cannot assign to `self.width`, which is behind a `&` reference
 --> ch05_e0594_self.rs:7:9
  |
7 |         self.width = 1;
  |         ^^^^^^^^^^^^^^ `self` is a `&` reference, so it cannot be written to
  |
help: consider changing this to be a mutable reference
  |
6 |     fn area(&mut self) -> u32 {
  |              +++
```

```rust,compile_fail,E0596
struct Rectangle {
    width: u32,
}

impl Rectangle {
    fn grow(&mut self, by: u32) {
        self.width += by;
    }
}

fn main() {
    let r = Rectangle { width: 3 };
    r.grow(1);
}
```

```text
error[E0596]: cannot borrow `r` as mutable, as it is not declared as mutable
  --> ch05_e0596.rs:13:5
   |
13 |     r.grow(1);
   |     ^ cannot borrow as mutable
   |
help: consider changing this to be mutable
   |
12 |     let mut r = Rectangle { width: 3 };
   |         +++
```

另外，从 `&self` 方法里把字段**搬走**也不行（E0507），返回借用或克隆：

```rust,compile_fail,E0507
struct User {
    name: String,
}

impl User {
    fn name(&self) -> String {
        self.name
    }
}

fn main() {}
```

```text
error[E0507]: cannot move out of `self.name` which is behind a shared reference
 --> ch05_e0507_self.rs:7:9
  |
7 |         self.name
  |         ^^^^^^^^^ move occurs because `self.name` has type `String`, which does not implement the `Copy` trait
  |
help: consider cloning the value if the performance cost is acceptable
  |
7 |         self.name.clone()
  |                  ++++++++
```

> 🧠 对比：
> - **Swift**：`func area() -> Int`（隐式 `self`，只读）、`mutating func grow()`、`consuming func into()`（Swift 5.9）。Rust 的 `&self` / `&mut self` / `self` 恰好一一对应。
> - **Python**：显式写 `self`，和 Rust 一样；区别是 Rust 的 `self` 带借用语义。
> - **C++**：`const` 成员函数 ≈ `&self`；非 const 成员函数 ≈ `&mut self`；`&&`-限定成员函数 ≈ `self`。
> - **ObjC**：`-(void)foo`（实例方法）与 `+(instancetype)bar`（类方法）≈ 方法 与 关联函数。

方法名可以和字段同名，调用时带不带括号就能区分：

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn width(&self) -> bool {
        self.width > 0
    }
}

fn main() {
    let rect1 = Rectangle { width: 30, height: 50 };
    if rect1.width() {                       // 带括号：方法
        println!("The rectangle has a nonzero width; it is {}", rect1.width); // 不带括号：字段
    }
    println!("{}", rect1.height);
}
// 输出: The rectangle has a nonzero width; it is 30
```

这种「同名方法返回字段」就是 **getter**，也是后面「字段私有」的基础。**Rust 的 getter 命名约定是不加 `get_` 前缀**（`width()` 而不是 `get_width()`，Rust API 指南 C-GETTER）。

### 那个 `->` 运算符去哪了？（Where's the `->` Operator?）

C/C++ 里指针用 `->`，对象用 `.`。Rust 没有 `->`，而是用**自动引用和解引用（automatic referencing and dereferencing）**：
调用 `object.something()` 时，Rust 会自动给 `object` 添加 `&`、`&mut` 或 `*`，直到它与方法签名匹配。下面两种写法完全等价：

```rust
#[derive(Debug, Copy, Clone)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn distance(&self, other: &Point) -> f64 {
        let x_squared = f64::powi(other.x - self.x, 2);
        let y_squared = f64::powi(other.y - self.y, 2);
        f64::sqrt(x_squared + y_squared)
    }
}

fn main() {
    let p1 = Point { x: 0.0, y: 0.0 };
    let p2 = Point { x: 5.0, y: 6.5 };
    println!("{:.3}", p1.distance(&p2));      // 输出: 8.201
    println!("{:.3}", (&p1).distance(&p2));   // 输出: 8.201  手动写出的版本，完全等价
}
```

因为方法的 `self` 种类（`&self`/`&mut self`/`self`）已经明确，Rust 能**推出**该借用还是移动。这让方法调用的写法非常符合人体工学，也是 `Box<T>`、`Rc<T>`、多层 `&` 都能直接 `.method()` 的原因。

### 带有更多参数的方法（Methods with More Parameters）

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

fn main() {
    let rect1 = Rectangle { width: 30, height: 50 };
    let rect2 = Rectangle { width: 10, height: 40 };
    let rect3 = Rectangle { width: 60, height: 45 };

    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2)); // 输出: Can rect1 hold rect2? true
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3)); // 输出: Can rect1 hold rect3? false
    let _ = rect1.area();
}
```

### 关联函数（Associated Functions）

`impl` 块里**不以 `self` 作为第一个参数**的函数叫**关联函数**，用 `类型名::函数名()` 调用（类似 Java/Swift 的静态方法、ObjC 的类方法）。最常见的用途是**构造函数**：

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn square(size: u32) -> Self {
        Self { width: size, height: size }
    }
}

fn main() {
    let sq = Rectangle::square(3);
    println!("{} {}", sq.width, sq.height); // 输出: 3 3
}
```

- `Self`（大写）= 当前 `impl` 的类型；写 `-> Self`、`Self { … }` 可以在重命名类型时少改几处。
- **`new` 不是关键字**，只是约定俗成的构造函数名：`String::new()`、`Vec::new()`、`Box::new(x)`。当构造可能失败时返回 `Option<Self>` / `Result<Self, E>`。
- 把关联函数当方法调用会失败（E0599），编译器会提示你改成路径语法：

```rust,compile_fail,E0599
struct Rectangle {
    width: u32,
}

impl Rectangle {
    fn square(size: u32) -> Self {
        Self { width: size }
    }
}

fn main() {
    let r = Rectangle { width: 1 };
    let s = r.square(3);
}
```

```text
error[E0599]: no method named `square` found for struct `Rectangle` in the current scope
  --> ch05_e0599_assoc.rs:13:15
   |
 1 | struct Rectangle {
   | ---------------- method `square` not found for this struct
...
13 |     let s = r.square(3);
   |               ^^^^^^ this is an associated function, not a method
   |
   = note: found the following associated functions; to be used as methods, functions must have a `self` parameter
note: the candidate is defined in an impl for the type `Rectangle`
  --> ch05_e0599_assoc.rs:6:5
   |
 6 |     fn square(size: u32) -> Self {
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: use associated function syntax instead
   |
13 -     let s = r.square(3);
   |
```

方法同样可以写成「路径 + 显式 self」调用，也可以当函数指针传：

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

fn main() {
    let r = Rectangle { width: 3, height: 4 };
    println!("{}", Rectangle::area(&r)); // 输出: 12   与 r.area() 等价

    let rects = [Rectangle { width: 1, height: 2 }, Rectangle { width: 3, height: 3 }];
    let areas: Vec<u32> = rects.iter().map(Rectangle::area).collect(); // 方法直接当函数传
    println!("{areas:?}"); // 输出: [2, 9]
}
```

### 多个 `impl` 块（Multiple `impl` Blocks）

一个类型可以有**多个** `impl` 块：

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

fn main() {
    let r = Rectangle { width: 3, height: 4 };
    println!("{} {}", r.area(), r.can_hold(&Rectangle { width: 1, height: 1 })); // 输出: 12 true
}
```

这个例子里没必要拆开，但在以下场景很有用：

- 泛型类型针对**不同类型参数**提供不同方法：`impl Point<f32> { fn distance_from_origin(..) }`（第 10 章）；
- 不同的 `impl<T: Trait>` 约束；
- 按功能分块（构造 / 查询 / 修改），或把某些方法放进 `#[cfg(test)]`、`#[cfg(feature = "...")]` 的 `impl` 里。

### 关联常量（Associated Consts）

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    const MAX_SIDE: u32 = 10_000; // 关联常量，用 Rectangle::MAX_SIDE 访问

    fn new(width: u32, height: u32) -> Option<Self> {
        if width > Self::MAX_SIDE || height > Self::MAX_SIDE {
            None
        } else {
            Some(Self { width, height })
        }
    }
}

fn main() {
    println!("{}", Rectangle::MAX_SIDE);               // 输出: 10000
    println!("{}", Rectangle::new(1, 2).is_some());     // 输出: true
    println!("{}", Rectangle::new(99_999, 1).is_none()); // 输出: true
    let _ = Rectangle::new(1, 2).map(|r| r.width + r.height);
}
```

> 💡 小知识：除了 `&self`、`&mut self`、`self`，还有显式带类型的接收者：`self: &Self`（同 `&self`）、`self: Box<Self>`、`self: Rc<Self>`、`self: Pin<&mut Self>`（异步/自引用类型里常见）。
> 写 `mut self`（按值接收且可变）也很常见，用于 Builder：`fn port(mut self, p: u16) -> Self { self.port = p; self }`。

> 🔍 想不起名字时：「静态方法」「类方法」→ **关联函数（associated function）**；「构造函数」→ `new` 关联函数；「`self` 前面要不要加 `&`」→ 看是读、改还是消耗；「同一个类型多处写 impl」→ 多个 `impl` 块。

---

## 补充一：`derive` 全家桶——每个派生各给你什么

> 配套 demo：`cargo run -p lab --bin c05_derives`

`#[derive(…)]` 是**过程宏（derive macro）**：让编译器按字段自动生成 trait 的标准实现。常用清单：

| derive | 给你的能力 | 要求 | 常见搭配 / 坑 |
|---|---|---|---|
| `Debug` | `{:?}` / `{:#?}` / `dbg!` / `unwrap()` 报错信息 | 所有字段 `Debug` | **几乎总是加**；`Result::unwrap` 要求 `E: Debug` |
| `Clone` | `.clone()` 深拷贝 | 所有字段 `Clone` | 泛型 `T` 自动加 `T: Clone` 约束 |
| `Copy` | 赋值/传参自动按位拷贝 | 所有字段 `Copy` + 必须同时 `Clone`，不能有 `Drop` | 只给小而简单的类型 |
| `PartialEq` | `==` / `!=` | 所有字段 `PartialEq` | 浮点字段只能到这一档（`NaN != NaN`） |
| `Eq` | 标记「相等是自反的」（`a == a` 必为真） | 所有字段 `Eq`、需要 `PartialEq` | `HashMap` 的 key 需要 `Eq + Hash` |
| `Hash` | 可被哈希，能当 `HashMap`/`HashSet` 的 key | 所有字段 `Hash` | **必须与 `Eq` 一致**：`a == b ⇒ hash(a) == hash(b)` |
| `PartialOrd` | `<` `>` `<=` `>=`、`partial_cmp` | 所有字段 `PartialOrd`、需要 `PartialEq` | 按**字段声明顺序的字典序**；枚举按变体声明顺序 |
| `Ord` | 全序：`cmp`、`sort()`、`max()`、`BTreeMap` key | 所有字段 `Ord`、需要 `Eq + PartialOrd` | 浮点字段不行；用 `ordered-float` crate 或 `f64::total_cmp` |
| `Default` | `T::default()`、`..Default::default()` | 所有字段 `Default` | 枚举要用 `#[default]` 标记变体 |

**报错一览**（都是实际编译器输出）：

```rust,compile_fail,E0369
struct Version {
    major: u32,
}

fn main() {
    let a = Version { major: 1 };
    let b = Version { major: 1 };
    println!("{}", a == b);
}
```

```text
error[E0369]: binary operation `==` cannot be applied to type `Version`
 --> ch05_e0369.rs:8:22
  |
8 |     println!("{}", a == b);
  |                    - ^^ - Version
  |                    |
  |                    Version
  |
note: an implementation of `PartialEq` might be missing for `Version`
 --> ch05_e0369.rs:1:1
  |
1 | struct Version {
  | ^^^^^^^^^^^^^^ must implement `PartialEq`
help: consider annotating `Version` with `#[derive(PartialEq)]`
  |
1 + #[derive(PartialEq)]
2 | struct Version {
  |
```

```rust,compile_fail,E0277
use std::collections::HashSet;

#[derive(PartialEq, Eq)]
struct Version {
    major: u32,
}

fn main() {
    let mut set = HashSet::new();
    set.insert(Version { major: 1 });
}
```

```text
error[E0277]: the trait bound `Version: Hash` is not satisfied
    --> ch05_e0277_hash.rs:10:9
     |
  10 |     set.insert(Version { major: 1 });
     |         ^^^^^^ the trait `Hash` is not implemented for `Version`
     |
note: required by a bound in `HashSet::<T, S, A>::insert`
    --> .../library/std/src/collections/hash/set.rs:564:13
     |
 564 |     T: Eq + Hash,
     |             ^^^^ required by this bound in `HashSet::<T, S, A>::insert`
...
help: consider annotating `Version` with `#[derive(Hash)]`
     |
   4 + #[derive(Hash)]
   5 | struct Version {
     |
```

```rust,compile_fail,E0277
#[derive(PartialEq, Eq)]
struct Reading {
    celsius: f64,
}

fn main() {}
```

```text
error[E0277]: the trait bound `f64: Eq` is not satisfied
   --> ch05_e0277_eq.rs:3:5
    |
  1 | #[derive(PartialEq, Eq)]
    |                     -- in this derive macro expansion
  2 | struct Reading {
  3 |     celsius: f64,
    |     ^^^^^^^^^^^^ the trait `Eq` is not implemented for `f64`
    |
    = help: the following other types implement trait `Eq`:
              i128
              i16
              i32
              i64
              i8
              isize
              u128
              u16
            and 4 others
```

```rust,compile_fail,E0277
#[derive(PartialEq, Eq, Ord)]
struct Version {
    major: u32,
}

fn main() {}
```

```text
error[E0277]: can't compare `Version` with `Version`
   --> ch05_e0277_ord.rs:2:8
    |
  1 | #[derive(PartialEq, Eq, Ord)]
    |                         --- in this derive macro expansion
  2 | struct Version {
    |        ^^^^^^^ no implementation for `Version < Version` and `Version > Version`
    |
    = help: the trait `PartialOrd` is not implemented for `Version`
help: consider annotating `Version` with `#[derive(PartialOrd)]`
    |
  2 + #[derive(PartialOrd)]
  3 | struct Version {
    |
```

### 每个 derive 到底「展开」成什么？

以 `Clone` 和 `PartialEq` 为例（**示意**，真实展开更啰嗦，可以用 `cargo expand` 看）：

```rust
struct Point {
    x: i32,
    y: i32,
}

// #[derive(Clone)] 约等于：
impl Clone for Point {
    fn clone(&self) -> Self {
        Point { x: self.x.clone(), y: self.y.clone() } // 逐字段 clone
    }
}

// #[derive(PartialEq)] 约等于：
impl PartialEq for Point {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y // 逐字段比较
    }
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a.clone();
    println!("{}", a == b); // 输出: true
}
```

`derive(PartialOrd)` 是**字典序**：先比第一个字段，相等再比第二个……所以字段顺序**有语义**：

```rust
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Level {
    Low,  // 越靠前越小
    Mid,
    High,
}

fn main() {
    let a = Version { major: 1, minor: 9, patch: 9 };
    let b = Version { major: 2, minor: 0, patch: 0 };
    println!("{}", a < b);              // 输出: true  先比 major
    println!("{}", Level::Low < Level::High); // 输出: true  按变体声明顺序
    let mut vs = [b, a, Version { major: 1, minor: 10, patch: 0 }];
    vs.sort();
    println!("{:?}", vs.iter().map(|v| (v.major, v.minor)).collect::<Vec<_>>());
    // 输出: [(1, 9), (1, 10), (2, 0)]
}
```

`Hash` 与 `Eq` 的一致性：**相等的值必须有相同的哈希**。同时 derive 两者一般不会出错；自己手写其中一个时要小心：

```rust
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
struct Version {
    major: u32,
    minor: u32,
}

fn hash_of<T: Hash>(t: &T) -> u64 {
    let mut h = DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

fn main() {
    let a = Version { major: 1, minor: 2 };
    let b = a;
    println!("{}", hash_of(&a) == hash_of(&b)); // 输出: true
}
```

> ⚠️ 坑：`f64`/`f32` 只能 `PartialEq`/`PartialOrd`，因为 `NaN != NaN`。含浮点字段的结构体没法 `Eq`/`Ord`/`Hash`，不能直接当 `HashMap` key、也不能 `.sort()`
> （要用 `sort_by(|a, b| a.partial_cmp(b).unwrap())` 或 `f64::total_cmp`）。
> `c05_derives` 里 `Reading { celsius: NaN } == Reading { celsius: NaN }` 打印 `false`。

> ⚠️ 坑：泛型结构体 `struct Wrapper<T> { inner: T }` 上 `#[derive(Clone)]` 会展开成 `impl<T: Clone> Clone for Wrapper<T>`——即使 `Wrapper` 里只存了 `Rc<T>`（不需要 `T: Clone`）也会被强加这个约束。这是 derive 的已知局限，必要时手写 impl。

> 🛠️ 社区实践：
> - **经验顺序**：值类型小数据 → `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]`；业务结构体至少 `Debug, Clone, PartialEq`；配置类加 `Default`；要序列化加 `serde::{Serialize, Deserialize}`（第三方 derive，见 [x03](x03-community-crates.md)）。
> - 第三方 derive 宏很多：`thiserror::Error`、`strum::{Display, EnumIter}`、`derive_more::{From, Add, Display}`、`clap::Parser`、`bon::Builder`。它们都是同一机制。
> - `Eq` 是「承诺」不是功能：忘记加 `Eq` 只会让你用不了 `HashMap` key，clippy 的 `derive_partial_eq_without_eq` 会提醒你补上。

> 🔍 想不起名字时：「让结构体能比较相等」→ `PartialEq`；「能排序」→ `Ord`；「能当 HashMap key」→ `Eq + Hash`；「能拷贝」→ `Clone`/`Copy`；「能默认构造」→ `Default`；「能打印」→ `Debug`/`Display`。

---

## 补充二：`Display`、`Default` 与 newtype

> 配套 demo：`cargo run -p lab --bin c05_display_newtype`、`cargo run -p lab --bin c05_default_builder`

### 手写 `Display`

```rust
use std::fmt;

struct Point {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y) // write! 往 Formatter 里写，返回 fmt::Result
    }
}

fn main() {
    let p = Point { x: 3, y: -4 };
    println!("{p}");              // 输出: (3, -4)
    let s: String = p.to_string(); // 实现 Display 就自动得到 ToString，白送 to_string()
    println!("{s:?} {}", s.len()); // 输出: "(3, -4)" 7
}
```

- `Display` = 给**用户**看（`{}`）；`Debug` = 给**程序员**看（`{:?}`）。
- 实现 `Display` 就免费获得 `.to_string()`（blanket impl：`impl<T: Display> ToString for T`）。
- 想让 `{:>8}`、`{:*^8}` 这类宽度/对齐/填充对你的类型也生效，用 `f.pad(...)`，而不是 `write!`：

```rust
use std::fmt;

struct Name(&'static str);

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.0)
    }
}

fn main() {
    println!("[{:>8}] [{:<8}] [{:^8}] [{:*^8}]", Name("abc"), Name("abc"), Name("abc"), Name("abc"));
    // 输出: [     abc] [abc     ] [  abc   ] [**abc***]
}
```

> 🧠 对比：`Display` ≈ Java 的 `toString()`、Swift 的 `CustomStringConvertible.description`、Python 的 `__str__`；`Debug` ≈ Python 的 `__repr__`、Swift 的 `CustomDebugStringConvertible`。

### `Default`：缺省值与更新语法

```rust
#[derive(Debug, Clone, PartialEq)]
struct Config {
    host: String,
    port: u16,
    verbose: bool,
    retries: u32,
}

// 默认值不是「全零」时就要手写 Default
impl Default for Config {
    fn default() -> Self {
        Config { host: "localhost".to_string(), port: 8080, verbose: false, retries: 3 }
    }
}

fn main() {
    let c1 = Config::default();
    let c2 = Config { port: 9000, verbose: true, ..Default::default() }; // 只写关心的字段
    println!("{c1:?}");
    println!("{c2:?}");
}
// 输出:
// Config { host: "localhost", port: 8080, verbose: false, retries: 3 }
// Config { host: "localhost", port: 9000, verbose: true, retries: 3 }
```

全部字段都有 `Default` 时可以直接 `#[derive(Default)]`（数字为 0、`bool` 为 `false`、`String`/`Vec` 为空、`Option` 为 `None`）。枚举要用 `#[default]` 指明：

```rust
#[derive(Debug, Default)]
enum Level {
    Low,
    #[default]
    Mid,
    High,
}

fn main() {
    println!("{:?}", Level::default()); // 输出: Mid
    let _ = (Level::Low, Level::High);
}
```

### newtype 模式：给类型换件外套

只有一个字段的元组结构体，把一个已有类型包成**全新的类型**。三大用途：

**① 类型安全（单位、ID）——运行时零开销**

```rust
struct Meters(f64);
struct Feet(f64);

fn describe(h: Meters) -> f64 {
    h.0
}

fn main() {
    println!("{}", describe(Meters(1.8)));
    println!("{}", std::mem::size_of::<Meters>() == std::mem::size_of::<f64>()); // 输出: true
    // describe(Feet(6.0)); // 不同类型，编译不过（见下）
}
// 第一行输出: 1.8
```

```rust,compile_fail,E0308
struct Meters(f64);
struct Feet(f64);

fn describe(h: Meters) -> f64 {
    h.0
}

fn main() {
    describe(Feet(6.0));
}
```

```text
error[E0308]: mismatched types
 --> ch05_e0308_newtype.rs:9:14
  |
9 |     describe(Feet(6.0));
  |     -------- ^^^^^^^^^ expected `Meters`, found `Feet`
  |     |
  |     arguments to this function are incorrect
  |
note: function defined here
 --> ch05_e0308_newtype.rs:4:4
  |
4 | fn describe(h: Meters) -> f64 {
  |    ^^^^^^^^ ---------
```

同样的道理：`struct UserId(u32); struct OrderId(u32);` 让 `find_order(user_id, order_id)` 不会把两个 ID 传反。

**② 给新类型定制运算和 trait**：包装类型本身没有 `Add`、`Display`，你要自己实现：

```rust,compile_fail,E0369
struct Meters(f64);
struct Feet(f64);

fn main() {
    let _ = Meters(1.0) + Feet(1.0);
}
```

```text
error[E0369]: cannot add `Feet` to `Meters`
  --> ch05_e0369_add.rs:5:25
   |
 5 |     let _ = Meters(1.0) + Feet(1.0);
   |             ----------- ^ --------- Feet
   |             |
   |             Meters
   |
note: an implementation of `Add<Feet>` might be missing for `Meters`
  --> ch05_e0369_add.rs:1:1
   |
 1 | struct Meters(f64);
   | ^^^^^^^^^^^^^ must implement `Add<Feet>`
```

**③ 绕过孤儿规则（orphan rule）**：只有 trait 或类型**至少一个**是你自己 crate 里定义的，才能写 `impl Trait for Type`。
`impl Display for Vec<String>` 两个都是外来的，被禁止：

```rust,compile_fail,E0117
use std::fmt;

impl fmt::Display for Vec<String> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.join(", "))
    }
}

fn main() {}
```

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
 --> ch05_e0117.rs:3:1
  |
3 | impl fmt::Display for Vec<String> {
  | ^^^^^^^^^^^^^^^^^^^^^^-----------
  |                       |
  |                       `Vec` is not defined in the current crate
  |
  = note: impl doesn't have any local type before any uncovered type parameters
  = note: for more information see https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules
  = note: define and implement a trait or new type instead
```

包一层就可以：

```rust
use std::fmt;

struct Names(Vec<String>);

impl fmt::Display for Names {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join("、"))
    }
}

fn main() {
    let n = Names(vec!["张三".into(), "李四".into()]);
    println!("{n}"); // 输出: [张三、李四]
}
```

> 🛠️ 社区实践：想让 newtype 直接用内部类型的所有方法，可以实现 `Deref<Target = Inner>`，但社区对此有分歧：Deref 本来是为智能指针设计的，滥用会让 API 边界模糊（Rust API 指南建议只给「智能指针」实现）。
> 更常见的是 `derive_more`（`#[derive(From, Into, Display, Add)]`）或手写几个转发方法。想要「从内部类型转换」实现 `From<Inner>`，`.into()` 就能用。
> `#[repr(transparent)]`（见下面的布局一节）保证 newtype 与内部类型 ABI 相同，可以在 FFI 里使用。

> 🧠 对比：Haskell 的 `newtype`、Swift 的「包装 struct」（`struct UserID { let raw: Int }`）、Go 的 `type UserID int`（Go 的 defined type 更轻，但也有运算符自动继承的差别）、C++ 的强类型 typedef 库（如 `boost::strong_typedef`）。

---

## 补充三：字段私有、getter/setter、Builder 与 `#[non_exhaustive]`

> 配套 demo：`cargo run -p lab --bin c05_default_builder`

### 字段默认私有，`pub` 逐个开放

「私有」的边界是**模块**（不是类型）：同一个模块里的代码可以访问彼此的私有字段，模块外不行。第 7 章会系统讲模块，这里只需要知道：

```rust
mod temperature {
    /// 摄氏温度，必须在绝对零度以上。字段私有 → 外部不能随便构造
    #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
    pub struct Temperature {
        celsius: f64,
    }

    impl Temperature {
        pub const ABSOLUTE_ZERO: f64 = -273.15;

        pub fn new(celsius: f64) -> Result<Self, String> {
            if celsius < Self::ABSOLUTE_ZERO {
                Err(format!("{celsius} °C 低于绝对零度"))
            } else {
                Ok(Temperature { celsius })
            }
        }

        pub fn celsius(&self) -> f64 {
            self.celsius
        }
    }
}

fn main() {
    let t = temperature::Temperature::new(25.0).unwrap();
    println!("{}", t.celsius());                               // 输出: 25
    println!("{:?}", temperature::Temperature::new(-500.0));   // 输出: Err("-500 °C 低于绝对零度")
}
```

外部想绕过校验直接读/造都会被拒绝：

```rust,compile_fail,E0616
mod temperature {
    pub struct Temperature {
        celsius: f64,
    }

    impl Temperature {
        pub fn new(c: f64) -> Self {
            Temperature { celsius: c }
        }
    }
}

fn main() {
    let t = temperature::Temperature::new(1.0);
    println!("{}", t.celsius);
}
```

```text
error[E0616]: field `celsius` of struct `Temperature` is private
  --> ch05_e0616.rs:15:22
   |
15 |     println!("{}", t.celsius);
   |                      ^^^^^^^ private field
```

```rust,compile_fail,E0451
mod temperature {
    pub struct Temperature {
        celsius: f64,
    }
}

fn main() {
    let t = temperature::Temperature { celsius: 9999.0 };
}
```

```text
error[E0451]: field `celsius` of struct `Temperature` is private
 --> ch05_e0451.rs:8:40
  |
8 |     let t = temperature::Temperature { celsius: 9999.0 };
  |                                        ^^^^^^^ private field
```

这就是「**让非法状态无法被构造**」：只要字段私有，唯一的创建途径就是 `new`，`new` 里做校验，持有 `Temperature` 的任何代码都可以信任它合法。

### getter / setter 命名约定（Rust API 指南）

| 用途 | 命名 | 例子 |
|---|---|---|
| 读取（返回拷贝/借用） | `field()`，**不加 `get_`** | `fn name(&self) -> &str` |
| 可变访问 | `field_mut()` | `fn tags_mut(&mut self) -> &mut Vec<String>` |
| 设置 | `set_field(v)` | `fn set_name(&mut self, name: impl Into<String>)` |
| 布尔查询 | `is_xxx()` / `has_xxx()` | `fn is_verified(&self) -> bool` |
| 廉价借用转换 | `as_xxx()` | `fn as_str(&self) -> &str` |
| 可能昂贵的转换 | `to_xxx()` | `fn to_string(&self) -> String` |
| 消耗 self 的转换 | `into_xxx()` | `fn into_bytes(self) -> Vec<u8>` |
| 构造 | `new` / `with_xxx` / `from_xxx` / `default` | `Vec::with_capacity(n)` |

```rust
#[derive(Debug, Default)]
struct Profile {
    name: String,
    tags: Vec<String>,
    verified: bool,
}

impl Profile {
    fn name(&self) -> &str {
        &self.name // 返回 &str 而不是 &String：更通用
    }
    fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into(); // &str / String 都能传进来
    }
    fn tags(&self) -> &[String] {
        &self.tags
    }
    fn tags_mut(&mut self) -> &mut Vec<String> {
        &mut self.tags
    }
    fn is_verified(&self) -> bool {
        self.verified
    }
}

fn main() {
    let mut p = Profile::default();
    p.set_name("小李");
    p.tags_mut().push("rust".into());
    println!("{} {:?} {}", p.name(), p.tags(), p.is_verified()); // 输出: 小李 ["rust"] false
}
```

> ⚠️ 坑：字段私有 + getter 返回 `&mut` 时，编译器按**方法签名**借用整个结构体：`let a = p.a_mut(); let b = p.b_mut();` 会因为两次可变借用 `p` 而失败，直接访问 `&mut p.a`、`&mut p.b`（同模块内）却可以。
> 设计公共 API 时如果需要同时借出多个字段，提供 `fn split(&mut self) -> (&mut A, &mut B)`。

> 🧠 对比：Swift 的 `private(set) var`、Kotlin 的属性；Rust 没有「属性」语法糖，getter/setter 都是普通方法。
> 在一个 crate 内部（模块之间），Rust 程序员更倾向直接用 `pub(crate)` 字段，而不是为每个字段写 getter（见[第 7 章](ch07-modules-and-packages.md)）。

### Builder 模式预览

字段很多、有些可选、需要校验时，用 **Builder**：先收集配置，最后 `build()` 一次校验并返回 `Result`。

```rust
#[derive(Debug)]
struct Server {
    host: String,
    port: u16,
    workers: usize,
    tls: bool,
}

struct ServerBuilder {
    host: String,
    port: u16,
    workers: usize,
    tls: bool,
}

impl ServerBuilder {
    fn new(host: impl Into<String>) -> Self {
        ServerBuilder { host: host.into(), port: 80, workers: 4, tls: false }
    }
    // 「mut self → Self」：每个方法拿走自己、改完再返回，所以可以一条链写到底
    fn port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }
    fn workers(mut self, n: usize) -> Self {
        self.workers = n;
        self
    }
    fn tls(mut self, on: bool) -> Self {
        self.tls = on;
        self
    }
    fn build(self) -> Result<Server, String> {
        if self.host.is_empty() {
            return Err("host 不能为空".to_string());
        }
        if self.workers == 0 {
            return Err("workers 至少为 1".to_string());
        }
        Ok(Server { host: self.host, port: self.port, workers: self.workers, tls: self.tls })
    }
}

fn main() {
    let ok = ServerBuilder::new("example.com").port(443).tls(true).workers(8).build();
    println!("{ok:?}");
    println!("{:?}", ServerBuilder::new("").build());
}
// 输出:
// Ok(Server { host: "example.com", port: 443, workers: 8, tls: true })
// Err("host 不能为空")
```

> 🛠️ 社区实践：手写 Builder 是样板代码，真实项目常用 `bon`、`typed-builder`、`derive_builder` 自动生成（`bon` 还能直接给函数生成 builder）。
> 标准库自己的例子：`std::process::Command`、`std::thread::Builder`、`std::fs::OpenOptions`。
> 两种风格：**按值 builder**（`mut self -> Self`，一次性链）与**按引用 builder**（`&mut self -> &mut Self`，可以在变量上反复调用）；`Command` 用后者。

### `#[non_exhaustive]`：给公共类型留升级余地

库作者想「以后可能加字段/变体，但不想算破坏兼容」，就给公共结构体/枚举加 `#[non_exhaustive]`。
**它只对其它 crate 生效**（同一个 crate 里没有任何限制）：外部 crate 不能用结构体字面量构造它、模式匹配必须写 `..`、`match` 枚举必须有 `_` 分支。
下面用两个 crate 实测（`rustc --crate-type lib` 编译库，再用 `--extern` 编译使用者；因为 `rustdoc --test` 无法跨 crate，这里不用代码围栏）：

库 `shapelib.rs`：

```text
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct Config { pub host: String, pub port: u16 }
impl Config { pub fn new(host: &str) -> Config { Config { host: host.to_string(), port: 80 } } }

#[derive(Debug)]
#[non_exhaustive]
pub enum Event { Click, Key(char) }
```

使用者里这样写会失败：

```text
error[E0639]: cannot create non-exhaustive struct using struct expression
 --> user_bad.rs:4:13
  |
4 |     let c = Config { host: "a".to_string(), port: 1 };
  |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

error[E0638]: `..` required with struct marked as non-exhaustive
 --> user_bad.rs:5:9
  |
5 |     let Config { host, port } = Config::new("b");
  |         ^^^^^^^^^^^^^^^^^^^^^

error[E0004]: non-exhaustive patterns: `_` not covered
  --> user_bad2.rs:5:11
   |
 5 |     match e {
   |           ^ pattern `_` not covered
   |
   = note: `Event` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
```

正确用法（实测输出 `x 80` / `key a`）：

```text
let c = Config::new("x");
let Config { host, .. } = &c;
match e { Event::Click => .., Event::Key(k) => .., _ => /* 未来的变体 */ }
```

> 💡 小知识：`#[non_exhaustive]` 在本 crate 内没有效果，所以 `lab` 里的单文件 demo 无法演示它；标准库里 `std::io::ErrorKind`、`std::net::IpAddr` 的部分类型都用了它。

---

## 补充四：结构体的内存布局与 `#[repr]` 预览

> 配套 demo：`cargo run -p lab --bin c05_layout_repr`

默认的 `repr(Rust)` **不保证字段顺序**，编译器可以重排字段来减少填充（padding）。实测（`aarch64` + rustc 1.97）：

| 类型 | 字段 | `size_of` | 说明 |
|---|---|---|---|
| `RustLayout` | `u8, u32, u8` | **8** | 编译器把两个 `u8` 挨在一起 |
| `CLayout`（`repr(C)`） | `u8, u32, u8` | **12** | 严格按声明顺序，a 后补 3 字节 padding，c 后补 3 字节尾部 padding |
| `CSorted`（`repr(C)`，大字段放前） | `u32, u8, u8` | 8 | 手工排序也能紧凑 |
| `Packed`（`repr(C, packed)`） | `u8, u32, u8` | **6** | 无 padding，但字段可能未对齐 |

```rust
use std::mem::{align_of, offset_of, size_of};

#[allow(dead_code)]
struct RustLayout { a: u8, b: u32, c: u8 }

#[allow(dead_code)]
#[repr(C)]
struct CLayout { a: u8, b: u32, c: u8 }

#[repr(align(64))]
struct CacheLine(u8);

#[repr(transparent)]
struct Meters(f64);

struct Empty;

fn main() {
    println!("{} {}", size_of::<RustLayout>(), size_of::<CLayout>()); // 输出: 8 12
    println!("{} {} {}", offset_of!(CLayout, a), offset_of!(CLayout, b), offset_of!(CLayout, c)); // 输出: 0 4 8
    println!("{} {}", size_of::<CacheLine>(), align_of::<CacheLine>()); // 输出: 64 64
    println!("{} {}", size_of::<Meters>(), size_of::<Empty>()); // 输出: 8 0
}
```

常用 `repr`：

| 属性 | 作用 |
|---|---|
| `#[repr(C)]` | 与 C 完全一致的布局，**FFI 必备**；字段顺序固定 |
| `#[repr(transparent)]` | 单字段（外加零大小字段）包装器，ABI 与内部类型相同；newtype 过 FFI 用 |
| `#[repr(packed)]` / `#[repr(C, packed)]` | 去掉 padding，节省内存，但引用字段可能未对齐 → 取引用是 E0793 |
| `#[repr(align(N))]` | 强制对齐到 N 字节（缓存行对齐避免伪共享） |
| `#[repr(u8)]`、`#[repr(i32)]` … | 用于**枚举**，指定判别值底层整数类型（第 6 章） |

```rust,compile_fail,E0793
#[repr(C, packed)]
struct Packed {
    a: u8,
    b: u32,
}

fn main() {
    let p = Packed { a: 1, b: 2 };
    let r = &p.b;
    println!("{}", r);
}
```

```text
error[E0793]: reference to field of packed struct is unaligned
 --> ch05_e0793.rs:9:13
  |
9 |     let r = &p.b;
  |             ^^^^
  |
  = note: this struct is 1-byte aligned, but the type of this field may require higher alignment
  = note: creating a misaligned reference is undefined behavior (even if that reference is never dereferenced)
```

```rust,compile_fail,E0690
#[repr(transparent)]
struct Wrapper {
    a: u32,
    b: u32,
}

fn main() {}
```

```text
error[E0690]: transparent struct needs at most one field with non-trivial size or alignment, but has 2
 --> ch05_e0690.rs:2:1
  |
2 | struct Wrapper {
  | ^^^^^^^^^^^^^^ needs at most one field with non-trivial size or alignment, but has 2
3 |     a: u32,
  |     ------ this field has non-zero size or requires alignment
4 |     b: u32,
  |     ------ this field has non-zero size or requires alignment
```

> ⚠️ 坑：布局属于**实现细节**。不加 `repr` 时不要对 `size_of` 的具体数值做假设、不要用 `unsafe` 去「按偏移读结构体」；用 `repr(C)` 显式承诺。
> 想省内存：**不要手动排序字段**，让默认的 `repr(Rust)` 去优化；只在 `repr(C)` 下才需要自己排（大字段在前）。

> 🧠 对比：C/C++ 的字段顺序固定 = `repr(C)`；Swift 的 struct 布局也不保证（有 `MemoryLayout<T>.size/stride/alignment`），Rust 的 `size_of` / `align_of` 对应它们。

---

## 小结

- 三种结构体：**具名字段**（描述事物）、**元组结构体**（给元组起名 / newtype）、**单元结构体**（只挂 trait / 标记）。
- 构造要写全字段；`mut` 是整个实例的属性；更新语法 `..other` 本质是**赋值**，非 `Copy` 字段会被移动。
- 方法放在 `impl` 里：`&self` 读、`&mut self` 改、`self` 消耗；没有 `self` 的是**关联函数**（常用作构造函数）；一个类型可以有多个 `impl`；方法调用有自动引用/解引用。
- 打印靠 `Debug`（`#[derive(Debug)]` + `{:?}` / `{:#?}` / `dbg!`），面向用户的输出手写 `Display`。
- 社区日常：`derive` 清单、`Default` + `..Default::default()`、newtype、字段私有 + `new` 校验、Builder、`#[non_exhaustive]`。

---

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 定义结构体 | `struct S { a: T, b: U }` | 5.1 |
| 构造实例 | `S { a: 1, b: x }` | 5.1 |
| 字段与变量同名 | `S { a, b }`（简写） | 字段初始化简写 |
| 基于旧实例改几个字段 | `S { a: 9, ..old }` | 结构体更新语法 |
| 缺省值 + 只写关心的字段 | `S { a: 9, ..Default::default() }` | Default |
| 给元组起名 | `struct Color(u8, u8, u8);` | 元组结构体 |
| 只想挂 trait 的空类型 | `struct Marker;` | 单元结构体 |
| 打印调试 | `#[derive(Debug)]` + `{:?}` / `{:#?}` / `dbg!(&x)` | 5.2 |
| 给用户看 | `impl fmt::Display for S` | 补充二 |
| 定义方法 | `impl S { fn f(&self) {} }` | 5.3 |
| 修改自己的方法 | `fn f(&mut self)`（调用者需 `let mut`） | 5.3 |
| 消耗自己 | `fn f(self)` / `fn into_x(self)` | 5.3 |
| 构造函数 | `fn new(..) -> Self` | 关联函数 |
| 当前类型别名 | `Self` | 关联函数 |
| 关联常量 | `const MAX: u32 = 10;`（在 impl 里） | 关联常量 |
| 比较 / 排序 / 哈希 / 拷贝 / 默认 | `derive(PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy, Default)` | derive 全家桶 |
| 区分同形状的类型 | newtype：`struct UserId(u32);` | newtype |
| 绕过孤儿规则 | newtype 包一层再 impl | newtype |
| 隐藏字段 | 不写 `pub` + `new`/getter | 补充三 |
| getter 命名 | `name()`，不要 `get_name()` | 补充三 |
| 可选很多配置 | Builder 模式 / `bon` crate | 补充三 |
| 公共类型以后可能加字段 | `#[non_exhaustive]` | 补充三 |
| 查看大小/对齐/偏移 | `size_of::<T>()` / `align_of::<T>()` / `offset_of!(T, f)` | 补充四 |
| 与 C 布局一致 | `#[repr(C)]` | 补充四 |

## 常见编译错误

| 错误码 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| E0063 | 缺字段 | `User { active: true }`（少 `email`） | 补全；或 `..Default::default()` |
| E0560 | 结构体没有这个字段 | `S { width: 1, depth: 2 }` | 改字段名 |
| E0609 | 访问不存在的字段 | `r.height` | 改字段名 |
| E0594 | 给不可变绑定/`&` 后面的字段赋值 | `let u = ..; u.email = ..` / `&self` 里改字段 | `let mut` / `&mut self` |
| E0596 | 在非 `mut` 绑定上调用 `&mut self` 方法 | `let r = ..; r.grow(1)` | `let mut r` |
| E0382 | 更新语法/`self` 方法后继续用被移走的值 | `..user1` 后读 `user1.username`；`r.into_x()` 后用 `r` | 克隆 / 只取 Copy 字段 / 改成借用 |
| E0507 | 从 `&self` 搬出字段 | `fn name(&self) -> String { self.name }` | 返回 `&str` 或 `.clone()` |
| E0106 | 结构体里存引用却没写生命周期 | `username: &str` | 改 `String`；或 `struct S<'a>` |
| E0277 | `{:?}` 用于没 derive Debug 的类型；`HashSet` 要 `Hash`；`Eq` 的字段含 `f64` | `println!("{x:?}")` | `#[derive(Debug)]` / `Hash` / 去掉 `Eq` |
| E0369 | `==`/`+` 等二元运算符没有实现 | `a == b`（无 `PartialEq`） | `#[derive(PartialEq)]` / 实现 `Add` |
| E0599 | 找不到方法（或把关联函数当方法） | `r.square(3)` | `Rectangle::square(3)` |
| E0423 | 把具名字段结构体当函数调用 | `Rectangle(30, 50)` | 用花括号 `Rectangle { width: 30, height: 50 }` |
| E0308 | newtype/元组结构体类型不匹配 | `describe(Feet(6.0))` | 显式转换 `Meters::from(feet)` |
| E0616 | 读取私有字段 | `t.celsius`（模块外） | 加 getter / 改 `pub` |
| E0451 | 结构体字面量里用了私有字段 | `Temperature { celsius: .. }`（模块外） | 通过 `new` 构造 |
| E0117 | 孤儿规则 | `impl Display for Vec<String>` | newtype 包一层 |
| E0639 / E0638 | `#[non_exhaustive]` 结构体在外部 crate 被字面量构造/解构 | `Config { .. }` / `let Config { a, b } = c` | 用构造函数；解构时加 `..` |
| E0793 | 对 `packed` 结构体字段取引用 | `&p.b` | 先拷贝出来 `let b = p.b;` |
| E0690 | `repr(transparent)` 有多个非零大小字段 | 两个 `u32` 字段 | 只留一个 |

## 动手实验

1. `cargo run -p lab --bin c05_structs_basic`：去掉 `let mut user` 的 `mut` 看 E0594；漏写一个字段看 E0063；把 `username: String` 改成 `&str` 看 E0106。
2. `cargo run -p lab --bin c05_rectangle_methods`：删掉 `#[derive(Debug)]` 看 E0277；在 `area(&self)` 里写 `self.width = 1` 看 E0594；`rect.square(3)` 看 E0599。同时留意 stderr 里 `dbg!` 的输出。
3. `cargo run -p lab --bin c05_derives`：把 `Level` 的变体顺序反过来，观察 `High > Mid` 的结果；给 `Reading` 加 `Eq` 看 E0277。
4. `cargo run -p lab --bin c05_display_newtype`：试着 `Meters(1.0) + Feet(1.0)`（E0369）；把 `impl Display for Name` 里的 `f.pad` 换成 `write!`，对比 `{:>8}` 的效果。
5. `cargo run -p lab --bin c05_default_builder`：在 `main` 里直接构造 `Temperature { .. }`（E0451）；把 builder 方法的 `mut self` 改成 `&mut self`，改写调用方式。
6. `cargo run -p lab --bin c05_layout_repr`：调换 `CLayout` 字段顺序，观察 `size_of` 与 `offset_of!`；对 `Packed` 的字段取引用（E0793）。
7. **自己写**：用 Builder 模式为你熟悉的某个 iOS 类（例如 `URLRequest`）写一个 Rust 版本，字段私有，`build()` 做校验。

## 自测题

**1. 结构体更新语法 `..user1` 之后还能用 `user1` 吗？**

<details><summary>答案</summary>

看取了哪些字段。`..user1` 对每个未显式给出的字段做「赋值」：`Copy` 字段是拷贝，非 `Copy` 字段（如 `String`）是**移动**。如果移动了 `String` 字段，`user1` 就不能再整体使用（只能用没被搬走的字段）；如果只取了 `Copy` 字段，`user1` 依然完整。

</details>

**2. `&self`、`&mut self`、`self` 的区别？各举一个标准库里的方法。**

<details><summary>答案</summary>

`&self` 只读借用（`Vec::len`）；`&mut self` 可变借用，调用者需要 `mut` 绑定（`Vec::push`）；`self` 消耗实例（`Vec::into_iter`、`Option::unwrap`、`String::into_bytes`）。

</details>

**3. 为什么 Rust 没有 `->` 运算符？**

<details><summary>答案</summary>

方法调用会**自动引用/解引用**：编译器根据方法的 `self` 类型自动给调用者加 `&`、`&mut` 或 `*`（可以穿过多层引用和 `Box`、`Rc` 等智能指针），所以只要一个 `.`。

</details>

**4. `Rectangle::square(3)` 与 `r.area()` 在定义上有什么区别？**

<details><summary>答案</summary>

`square` 是**关联函数**（没有 `self` 参数），通过类型名 `::` 调用，常作构造函数；`area` 是**方法**（第一个参数是某种 `self`），通过实例 `.` 调用。方法也可以用 `Rectangle::area(&r)` 的路径形式调用。

</details>

**5. 一个含 `f64` 字段的结构体，能 `derive(Eq)` / `derive(Ord)` / 当 `HashMap` 的 key 吗？为什么？**

<details><summary>答案</summary>

不能。`f64` 只有 `PartialEq`/`PartialOrd`，因为 `NaN != NaN`，相等关系不自反，也没有全序。可以 `derive(PartialEq, PartialOrd)`。要当 key 或排序，换成 `ordered-float::OrderedFloat<f64>`、存整数（比如以「分」为单位）、或排序时用 `f64::total_cmp`。

</details>

**6. newtype 解决了什么问题？运行时有开销吗？**

<details><summary>答案</summary>

编译期区分语义不同但表示相同的类型（`Meters` vs `Feet`，`UserId` vs `OrderId`）、给外部类型实现外部 trait（绕过孤儿规则）、限制/扩展内部类型的接口。没有运行时开销：`size_of::<Meters>() == size_of::<f64>()`，加 `#[repr(transparent)]` 还能保证 ABI 相同。

</details>

**7. 为什么 getter 要叫 `name()` 而不是 `get_name()`？什么时候不需要 getter？**

<details><summary>答案</summary>

Rust API 指南（C-GETTER）约定：简单读取不加 `get_` 前缀，`get` 留给「可能失败/带参数」的接口（如 `Vec::get(i)`）。同一个 crate 内的模块之间，如果不需要维护不变式，可以直接用 `pub(crate)` 字段，不必写 getter。

</details>

**8. `#[non_exhaustive]` 对本 crate 内部有影响吗？**

<details><summary>答案</summary>

没有，只对其他 crate 生效：外部不能用字面量构造该结构体，解构必须写 `..`，`match` 枚举必须有通配分支。这让库作者以后增加字段/变体不算破坏性变更。

</details>

**9. `size_of::<(u8, u32, u8)>()`、`#[repr(C)]` 的 `{u8, u32, u8}` 各是多少？为什么不同？**

<details><summary>答案</summary>

默认 `repr(Rust)` 可以重排字段，本机实测 `struct {u8, u32, u8}` 是 8 字节；`repr(C)` 保持声明顺序，插入 padding 得到 12 字节。不加 `repr` 时不要依赖具体数值。

</details>

## 关键词索引

- `#[derive(...)]` → derive 全家桶
- `#[non_exhaustive]` → 补充三
- `#[repr(C)]` / `repr(transparent)` / `repr(packed)` / `repr(align)` / `repr(u8)` → 补充四
- `..` 更新语法 → 结构体更新语法
- `Self` → 关联函数
- `align_of` / `size_of` / `offset_of!` → 补充四
- `Clone` / `Copy` / `PartialEq` / `Eq` / `Hash` / `PartialOrd` / `Ord` / `Default` / `Debug` → derive 全家桶
- `dbg!` / `{:?}` / `{:#?}` → 5.2
- `Default` / `..Default::default()` → 补充二
- `Display` / `f.pad` / `to_string` → 补充二
- `impl` 块 → 5.3
- `&self` / `&mut self` / `self` → 5.3
- `mut self`（Builder） → 补充三
- 关联常量 / 关联函数 → 5.3
- Builder 模式 → 补充三
- getter / setter / `xxx_mut` → 补充三
- newtype / 孤儿规则 → 补充二
- 单元结构体 / 元组结构体 → 5.1
- 字段初始化简写 → 5.1
- 字段私有 / `pub` → 补充三
- 自动引用与解引用 → `->` 运算符去哪了

## 扩展阅读

- 官方：[Structs](https://doc.rust-lang.org/book/ch05-00-structs.html)、[Rust Reference: Structs](https://doc.rust-lang.org/reference/items/structs.html)、[Type layout](https://doc.rust-lang.org/reference/type-layout.html)（`repr` 权威定义）
- 官方：[Rust API Guidelines（命名、trait 实现清单）](https://rust-lang.github.io/api-guidelines/)——C-GETTER、C-DEBUG、C-COMMON-TRAITS、C-BUILDER 都值得读
- 官方：[std::fmt](https://doc.rust-lang.org/std/fmt/index.html)（格式化宏与 `Formatter` 的完整语法）
- 社区：[Rust Design Patterns — Builder](https://rust-unofficial.github.io/patterns/patterns/creational/builder.html)、[Newtype](https://rust-unofficial.github.io/patterns/patterns/behavioural/newtype.html)
- crates：[`bon`](https://crates.io/crates/bon) / [`typed-builder`](https://crates.io/crates/typed-builder) / [`derive_builder`](https://crates.io/crates/derive_builder)（Builder 生成）、[`derive_more`](https://crates.io/crates/derive_more)（newtype 常用 derive）、[`ordered-float`](https://crates.io/crates/ordered-float)（浮点当 key）、[`cargo-expand`](https://crates.io/crates/cargo-expand)（查看 derive 展开）
