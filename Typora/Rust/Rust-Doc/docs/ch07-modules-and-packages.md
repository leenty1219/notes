# 第 7 章 包、crate 与模块（Managing Growing Projects with Packages, Crates, and Modules）

> 对应官方：[Managing Growing Projects with Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)（7.1 [Packages and Crates](https://doc.rust-lang.org/book/ch07-01-packages-and-crates.html)、7.2 [Defining Modules to Control Scope and Privacy](https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html)、7.3 [Paths for Referring to an Item in the Module Tree](https://doc.rust-lang.org/book/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html)、7.4 [Bringing Paths into Scope with the `use` Keyword](https://doc.rust-lang.org/book/ch07-04-bringing-paths-into-scope-with-the-use-keyword.html)、7.5 [Separating Modules into Different Files](https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html)）
>
> 配套演示（在仓库根目录运行）：
> - `cargo run -p lab --bin c07_packages_and_crates`：包、crate 与 Cargo 注入的编译期元信息（7.1）
> - `cargo run -p lab --bin c07_paths_and_use`：单文件内联模块：路径、私有性、`use`、`pub use`（7.2 至 7.4）
> - `cargo run -p lab --bin c07_modules`：目录型多文件模块树（7.5，`cargo test -p lab --bin c07_modules` 另有单元测试）
>
> 难度：入门｜阅读时间：约 60 分钟

项目变大以后，代码需要分层组织：哪些代码属于同一个编译单元，哪些名字对外可见，别人该用什么路径找到它。Rust 用四个概念回答这些问题：**包（package）**、**crate**、**模块（module）**、**路径（path）**。`use` 和可见性修饰符（`pub` 等）负责把它们连起来。

## 本章你会学到

- 包（package）、crate、目标（target）的区别，`src/main.rs`、`src/lib.rs`、`src/bin/` 各是什么
- `mod` 定义模块树，子模块与父模块之间的私有性规则
- `pub`、`pub(crate)`、`pub(super)`、`pub(in path)`，以及结构体字段与枚举变体的可见性
- 绝对路径（`crate::`）与相对路径（`self::`、`super::`）
- `use` 引入名字、`as` 改名、嵌套路径、glob（`*`）、`pub use` 重导出
- 把模块拆到多个文件：`mod foo;` 去哪里找文件，2018 风格与 `mod.rs` 风格

---

## 7.1 包与 crate（Packages and Crates）

- **crate（箱）**：编译器一次处理的最小单位。它有一个 **crate 根**（crate root），编译器从根文件开始读，整棵模块树都从这里长出来。
  - **binary crate**：可执行程序，根文件有 `fn main`，默认是 `src/main.rs`。
  - **library crate**：库，根文件是 `src/lib.rs`，没有 `main`，供别的 crate 引用。
- **包（package）**：由 `Cargo.toml` 定义的一组 crate。规则：
  - 一个包**最多一个 library crate**。
  - 可以有**任意多个 binary crate**：`src/main.rs` 是默认的一个，`src/bin/*.rs` 里每个文件都是一个额外的 binary crate。
  - 包里至少要有一个 crate（库或二进制）。

```text
my_app/
├── Cargo.toml          ← 包的定义
├── src/
│   ├── main.rs         ← binary crate 的根（默认）
│   ├── lib.rs          ← library crate 的根（可选，同名包的库）
│   └── bin/
│       ├── tool_a.rs   ← 额外的 binary crate
│       └── tool_b.rs   ← 又一个 binary crate
```

创建的命令：

```text
cargo new my_app          # 默认生成 src/main.rs（binary）
cargo new --lib my_lib    # 生成 src/lib.rs（library）
```

**本仓库的情况**：`lab/` 是一个包，它的 `Cargo.toml` 里没有显式列出 `[[bin]]`，`lab/src/bin/` 下的每个 `.rs` 文件（以及带 `main.rs` 的目录，如 `c07_modules/`）都是一个独立的 binary crate。所以运行时要指定目标：`cargo run -p lab --bin c07_packages_and_crates`。`-p lab` 选包，`--bin` 选 crate。

`c07_packages_and_crates` 把 Cargo 注入的元信息打印出来，可以对照：

```rust,ignore
// 这些 env! 由 Cargo 在编译期注入，不是运行时读取的环境变量
println!("包名 {}", env!("CARGO_PKG_NAME"));           // lab
println!("crate 名 {}", env!("CARGO_CRATE_NAME"));     // c07_packages_and_crates
println!("module_path!() = {}", module_path!());       // c07_packages_and_crates（crate 根）
```

> 💡 小知识：`crate` 这个词有两个意思。作为**名词**，它是编译单元（一个 `.rlib` 或可执行文件）；作为**关键字**，`crate::` 指当前 crate 的根模块。下面 7.3 节讲的路径就用后一种含义。

> 🧠 对比：
> - **Swift**：Swift Package Manager 的 package 与 Rust package 概念接近；Swift 的 module（模块）大致对应 Rust 的 crate，而 Swift 里文件与 module 的关系不同：同一 module 内的文件互相可见，不需要 `import`。Rust 里同一 crate 的不同文件之间**不会自动可见**，必须用 `mod` 声明并用路径或 `use` 引用。
> - **Go**：`package` 对应 Rust 的模块，`go.mod` 的 module 大致对应 Rust 的包。Go 用首字母大小写决定可见性，Rust 用 `pub` 关键字。
> - **Python**：一个目录加 `__init__.py` 是 package，文件是 module；Rust 的模块树必须显式用 `mod` 声明，不是靠文件系统自动发现（7.5 节会讲清楚，但文件本身仍要被 `mod` 声明过才会编译）。

> 🔍 想不起名字时：「编译单元」→ crate；「`Cargo.toml` 管的那一组」→ package；「`src/bin/*.rs`」→ 额外的 binary crate；「模块树的根」→ crate 根（`main.rs` 或 `lib.rs`）。

---

## 7.2 用模块控制作用域与私有性（Defining Modules to Control Scope and Privacy）

用 `mod` 关键字定义模块。模块可以嵌套，形成一棵**模块树**，根是 crate 根：

```rust
mod front_of_house {
    mod hosting {
        fn add_to_waitlist() {}
    }

    mod serving {
        fn take_order() {}
    }
}

fn main() {}
```

对应的树：

```text
crate
└── front_of_house
    ├── hosting
    │   └── add_to_waitlist
    └── serving
        └── take_order
```

模块的两个作用：一是**分组**，把相关的函数、结构体、枚举放在一起；二是**控制私有性**：模块里的东西默认对外不可见。

### 私有性规则

- 所有项（函数、结构体、枚举、模块、常量……）**默认私有**。私有项只在它所在的模块内及其**子孙模块**中可见。
- 子模块可以访问祖先模块里的私有项。
- 父模块**不能**访问子模块里的私有项。
- 加上 `pub` 后才对外可见。要访问别的模块里的项，路径上的每个模块都要能被访问（也就是每一级都得是 `pub`，或者处于可见范围内）。

下面这个例子会报 E0603，因为 `plant` 是私有函数：

```rust,compile_fail,E0603
mod garden {
    fn plant() {}
}

fn main() {
    garden::plant();
}
```

```text
error[E0603]: function `plant` is private
 --> ch07_e0603.rs:6:13
  |
6 |     garden::plant();
  |             ^^^^^ private function
  |
note: the function `plant` is defined here
 --> ch07_e0603.rs:2:5
  |
2 |     fn plant() {}
  |     ^^^^^^^^^^
```

加上 `pub` 就能访问：

```rust
mod garden {
    pub fn plant() -> &'static str {
        "玫瑰"
    }
}

fn main() {
    assert_eq!(garden::plant(), "玫瑰");
}
```

### `pub(crate)`、`pub(super)`、`pub(in path)`

`pub` 有几种更细的形式，用来限定可见范围：

| 写法 | 可见范围 |
|---|---|
| `pub` | 任何能走到这个路径的地方 |
| `pub(crate)` | 整个 crate 内部，外部 crate 不可见 |
| `pub(super)` | 父模块及其所有子孙 |
| `pub(in crate::a::b)` | 指定的祖先模块及其子孙（路径必须是当前模块的祖先） |
| （无）| 只在当前模块及其子孙可见 |

`c07_modules` 的 `restaurant/front_of_house/hosting.rs` 里就有三种写法的实例：

```rust
mod restaurant {
    pub mod front_of_house {
        pub mod hosting {
            pub fn add_to_waitlist() {}

            // 只对 front_of_house 及其子孙可见
            pub(super) fn reserve_capacity() {}

            // 只对 restaurant 这一棵子树可见
            pub(in crate::restaurant) fn audit_log(_msg: &str) {}
        }

        pub mod serving {
            pub fn take_order() {
                // 兄弟模块 serving 可以调用 pub(super) 的函数
                super::hosting::reserve_capacity();
            }
        }
    }

    pub fn eat_at_restaurant() {
        front_of_house::hosting::add_to_waitlist();
        front_of_house::hosting::audit_log("用餐开始"); // restaurant 在 pub(in crate::restaurant) 范围内
    }
}

fn main() {
    restaurant::eat_at_restaurant();
    restaurant::front_of_house::serving::take_order();
}
```

`pub(crate)` 在 `c07_modules` 里没有单独示例，但它是库内部常用的写法：同一个 crate 里的任何模块都能用，外部使用者看不到。

### 结构体字段私有，枚举变体公开

结构体本身 `pub` 之后，字段**仍然默认私有**，要逐个字段加 `pub`。这样模块作者可以保证字段之间的不变式（invariant）。

```rust,compile_fail,E0616
mod shop {
    pub struct Cart {
        items: u32,
    }

    impl Cart {
        pub fn new() -> Cart {
            Cart { items: 0 }
        }
    }
}

fn main() {
    let cart = shop::Cart::new();
    println!("{}", cart.items);
}
```

```text
error[E0616]: field `items` of struct `Cart` is private
  --> ch07_e0616.rs:15:25
   |
15 |     println!("{}", cart.items);
   |                         ^^^^^ private field
```

枚举则不同：`pub enum` 的所有变体和它们的字段**自动公开**，不需要也不能单独写 `pub`。这一点在 `c07_modules` 的 `Appetizer` 上体现：`pub enum Appetizer { Soup, Salad }` 之后，外面可以直接写 `Appetizer::Soup`。

> ⚠️ 坑：「`pub` 的结构体有私有字段」意味着外部不能用字面量 `Cart { items: 0 }` 构造它，只能通过 `pub fn new()` 之类的构造函数。这是 newtype 与 builder 模式的基础，见第 5 章。

> 🧠 对比：
> - **C++ / Java / Swift**：类型的 `private`、`internal`、`fileprivate` 是按类或文件划分的。Rust 的可见性是按**模块**划分，并且模块可以嵌套。
> - **Python**：没有真正的私有，约定用 `_` 前缀。Rust 是编译器强制的。

> 🔍 想不起名字时：「只对外部不可见」→ 私有；「对整个 crate 可见」→ `pub(crate)`；「只对父模块可见」→ `pub(super)`；「结构体字段公开」→ 字段加 `pub`。

---

## 7.3 路径引用模块树中的项（Paths for Referring to an Item in the Module Tree）

要使用模块树里的一个项，需要写它的**路径**。路径有两种：

- **绝对路径**：从 crate 根开始。以 `crate` 开头（当前 crate），或以外部 crate 的名字开头（如 `std::`）。
- **相对路径**：从当前模块开始。以 `self`（当前模块）、`super`（父模块）或当前模块里的名字开头。

路径中间用 `::` 分隔，类似文件系统里的 `/`，但 `::` 是**模块**的分隔，不是**文件**的分隔。

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

pub fn eat_at_restaurant() {
    // 绝对路径：从 crate 根出发
    crate::front_of_house::hosting::add_to_waitlist();

    // 相对路径：从当前模块（crate 根）出发，front_of_house 就在根里
    front_of_house::hosting::add_to_waitlist();
}

fn main() {
    eat_at_restaurant();
}
```

`super::` 回到父模块，适合在兄弟模块或子模块里访问父模块的项：

```rust
mod back_of_house {
    pub fn fix_incorrect_order() {
        cook_order();
        super::deliver_order(); // 父模块（crate 根）里的 deliver_order
    }

    fn cook_order() {}
}

fn deliver_order() {}

fn main() {
    back_of_house::fix_incorrect_order();
}
```

路径中的第一段必须能找到。下面没有 `foo` 这个模块或 crate：

```rust,compile_fail,E0433
fn main() {
    let x = foo::bar();
}
```

```text
error[E0433]: cannot find module or crate `foo` in this scope
 --> ch07_e0433.rs:2:13
  |
2 |     let x = foo::bar();
  |             ^^^ use of unresolved module or unlinked crate `foo`
  |
  = help: you might be missing a crate named `foo`
```

> 💡 小知识：绝对路径 vs 相对路径怎么选？模块在树里移动时，**绝对路径**（`crate::...`）不用改，**相对路径**（`super::`、`self::`）跟着移动。一般在同一子树内部的调用用相对路径，跨子树用 `crate::` 更稳定。`c07_modules` 的 `restaurant.rs` 两种都用了。

> ⚠️ 坑：路径是相对于**模块**的，不是相对于**文件**或**工作目录**的。`hosting::add_to_waitlist()` 写在 crate 根里，指的是 crate 根下的 `hosting`，不是「当前文件夹下的 hosting 文件」。

> 🧠 对比：
> - **文件系统**：`./`、`../`、`/` 分别对应 Rust 的 `self::`、`super::`、`crate::`。
> - **Python**：`from . import x` 和 `from .. import x` 是相对导入，同样是从当前包出发。

---

## 7.4 用 `use` 把路径引入作用域（Bringing Paths into Scope with `use`）

每次都写完整路径很啰嗦。`use` 在当前作用域里给一个路径创建一个**名字**，之后直接用名字即可：

```rust
use std::collections::HashMap;

fn main() {
    let mut m: HashMap<&str, i32> = HashMap::new();
    m.insert("a", 1);
    assert_eq!(m["a"], 1);
}
```

`use` 的作用域与它所在的位置一致：写在模块顶部，整个模块可用；写在函数体或块里，只在那个块里有效。

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

fn main() {
    {
        use crate::front_of_house::hosting;
        hosting::add_to_waitlist(); // 只在这个块里能用
    }
    // hosting::add_to_waitlist(); // 出了块，hosting 就不可见了
}
```

### 惯用写法：函数引入父模块，类型引入自身

`use` 一个函数时，通常引入它的**父模块**，调用时写 `模块::函数`，读者一眼看出函数来自哪里。`use` 一个结构体、枚举、trait 时，通常直接引入它本身。

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

use front_of_house::hosting; // 函数：引入父模块

fn main() {
    hosting::add_to_waitlist(); // 读起来是 hosting 的函数
}
```

```rust
use std::collections::HashMap; // 类型：引入类型本身

fn main() {
    let _m: HashMap<i32, i32> = HashMap::new();
}
```

这是社区惯例，不是编译器要求。两种写法都能编译。

### `as` 改名与重名冲突

两个同名的项不能在同一作用域里同时引入，否则报 E0252。用 `as` 改名可以解决：

```rust
use std::fmt::Result as FmtResult;
use std::io::Result as IoResult;

fn fmt_dummy() -> FmtResult {
    Ok(())
}

fn print_dummy() -> IoResult<()> {
    Ok(())
}

fn main() {
    assert!(fmt_dummy().is_ok());
    assert!(print_dummy().is_ok());
}
```

如果不想改名，也可以引入父模块：`use std::fmt;` 之后写 `fmt::Result` 和 `io::Result`。

下面是没有改名的重名冲突：

```rust,compile_fail,E0252
mod a {
    pub fn f() {}
}

mod b {
    pub fn f() {}
}

use a::f;
use b::f;

fn main() {}
```

```text
error[E0252]: the name `f` is defined multiple times
  --> ch07_e0252.rs:10:5
   |
 9 | use a::f;
   |     ---- previous import of the value `f` here
10 | use b::f;
   |     ^^^^ `f` reimported here
   |
   = note: `f` must be defined only once in the value namespace of this module
help: you can use `as` to change the binding name of the import
   |
10 | use b::f as other_f;
   |          ++++++++++
```

### 嵌套路径、glob 与 `as _`

同一前缀的多个 `use` 可以合并：

```rust
use std::{cmp::Ordering, io::{self, Write}};
// 等价于:
// use std::cmp::Ordering;
// use std::io;
// use std::io::Write;
```

`self` 在大括号里表示前缀本身（这里是 `std::io`）。

**glob**（`*`）引入路径下所有公开的项。常用于测试模块里的 `use super::*;`，或者 prelude 这类「一次引入一批」的模块。普通代码里用 glob 会让「这个名字从哪来」变得不清楚，应尽量少用。

```rust
mod shapes {
    pub struct Circle;
    pub struct Square;
}

use shapes::*; // 引入 Circle 和 Square

fn main() {
    let _c = Circle;
    let _s = Square;
}
```

`use Trait as _;` 只引入 trait 的方法，不引入名字，避免和别的名字冲突。比如 `io::Write` 和 `fmt::Write` 同时需要方法时，可以各自写 `as _`：

```rust
use std::fmt::Write as _; // 只让 String 上的 write_fmt 等方法可用，不占用名字 Write

fn main() {
    let mut s = String::new();
    write!(s, "{}-{}", 1, 2).unwrap();
    assert_eq!(s, "1-2");
}
```

### `pub use`：重导出

`pub use` 把一个名字「接到」当前模块的公共接口上。内部的目录结构可以改，外部使用的路径保持稳定：

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

// 对外暴露为 crate::api::join_waitlist，内部实际位置可以随便改
pub mod api {
    pub use crate::front_of_house::hosting::add_to_waitlist as join_waitlist;
}

fn main() {
    api::join_waitlist();
}
```

`c07_modules` 的 `api.rs` 就是这种写法：它把 `restaurant::front_of_house::hosting::add_to_waitlist` 重导出为 `api::join_waitlist`。`c07_paths_and_use` 里的 `dining` 模块也是这样的例子。

> 🛠️ 社区实践：库的公共 API 通常集中在一个「门面」模块（或 `lib.rs` 里）用 `pub use` 重导出，而不是让用户去挖内部路径。标准库的 `std::prelude` 也是一组 `pub use`。

### 使用外部 crate

使用第三方 crate 需要先在 `Cargo.toml` 的 `[dependencies]` 里声明，然后像 `std` 一样写路径。例如声明了 `rand` 之后：

```rust,ignore
use rand::Rng;

fn main() {
    let n: u32 = rand::thread_rng().gen_range(1..=6);
    println!("{n}");
}
```

本仓库的 `lab` 只用标准库，所以 demo 里没有外部依赖。`c07_paths_and_use` 只用 `std`。

> 🧠 对比：
> - **Swift**：`import Foundation` 引入整个 module；Rust 的 `use` 精确到具体的项。
> - **Python**：`from x import y` 与 `from x import *`（glob）；`import x as z` 对应 `as`。
> - **TypeScript**：`export { a as b }` 与 `export *` 分别对应 `as` 和 glob 的重导出。

---

## 7.5 把模块拆分到不同文件（Separating Modules into Different Files）

模块可以写在同一个文件里，也可以拆到多个文件。规则是：**`mod foo;`（分号结尾，没有花括号）告诉编译器去找 `foo` 的内容**。

编译器按这个顺序查找：

1. `foo.rs`（与当前模块的文件同目录）
2. `foo/mod.rs`（旧风格）

子模块的文件位置取决于**父模块的位置**：

- 如果父模块是 crate 根（`main.rs` 或 `lib.rs`）里的 `mod foo;`，就找 `foo.rs` 或 `foo/mod.rs`。
- 如果父模块是 `foo.rs`，它里面的 `mod bar;` 就找 `foo/bar.rs` 或 `foo/bar/mod.rs`。

2018 edition 及之后，推荐 **`foo.rs` + `foo/` 目录**，不用 `mod.rs`。`mod.rs` 仍然有效，但编辑器里会出现一堆同名的 `mod.rs` 标签页。

`c07_modules` 把这些规则都用上了，结构如下（来自它的 `main.rs` 文档注释）：

```text
crate (main.rs)
├── mod restaurant          ← restaurant.rs            （2018 风格：同名 .rs + 同名目录）
│   ├── mod front_of_house  ← restaurant/front_of_house.rs
│   │   ├── mod hosting     ← restaurant/front_of_house/hosting.rs
│   │   └── mod serving     ← restaurant/front_of_house/serving.rs
│   └── mod back_of_house   ← restaurant/back_of_house/mod.rs （旧风格 mod.rs，对比用）
│       └── mod kitchen     ← restaurant/back_of_house/kitchen.rs
├── mod api                 ← api.rs         （门面：pub use 重导出）
├── mod prelude             ← prelude.rs     （自建 prelude：一次 glob 引入常用项）
└── mod report              ← report.rs      （演示 use 的各种写法）
```

`main.rs` 里只有四行 `mod` 声明。整棵树的其它部分都是由这些声明一层层找到的。`mod` 声明只需要做一次，其它文件想用某个模块，写路径或 `use` 就行，不需要重复 `mod`。

如果找不到文件，报 E0583：

```rust,compile_fail,E0583
mod missing;

fn main() {}
```

```text
error[E0583]: file not found for module `missing`
 --> ch07_e0583.rs:1:1
  |
1 | mod missing;
  | ^^^^^^^^^^^^
  |
  = help: to create the module `missing`, create file "missing.rs" or "missing/mod.rs"
  = note: if there is a `mod missing` elsewhere in the crate already, import it with `use crate::...` instead
```

> ⚠️ 坑：`restaurant.rs` 和 `restaurant/back_of_house/mod.rs` 可以并存，但同一个模块的 `foo.rs` 和 `foo/mod.rs` **不能同时存在**，会报 E0761。[未验证]：这一项没有实际编译过，来自 `c07_modules` 的「试着改改」第 3 条。

> 💡 小知识：`mod foo;` 不是 C 的 `#include`。它不会把文件内容粘贴进来，只是告诉编译器「`foo` 模块的内容在这个文件里」。每个文件只由一处 `mod` 声明加载，其它地方通过路径或 `use` 引用即可。

> 🧠 对比：
> - **C/C++**：`#include` 是文本替换，头文件可以被重复包含；Rust 的 `mod` 是编译器的模块声明，没有文本替换。
> - **Swift**：同一 module 内的文件互相可见，不需要 `import` 或 `mod`。
> - **Python**：`import` 按包的文件结构加载，目录结构就是模块结构；Rust 需要 `mod` 显式声明，文件存在但没有 `mod` 声明就不会被编译。

> 🛠️ 社区实践：项目变大到模块边界需要编译隔离、独立发布或独立测试时，才考虑把模块拆成**独立的 crate**（Cargo workspace 的成员）。在一个 crate 里拆模块是默认选择；拆 crate 会增加依赖声明与版本管理的成本。本仓库的 `lab` 就是把很多独立 demo 放在一个包的不同 binary crate 里。

> 🔍 想不起名字时：「`mod foo;`」→ 模块声明，指向 `foo.rs` 或 `foo/mod.rs`；「`mod.rs`」→ 旧版目录模块入口；「门面模块」→ 用 `pub use` 重导出的模块（`api.rs`）。

---

## 速查表

| 想做什么 | 写法 | 见哪一节 |
|---|---|---|
| 新建可执行程序 | `cargo new name` | 7.1 |
| 新建库 | `cargo new --lib name` | 7.1 |
| 额外的可执行目标 | 放在 `src/bin/xxx.rs` | 7.1 |
| 定义模块 | `mod name { .. }` | 7.2 |
| 从另一个文件加载模块 | `mod name;` + `name.rs` 或 `name/mod.rs` | 7.5 |
| 对外公开 | `pub fn` / `pub struct` / `pub enum` / `pub mod` | 7.2 |
| 公开给整个 crate | `pub(crate)` | 7.2 |
| 公开给父模块及其子孙 | `pub(super)` | 7.2 |
| 公开给指定祖先模块 | `pub(in crate::a)` | 7.2 |
| 结构体字段公开 | 字段前加 `pub` | 7.2 |
| 从 crate 根出发的路径 | `crate::a::b` | 7.3 |
| 从当前模块出发的路径 | `self::a` / `a::b` | 7.3 |
| 回到父模块 | `super::a` | 7.3 |
| 引入名字 | `use a::b::C;` | 7.4 |
| 引入父模块（调用函数时） | `use a::b;`，然后 `b::f()` | 7.4 |
| 改名 | `use a::B as C;` | 7.4 |
| 合并同一前缀 | `use a::{b, c::{self, D}};` | 7.4 |
| 引入全部公开项 | `use a::*;`（谨慎） | 7.4 |
| 只引入 trait 方法 | `use a::Trait as _;` | 7.4 |
| 重导出 | `pub use a::b;` | 7.4 |

## 常见编译错误

| 错误码 | 含义 | 常见写法 | 修法 |
|---|---|---|---|
| E0603 | 路径上的项是私有的 | `garden::plant()`，`plant` 没有 `pub` | 加 `pub`，或改用公开的入口 |
| E0616 | 结构体字段是私有的 | `cart.items` | 字段加 `pub`，或提供方法读取 |
| E0433 | 路径的第一段找不到 | `foo::bar()` | 检查模块名，或 `use` 引入，或加 `crate::` |
| E0583 | `mod foo;` 找不到文件 | 没有 `foo.rs` 或 `foo/mod.rs` | 创建文件，或检查路径 |
| E0252 | 同一作用域里两个 `use` 的名字重复 | `use a::f; use b::f;` | 用 `as` 改名，或引入父模块 |
| E0451 [未验证] | 结构体字面量里用了私有字段 | `Cart { items: 0 }` 在模块外 | 提供构造函数 |

## 动手实验

1. `cargo run -p lab --bin c07_paths_and_use`：按文件内的「试着改改」做实验。取消注释 `front_of_house::hosting::private_fn();` 看 E0603；删掉 `customer` 模块里的 `use` 看 E0433。
2. `cargo run -p lab --bin c07_modules`：按文件头部「试着改改」做实验：
   - 在 `main` 里直接调用 `restaurant::front_of_house::hosting::reserve_capacity()`，看 E0603（`pub(super)`）。
   - 把 `restaurant.rs` 里的 `pub mod front_of_house;` 改成 `mod front_of_house;`，看模块私有的错误。
   - 同时创建 `restaurant/back_of_house.rs` 和已有的 `restaurant/back_of_house/mod.rs`，看 E0761。
   - 把 `kitchen.rs` 里的 `use crate::...` 改成 `use restaurant::...`，看 E0432。
3. `cargo run -p lab --bin c07_packages_and_crates`：在文件里加一个 `mod inner { pub fn who() -> &'static str { module_path!() } }`，观察输出的模块路径带上了 crate 名。
4. **自己写**：在 `lab/src/bin/` 下新建一个文件，用 `mod` 和 `pub(crate)` 设计一个三层的模块树（一个公开的门面函数，内部两个私有子模块），用 `pub use` 只暴露门面里的名字。

## 自测题

**1. 一个包里可以有几个 library crate？几个 binary crate？**

<details><summary>答案</summary>

最多一个 library crate（`src/lib.rs`），任意多个 binary crate（`src/main.rs` 和 `src/bin/*.rs`）。

</details>

**2. 为什么子模块能访问父模块里的私有项，而父模块不能访问子模块的私有项？**

<details><summary>答案</summary>

私有性规则是「私有项只在它所在的模块及其子孙中可见」。子模块在父模块的内部，所以它能看到父模块的东西。反过来，父模块在子模块的外部，子模块的私有项对它不可见。

</details>

**3. `pub(super)` 和 `pub(crate)` 有什么区别？**

<details><summary>答案</summary>

`pub(super)` 只对父模块及其子孙可见；`pub(crate)` 对整个 crate 可见，不论调用者在哪个模块。

</details>

**4. 为什么 `pub struct` 的字段默认私有，而 `pub enum` 的变体默认公开？**

<details><summary>答案</summary>

结构体的字段可能有不变式（比如「`items` 不能为负」），模块作者需要控制外部如何修改它。枚举的变体是类型本身的全部可能取值，公开变体才能让使用者构造和匹配它，所以变体跟随枚举的可见性。

</details>

**5. `use std::io::Result;` 和 `use std::io;` 有什么不同？**

<details><summary>答案</summary>

前者把 `io::Result` 直接引入为 `Result`，会遮蔽 prelude 里的 `Result`，之后写 `Result<T, E>` 的含义就变了；后者只引入模块 `io`，之后写 `io::Result`，名字清楚，不会遮蔽。惯用写法是引入模块，或者用 `as` 改名。

</details>

**6. 写 `mod foo;` 时编译器会去哪里找 `foo` 的代码？**

<details><summary>答案</summary>

按父模块的位置查找 `foo.rs`，或者 `foo/mod.rs`。如果父模块是 `bar.rs`（非 crate 根），则在 `bar/foo.rs` 或 `bar/foo/mod.rs` 里找。两者都不存在，报 E0583。

</details>

## 关键词索引

- `*`（glob） → 7.4 嵌套路径、glob 与 `as _`
- `as` → 7.4 `as` 改名与重名冲突
- `as _` → 7.4 嵌套路径、glob 与 `as _`
- `binary crate` / `library crate` → 7.1
- `crate`（关键字） → 7.3
- `crate root` / crate 根 → 7.1、7.2
- `mod` → 7.2
- `mod foo;` → 7.5
- `mod.rs` → 7.5
- `pub` → 7.2
- `pub(crate)` / `pub(super)` / `pub(in path)` → 7.2
- `pub use` / 重导出 → 7.4 `pub use`
- `self` → 7.3、7.4
- `src/bin/` → 7.1
- `super` → 7.3
- `use` → 7.4
- 包（package） / Cargo.toml → 7.1
- 私有性（privacy） → 7.2 私有性规则
- 模块树（module tree） → 7.2
- 门面模块（facade） → 7.4 pub use、7.5 社区实践
- 绝对路径 / 相对路径 → 7.3

## 扩展阅读

- 官方：[The Rust Book ch07](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)、[Rust Reference: Modules](https://doc.rust-lang.org/reference/items/modules.html)（`mod` 的权威定义与文件查找规则）、[Rust Reference: Use declarations](https://doc.rust-lang.org/reference/items/use-declarations.html)、[Visibility and privacy](https://doc.rust-lang.org/reference/visibility-and-privacy.html)
- 官方：[The Cargo Book: Package layout](https://doc.rust-lang.org/cargo/guide/project-layout.html)、[Cargo Targets](https://doc.rust-lang.org/cargo/reference/cargo-targets.html)（binary、library、`src/bin/` 的规则）
- 官方：[Rust 2018 edition: Path clarity](https://doc.rust-lang.org/edition-guide/rust-2018/module-system/path-clarity.html)（`crate::` 与 `use` 路径的变化）
- 社区：[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)（公共 API 与重导出的设计）
