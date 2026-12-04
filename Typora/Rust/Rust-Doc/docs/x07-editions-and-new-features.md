# x07 · Edition 与新特性：版本演进速查

> 对应官方：[The Edition Guide](https://doc.rust-lang.org/edition-guide/) ｜ 官方书附录 E、G：[Appendix E: Editions](https://doc.rust-lang.org/book/appendix-05-editions.html)、[Appendix G: How Rust is Made and "Nightly Rust"](https://doc.rust-lang.org/book/appendix-07-nightly-rust.html) ｜ [Rust 发布说明 RELEASES.md](https://github.com/rust-lang/rust/blob/master/RELEASES.md) ｜ [Rust 博客](https://blog.rust-lang.org/)
>
> 配套演示：
> - `cargo run -p lab --bin d05_overflow_and_sizes`（debug/release 行为差异，和 Edition 无关但常被混淆）
>
> 难度：进阶　阅读时间：约 60 分钟（当"查字典"用，不用一口气读完）

这一章回答三个问题：

1. **我在网上看到一个写法，是我用的版本支持吗？**（"since 1.xx"表）
2. **Edition 到底是什么？升级会不会炸？**（2015 / 2018 / 2021 / 2024）
3. **Rust 的新特性从哪来、怎么判断能不能用？**（RFC、feature gate、发布列车、MSRV）

> 版本说明：本机编译器是 `rustc 1.97.1`（Homebrew，没有 rustup），本章所有代码片段都用 `rustdoc --edition 2024 --test` 验证过。发布说明按 2026-11 读取的 `RELEASES.md` 整理；上游 master 已经出现 1.98 / 1.99，Homebrew 版本落后一点是常态，见 [Homebrew 注意事项](#toolchain-homebrew)。

## 本章你会学到

- Edition 是什么，为什么它不会让生态分裂
- 2015 → 2018 → 2021 → 2024 每一版改了什么，怎么用 `cargo fix --edition` 迁移
- 你"听过名字"的新特性（let-else、let chains、GAT、async closure、`use<>`……）各自从哪个版本开始能用
- 1.85 到 1.97 近期版本的重点特性清单
- 官方书附录 E（Editions）、G（Rust 是怎么做出来的 / Nightly）的实用提炼
- RFC、稳定化流程、`#![feature]`、MSRV、`rust-version`、`rust-toolchain.toml`

## 一、Edition 是什么

**Edition（版）是一份"语法/惯用法的打包升级"，每三年左右出一次**：2015、2018、2021、2024。

三条规则记住就够：

1. **每个 crate 自己选 edition**，写在 `Cargo.toml` 的 `edition = "2024"`。
2. **不同 edition 的 crate 可以互相依赖、互相调用**，编译到同一个二进制里。你的 2024 项目依赖一个 2015 的老 crate，完全没问题。
3. **Edition 只改"表面语法和少数边角语义"，不改标准库和 ABI**。所以 `Vec`、`Option` 在所有 edition 里是同一个类型。

> 🧠 对比：Swift 的 language mode（Swift 5 / 6）和它很像：同一个编译器，按模块选语言模式。区别是 Rust 的 edition 承诺极强：编译器永远继续支持所有旧 edition。Python 2→3 那种"分裂生态"在 Rust 里不会发生。

> 💡 小知识：新 edition 的特性**不是**都绑在 edition 上。大部分新功能（`let else`、GAT、`LazyLock`……）在所有 edition 里都能用，只要编译器版本够新。Edition 只负责那些"不得不破坏旧代码"的改动，比如新增关键字。

### 怎么看当前项目是哪个 edition

```text
$ grep edition Cargo.toml
edition = "2024"
```

本仓库工作区根 `Cargo.toml` 已设为 2024，所有成员 crate 继承它。单文件用 `rustc` 直接编译时默认是 **2015**，要显式写 `rustc --edition 2024 x.rs`（这是新手最常踩的坑，见下面「常见编译错误」）。

### 迁移流程：`cargo fix --edition`

官方推荐四步（Appendix E 的核心）：

```text
cargo fix --edition        # 1. 自动把代码改成"兼容新 edition 的老写法"
# 2. 手改 Cargo.toml：edition = "2024"
cargo build                # 3. 编译
cargo test                 # 4. 跑测试；再 cargo fmt / cargo clippy
```

要点：

- 第 1 步要在**版本控制干净**时做，它会直接改你的文件（加 `--allow-dirty` 才能在脏工作区跑）。
- 第 1 步之后代码仍然是**旧 edition**，只是写法变成"两个 edition 都合法"的交集。第 2 步才真正切换。
- 工作区里每个 crate 单独迁移，可以一个一个来，不必一次全改。
- `cargo fix --edition` 迁不了的地方会留下 warning，按提示手改。

## 二、四个 Edition 各改了什么

### Rust 2015（1.0，2015-05）

起点。没有 `async`，`dyn` 可省略（`Box<Trait>`），模块路径需要 `extern crate foo;`，`try!` 宏用来处理错误。你现在几乎只会在老 crate 里碰到它。

### Rust 2018（1.31，2018-12）：路径与 async 基础

| 变化 | 说明 |
|---|---|
| 路径清晰化 | `use crate::foo::bar;`，不再需要 `extern crate`；外部 crate 名直接当路径起点 |
| `async` / `await` / `dyn` / `try` 成为关键字 | 为 async 铺路 |
| NLL（Non-Lexical Lifetimes） | 借用只活到"最后一次使用"，不再到作用域末尾 |
| `dyn Trait` | 裸写 `Box<Trait>` 变成警告 |
| 匿名 trait 参数被移除 | `fn f(u8);` 不再合法 |
| `?` 作为宏重复操作符 | `$(...)?` |

> 💡 小知识：NLL 严格说是编译器改进，2018 版先启用，2021 年起所有 edition 都有。

### Rust 2021（1.56，2021-10）：小而稳的一版

| 变化 | 说明 |
|---|---|
| **闭包按字段捕获**（disjoint captures） | `|| println!("{}", s.a)` 只借用 `s.a`，不会把整个 `s` 锁住 |
| `array.into_iter()` 按值迭代 | 2018 里 `[1,2,3].into_iter()` 实际迭代 `&i32`；2021 起是 `i32` |
| `panic!("{}")` 统一成格式化字符串 | 2018 里 `panic!("{}")` 会把 `{}` 原样打印 |
| 宏的 `$x:pat` 支持 `A | B` | 或模式 |
| prelude 增加 `TryFrom` / `TryInto` / `FromIterator` | 不用再手动 `use` |
| 预留语法前缀 | 为 `k#ident`、`f"..."` 之类留位置 |
| Cargo `resolver = "2"` 默认 | 特性（features）解析不再跨 dev/build/target 合并 |
| 裸 trait 对象、`...` 范围模式变错误 | |

用代码感受"按字段捕获"：

```rust
struct Config {
    name: String,
    retries: u32,
}

fn main() {
    let mut cfg = Config { name: "svc".to_string(), retries: 3 };

    // 闭包只捕获 cfg.name（不可变借用）
    let print_name = || println!("name = {}", cfg.name);

    // 同时修改 cfg.retries：2018 会报借用冲突，2021 起 OK，因为两者是不同字段
    cfg.retries += 1;

    print_name();
    println!("retries = {}", cfg.retries);
}
```

### Rust 2024（1.85，2025-02）：当前最新

2024 是比 2021 大得多的一版，改的多半是"让容易写错的地方更安全"。逐项列：

| 变化 | 一句话 |
|---|---|
| **RPIT 生命周期捕获规则** | `-> impl Trait` 默认捕获作用域内**所有**泛型参数与生命周期 |
| **`if let` 临时值作用域** | `if let` 里的临时值在 `else` 之前就被释放 |
| **块尾表达式临时值作用域** | 块末尾表达式的临时值先于块内局部变量被释放 |
| `gen` 成为保留关键字 | 为将来的 generator 块预留，旧代码用 `r#gen` |
| **`unsafe extern` 块** | `extern "C" {}` 必须写成 `unsafe extern "C" {}`，里面的条目可标 `safe` / `unsafe` |
| **unsafe 属性** | `#[no_mangle]` → `#[unsafe(no_mangle)]` |
| `unsafe_op_in_unsafe_fn` 默认 warn | `unsafe fn` 里调用不安全操作也要写 `unsafe {}` |
| `static mut` 引用被禁止 | `&STATIC_MUT` 默认 deny，改用 `&raw const` / `&raw mut` |
| **let chains** | `if let ... && cond && let ...`（1.88 起在 2024 中可用） |
| Never type 回退变化 | `!` 的类型回退从 `()` 改为 `!`，让 `deny` 级别 lint 提醒隐患 |
| `Box<[T]>` 的 `into_iter()` 按值 | 与数组同样的修正 |
| prelude 增加 `Future` / `IntoFuture` | async 代码少写两个 `use` |
| `std::env::set_var` / `remove_var` 变 `unsafe` | 多线程下修改环境变量本来就不安全 |
| 宏片段 `expr` 现在包含 `const {}` 与 `_` | 旧行为叫 `expr_2021` |
| 宏里缺少片段说明符变硬错误 | `macro_rules! m { ($x) => {} }` 不再被容忍 |
| Cargo：`resolver = "3"`（识别 MSRV） | 依赖解析会优先选兼容 `rust-version` 的版本 |
| Cargo：`rust-version` 感知、`[lints]` 等整理 | |
| rustfmt 样式版本（style edition 2024） | 排序规则与换行细节略有变化 |

下面把几个最值得亲眼看的做成可验证的小例子。

#### 1. RPIT 捕获规则（返回 `impl Trait`）

**2021 及以前**：`-> impl Trait` 只捕获你**显式写出的**类型参数，生命周期要手动写 `+ 'a` 或 `+ '_`。**2024**：自动捕获全部，需要"不捕获"时写 `use<>`。

```rust
// 2024 下：自动捕获 'a，不用再写 `+ 'a` / `+ '_`
fn evens<'a>(v: &'a [u32]) -> impl Iterator<Item = u32> {
    v.iter().copied().filter(|n| n % 2 == 0)
}

// 返回值**不**借用 v（先收集成 Vec 再返回），就用 `use<>` 声明"什么都不捕获"，
// 这样调用者可以在拿到结果后继续修改 v
fn evens_owned<'a>(v: &'a [u32]) -> impl Iterator<Item = u32> + use<> {
    v.iter().copied().filter(|n| n % 2 == 0).collect::<Vec<_>>().into_iter()
}

fn main() {
    let mut data = vec![1, 2, 3, 4, 5, 6];
    let it = evens_owned(&data);
    data.push(7); // OK：it 没有借用 data
    println!("{:?} {:?}", it.collect::<Vec<_>>(), evens(&data).collect::<Vec<_>>());
    // 输出: [2, 4, 6] [2, 4, 6]
}
```

> ⚠️ 坑：如果你在 2024 下写 `+ use<>` 但函数体实际返回了借用，会得到 E0700：

```rust,compile_fail,E0700
fn only_item<'a>(x: &'a Vec<u32>) -> impl Iterator<Item = u32> + use<> {
    x.iter().copied()
}
fn main() {
    let _ = only_item;
}
```

```text
error[E0700]: hidden type for `impl Iterator<Item = u32>` captures lifetime that does not appear in bounds
 --> c.rs:2:74
  |
2 | fn only_item<'a>(x: &'a Vec<u32>) -> impl Iterator<Item = u32> + use<> { x.iter().copied() }
  |              --                      ---------------------------------   ^^^^^^^^^^^^^^^^^
  |              |                       |
  |              |                       opaque type defined here
  |              hidden type `Copied<std::slice::Iter<'a, u32>>` captures the lifetime `'a` as defined here
  |
help: add `'a` to the `use<...>` bound to explicitly capture it
```

在 2021 里，同样不带 `use<>` 的 `evens` 会报同一个错误（E0700），编译器会提示你加 `use<'a>`。

#### 2. `if let` 与块尾临时值的作用域

2024 里，`if let` 的 scrutinee（被匹配的表达式）产生的临时值（比如 `Mutex` 的 guard）**在进入 `else` 之前就释放**。这修复了一类经典死锁：

```rust
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(Some(1));
    // 2021 里：这个 guard 一直活到整个 if let ... else 结束，else 分支里再 lock 会死锁
    // 2024 里：else 分支开始前 guard 已释放
    if let Some(v) = *m.lock().unwrap() {
        println!("有值 {v}");
    } else {
        *m.lock().unwrap() = Some(42); // 2024 下安全
    }
    println!("{:?}", m.lock().unwrap());
    // 输出: 有值 1  然后 Some(1)
}
```

#### 3. `unsafe extern`、`unsafe` 属性、`static mut`

```rust
// 2024：extern 块必须 unsafe；声明时可以对"实际上安全"的函数标 safe
unsafe extern "C" {
    pub safe fn abs(x: i32) -> i32;
    pub unsafe fn strlen(s: *const std::ffi::c_char) -> usize;
}

// 2024：#[no_mangle] / #[export_name] / #[link_section] 要包在 unsafe(...) 里
#[unsafe(no_mangle)]
pub extern "C" fn my_exported() -> i32 {
    7
}

static mut COUNTER: u32 = 0;

fn main() {
    println!("{}", abs(-3)); // safe：直接调用
    let n = unsafe { strlen(c"hello".as_ptr()) }; // unsafe：要自己担保指针合法
    println!("{n}");

    // static mut：禁止创建引用 &COUNTER，改用 &raw / 直接读写
    unsafe {
        COUNTER += 1;
        let p = &raw const COUNTER;
        println!("{}", p.read());
    }
    println!("{}", my_exported());
    // 输出: 3  5  1  7
}
```

> ⚠️ 坑：2024 里把 `extern "C" { ... }` 写成老样子，错误信息很直白：

```rust,compile_fail
extern "C" {
    fn abs(x: i32) -> i32;
}
fn main() {}
```

```text
error: extern blocks must be unsafe
 --> e.rs:1:1
  |
1 | extern "C" { fn abs(x: i32) -> i32; }
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

`#[no_mangle]` 同理：

```text
error: unsafe attribute used without unsafe
 --> g.rs:1:3
  |
1 | #[no_mangle]
  |   ^^^^^^^^^ usage of unsafe attribute
  |
help: wrap the attribute in `unsafe(...)`
```

`static mut` 的引用：

```text
error: creating a shared reference to mutable static
 --> f.rs:2:38
  |
2 | fn main() { unsafe { N += 1; let r = &N; println!("{r}"); } }
  |                                      ^^ shared reference to mutable static
  |
  = note: `#[deny(static_mut_refs)]` (part of `#[deny(rust_2024_compatibility)]`) on by default
help: use `&raw const` instead to create a raw pointer
```

同样的代码在 2021 里只是 warning。

#### 4. `gen` 保留字

```rust
fn main() {
    let r#gen = 1; // 2024 里想用 gen 当标识符，必须写 r#gen
    println!("{}", r#gen);
    // 输出: 1
}
```

```text
error: expected identifier, found reserved keyword `gen`
 --> a.rs:1:17
  |
1 | fn main() { let gen = 1; println!("{gen}"); }
  |                 ^^^ expected identifier, found reserved keyword
  |
help: escape `gen` to use it as an identifier
  |
1 | fn main() { let r#gen = 1; println!("{gen}"); }
  |                 ++
```

> 💡 小知识：`rand 0.9` 把 `rng.gen()` 改名为 `rng.random()`，就是因为 `gen` 在 2024 里成了关键字。老文章里的 `rand::Rng::gen` 在 2024 里要写 `r#gen`。

#### 5. Let chains（1.88，仅 2024 edition）

```rust
fn main() {
    let x: Option<u32> = Some(3);
    let y: Result<&str, ()> = Ok("hi");
    // 以前要嵌套 if let，现在可以用 && 串起来，中间还能夹布尔表达式
    if let Some(a) = x
        && a > 2
        && let Ok(s) = y
    {
        println!("{a} {s}");
    }
    // 输出: 3 hi
}
```

在 2021 里会报：`error: let chains are only allowed in Rust 2024 or later`。

迁移：`cargo fix --edition` 会自动处理上面大部分变化（临时值作用域、RPIT、`unsafe extern`、属性等）；`static mut` 引用和 `gen` 之类需要你看一眼 diff。

## 三、"某特性从哪个版本开始能用"总表

这是整章的核心速查表。标注 `since 1.xx` 即该版本起 stable。**日期是该版本发布日**。

> 🔍 想不起名字时：先在这张表里搜关键词（`let else`、`async closure`、`LazyLock`、`trait upcasting`……），再去 [官方发布说明](https://github.com/rust-lang/rust/blob/master/RELEASES.md) 查详情。

### 语法与语言特性

| 特性 | Since | 日期 | 一句话 |
|---|---|---|---|
| `?` 运算符 | 1.13 | 2016-11 | `Result` / `Option` 提前返回 |
| NLL | 1.31 (2018 ed) / 1.36 (2015 ed) | 2018 / 2019 | 借用只活到最后一次使用 |
| `async` / `.await` | 1.39 | 2019-11 | 异步基础语法 |
| const generics（MVP） | 1.51 | 2021-03 | `[T; N]`，`struct Foo<const N: usize>` |
| or-patterns 嵌套 | 1.53 | 2021-06 | `Some(1 | 2)` |
| 格式化参数内联 | 1.58 | 2022-01 | `println!("{x}")` |
| const 泛型默认值 | 1.59 | 2022-02 | `struct A<const N: usize = 3>` |
| 解构赋值 | 1.59 | 2022-02 | `(a, b) = (b, a);` |
| `let else` | 1.65 | 2022-11 | `let Some(x) = opt else { return };` |
| **GAT**（泛型关联类型） | 1.65 | 2022-11 | `type Item<'a> where Self: 'a;` |
| `async fn` / `-> impl Trait` 在 trait 中 | 1.75 | 2023-12 | RPITIT / AFIT |
| inline const | 1.79 | 2024-06 | `const { ... }` 块 |
| `#[expect(lint)]` | 1.81 | 2024-09 | 比 `allow` 更严格：lint 没触发就告警 |
| `&raw const` / `&raw mut` | 1.82 | 2024-10 | 取原始指针，不经过引用 |
| `unsafe extern` / `safe fn` | 1.82（2024 ed 强制） | 2024-10 | |
| precise capturing `use<>` | 1.82 | 2024-10 | 控制 `impl Trait` 捕获了什么 |
| `use<>` 用于 trait 里的 RPITIT | 1.87 | 2025-05 | |
| **trait upcasting** | 1.86 | 2025-04 | `&dyn Sub` → `&dyn Super` |
| **async closures** `async \|\| {}` | 1.85 | 2025-02 | `AsyncFn` / `AsyncFnMut` / `AsyncFnOnce` |
| Rust 2024 edition | 1.85 | 2025-02 | |
| `#[diagnostic::do_not_recommend]` | 1.85 | 2025-02 | 库作者调整错误提示 |
| let chains | 1.88（仅 2024 ed） | 2025-06 | |
| `#[cfg(true)]` / `#[cfg(false)]` | 1.88 | 2025-06 | |
| naked functions | 1.88 | 2025-06 | |
| 显式推断 const 参数 `_` | 1.89 | 2025-08 | `foo::<_>()` 用在 const 参数位 |
| `#[repr(u128)]` / `#[repr(i128)]` | 1.89 | 2025-08 | |
| `if let` guard（match 臂里） | 1.95 | 2026-04 | `Some(x) if let Ok(y) = f(x) => ...` |
| `f32: From<{float}>` 推断收紧（future-compat warn） | 1.97 | 2026-07 | |

### 标准库（高频）

| API | Since | 一句话 |
|---|---|---|
| `std::iter::zip` | 1.59 | `zip(a, b)`，不用再 `a.into_iter().zip(b)` |
| `Option::is_some_and` / `Result::is_ok_and` | 1.70 | `opt.is_some_and(\|x\| x > 3)` |
| `OnceCell` / `OnceLock` | 1.70 | 一次性初始化（单线程 / 多线程） |
| `LazyCell` / `LazyLock` | 1.80 | 取代 `once_cell::Lazy` / `lazy_static!` |
| `core::error::Error` | 1.81 | `no_std` 里也能用 Error trait |
| `Option::is_none_or` | 1.82 | `opt.is_none_or(\|x\| x > 3)` |
| `std::iter::repeat_n` | 1.82 | 重复 n 次某个值 |
| `Vec::pop_if` | 1.86 | 条件弹出 |
| `slice::get_disjoint_mut` | 1.86 | 同时取多个不相交的 `&mut` |
| `LazyCell::get` / `LazyLock::get` | 1.94 | 不触发初始化地查看 |
| `Peekable::next_if_map` | 1.94 | |
| `assert_matches!` / `debug_assert_matches!` | 1.96 | 模式断言 |
| `cfg_select!` | 1.95 | 类似 `cfg-if` 的标准宏 |
| `Vec::push_mut` / `insert_mut` / `VecDeque::push_*_mut` | 1.95 | 插入后立刻拿到 `&mut T` |
| `core::range::{Range, RangeInclusive, ...}` | 1.95 / 1.96 | 新的、可 `Copy` 的范围类型 |
| `Atomic*::update` / `try_update` | 1.95 | |
| `From<T> for LazyLock<T, F>` / `LazyCell` | 1.96 | |
| 整数 `isolate_highest_one` / `bit_width` 等 | 1.97 | 位操作辅助 |

### 工具链与 Cargo

| 特性 | Since |
|---|---|
| Cargo `resolver = "2"` 随 2021 edition | 1.56 |
| `rust-version`（MSRV 字段） | 1.56 |
| workspace 依赖继承 `workspace.dependencies` | 1.64 |
| `cargo add` / `cargo remove` | 1.62 / 1.66 |
| sparse registry 协议默认 | 1.70 |
| `[lints]` 表 | 1.74 |
| MSRV 感知依赖解析（`resolver = "3"`，随 2024 edition） | 1.84 |
| `build.warnings` 配置（CI 里替代 `-Dwarnings`） | 1.97 |
| `-m` 作为 `--manifest-path` 缩写 | 1.97 |
| v0 符号混淆默认启用（调试器/性能分析器需要较新版本） | 1.97 |

## 四、近期版本逐个看（1.85 → 1.97）

只列和日常编程相关的。完整列表读 [RELEASES.md](https://github.com/rust-lang/rust/blob/master/RELEASES.md)。

### 1.85（2025-02）：2024 edition 发布

2024 edition 稳定、`async` 闭包稳定、`#[diagnostic::do_not_recommend]` 稳定。

```rust
fn main() {
    // async 闭包：返回值是 Future，并且可以借用闭包自己捕获的变量
    let name = String::from("ferris");
    let greet = async || format!("hello {name}");
    // 这里只演示"能创建"。真正执行需要异步运行时，见 ch17-async.md
    let _fut = greet();
}
```

### 1.86（2025-04）：trait upcasting、`get_disjoint_mut`

```rust
use std::fmt::Debug;

trait Animal: Debug {
    fn name(&self) -> String;
}
#[derive(Debug)]
struct Dog;
impl Animal for Dog {
    fn name(&self) -> String {
        "dog".into()
    }
}

fn main() {
    // trait upcasting：&dyn Animal 直接转 &dyn Debug（超 trait）
    let a: &dyn Animal = &Dog;
    let d: &dyn Debug = a;
    println!("{d:?} {}", a.name());

    // get_disjoint_mut：同时拿两个不相交的 &mut
    let mut v = vec![1, 2, 3, 4];
    if let Ok([x, y]) = v.get_disjoint_mut([0, 3]) {
        std::mem::swap(x, y);
    }
    // Vec::pop_if
    let last = v.pop_if(|x| *x > 0);
    println!("{v:?} {last:?}");
    // 输出: Dog dog  然后 [4, 2, 3] Some(1)
}
```

> 🧠 对比：upcasting 之前，想把 `Box<dyn Sub>` 当 `Box<dyn Super>` 用，要手写 `fn as_super(&self) -> &dyn Super` 这种"桥接"方法（Swift 里 protocol 向上转换一直可用）。

### 1.87（2025-05）：`asm_goto`，RPITIT 的 `use<>`

在 trait 里返回 `impl Trait` 时也可以写 `use<>` 精确控制捕获。

### 1.88（2025-06）：let chains（2024 ed）、naked functions、`cfg(true)`

见上面例子。`#[cfg(true)]` / `#[cfg(false)]` 的主要用途是给宏生成代码留开关。

### 1.89（2025-08）：显式推断 const 参数、`mismatched_lifetime_syntaxes` lint

```rust
fn make<const N: usize>() -> [u8; N] {
    [7; N]
}

fn main() {
    // 1.89 起：const 参数位置可以写 `_`，让编译器根据别处推断
    let a: [u8; 3] = make::<_>();
    println!("{a:?}");
    // 输出: [7, 7, 7]
}
```

新 lint `mismatched_lifetime_syntaxes`（warn）：参数里写了显式 `&'a T`，返回值里却用省略的 `Foo<'_>` / 隐藏生命周期，会被提醒保持一致。

### 1.90 ~ 1.94（2025-09 → 2026-03）

- 1.90：`unknown_or_malformed_diagnostic_attributes` lint 被拆成 4 个更细的 lint。
- 1.91：C 风格可变参数函数声明（`sysv64`、`win64`、`efiapi`、`aapcs` ABI）；新 lint `dangling_pointers_from_locals`。
- 1.92：`&raw` 取 union 字段可在安全代码中使用；`never_type_fallback_flowing_into_unsafe` 等 lint 变 deny；`Result<(), !>` 不再触发 `unused_must_use`。
- 1.93：新 warn 级 lint `const_item_interior_mutations`（对 `const` 里的内部可变性项做修改往往是 bug）、`function_casts_as_integer`。
- 1.94：`LazyCell::get` / `LazyLock::get` / `force_mut`、`<[T]>::array_windows` 等稳定；升级到 Unicode 17。

### 1.95（2026-04）：`if let` guard、`cfg_select!`、新 Range 类型

```rust
fn parse(s: &str) -> Option<i32> {
    s.parse().ok()
}

fn main() {
    let input = Some("42");
    // match 臂里的 if let guard（1.95）
    match input {
        Some(s) if let Some(n) = parse(s) => println!("数字 {n}"),
        Some(s) => println!("不是数字: {s}"),
        None => println!("空"),
    }

    // cfg_select!：按平台选实现（类似 cfg-if crate，标准库自带）
    let os = std::cfg_select! {
        target_os = "macos" => { "macOS" }
        target_os = "linux" => { "Linux" }
        _ => { "其他" }
    };
    println!("{os}");

    // Vec::push_mut：插入后直接拿到新元素的 &mut
    let mut v: Vec<String> = Vec::new();
    let s = v.push_mut(String::from("a"));
    s.push('!');
    println!("{v:?}");
    // 输出（在 macOS 上）: 数字 42  macOS  ["a!"]
}
```

> 💡 小知识：`core::range::*` 是新的范围类型（`Range`、`RangeInclusive` 等）。老的 `std::ops::Range` 实现了 `Iterator`，所以无法 `Copy`；新类型把"范围"和"迭代器"拆开（范围可 `Copy`，`.into_iter()` 才得到迭代器）。目前 `a..b` 语法仍然产生旧类型，新类型需要显式使用，生态迁移还在路上。

另外 1.95：`powerpc64-unknown-linux-musl`、tvOS/watchOS/visionOS 目标晋升 Tier 2；升级 LLVM 22。

### 1.96（2026-05）：`assert_matches!`

```rust
use std::assert_matches;

fn main() {
    let r: Result<u32, String> = Ok(5);
    // 比 assert!(matches!(...)) 在失败时给出更好的值打印
    assert_matches!(r, Ok(n) if n > 3);
    println!("通过");
    // 输出: 通过
}
```

同期稳定：`From<T> for LazyLock<T, F>`、`NonZero` 整数范围可迭代、Cargo 的 `target.'cfg(..)'.rustdocflags`。

### 1.97（2026-07）：本机版本（`rustc 1.97.1`）

- 新增整数位操作：`isolate_highest_one`、`isolate_lowest_one`、`highest_one`、`lowest_one`、`bit_width`（也适用于 `NonZero`）。
- Cargo：`build.warnings` 配置稳定（CI 里要求"零警告"，不必再靠 `RUSTFLAGS=-Dwarnings` 污染依赖编译缓存）；`resolver.lockfile-path`；`-m` 作为 `--manifest-path` 缩写；`cargo clean` 在 `--target-dir` 看起来不像 target 目录时报错（防误删）。
- 编译器：**v0 符号混淆默认启用**（旧版调试器/profiler 可能显示不了符号名，见 [x05](x05-debugging-and-performance.md)）；链接器输出默认 warn；`std::char` 里旧的常量和函数被弃用（改用 `char::MAX` 之类）；新 allow 级 lint `dead_code_pub_in_binary`。
- 1.97.1（2026-07-16）：小修复版本。

> 🛠️ 社区实践：看 RELEASES.md 时，只看 **Language**、**Stabilized APIs**、**Cargo**、**Compatibility Notes** 四节。**Compatibility Notes 是唯一可能让你"升级后编译不过"的部分**，升级前扫一眼。

## 五、你"听过名字"的特性：逐个看

### let-else（1.65）

```rust
fn first_even(v: &[u32]) -> u32 {
    // 模式不匹配时必须发散（return / break / continue / panic）
    let Some(n) = v.iter().copied().find(|n| n % 2 == 0) else {
        return 0;
    };
    n
}

fn main() {
    println!("{} {}", first_even(&[1, 3, 4]), first_even(&[1, 3]));
    // 输出: 4 0
}
```

### GAT：泛型关联类型（1.65）

最经典用途：**借用迭代器**（"lending iterator"），每次 `next` 返回的引用借自迭代器自身。

```rust
trait Lending {
    type Item<'a>
    where
        Self: 'a;
    fn next<'a>(&'a mut self) -> Option<Self::Item<'a>>;
}

struct Windows {
    buf: Vec<u8>,
    pos: usize,
}

impl Lending for Windows {
    type Item<'a> = &'a mut [u8];
    fn next<'a>(&'a mut self) -> Option<&'a mut [u8]> {
        if self.pos + 2 > self.buf.len() {
            return None;
        }
        let w = &mut self.buf[self.pos..self.pos + 2];
        self.pos += 1;
        Some(w)
    }
}

fn main() {
    let mut w = Windows { buf: vec![1, 2, 3, 4], pos: 0 };
    while let Some(win) = w.next() {
        win[0] += 10; // 可变窗口，普通 Iterator 做不到
    }
    println!("{:?}", w.buf);
    // 输出: [11, 22, 33, 4]
}
```

### `async fn` 在 trait 里（1.75）

```rust
trait Fetch {
    async fn get(&self, url: &str) -> String;
}

struct Mock;
impl Fetch for Mock {
    async fn get(&self, url: &str) -> String {
        format!("fake:{url}")
    }
}

fn main() {
    // 这里不执行 future，只证明 trait 能这样写。运行需要运行时：见 ch17-async.md
    let _ = Mock.get("x");
}
```

> ⚠️ 坑：trait 里的 `async fn` 返回的 Future **没有** `Send` 保证。要在多线程运行时（如 tokio::spawn）里用泛型调用它，需要自己写 `fn get(&self) -> impl Future<Output = String> + Send;` 形式。

### 常量泛型的演进

```rust
// 1.51：基本类型（整数、bool、char）可以当 const 参数
struct Buf<const N: usize> {
    data: [u8; N],
}

// 1.59：有默认值
struct Padded<const N: usize = 4>([u8; N]);

// 1.89：调用处可以写 `_`
fn zeros<const N: usize>() -> [u8; N] {
    [0; N]
}

fn main() {
    let b = Buf::<3> { data: [1, 2, 3] };
    let p: Padded = Padded([0; 4]);
    let z: [u8; 2] = zeros::<_>();
    println!("{} {} {}", b.data.len(), p.0.len(), z.len());
    // 输出: 3 4 2
}
```

> 💡 小知识：`const N: usize` 以外的类型（比如 `&str`、自定义结构体）作 const 参数、`[T; N + 1]` 这类泛型表达式，仍属于 nightly 特性 [未验证：截至 1.97 的最新状态，请查 [const generics 追踪 issue](https://github.com/rust-lang/rust/issues/76560)]。

### inline const（1.79）

```rust
fn main() {
    // const { } 块：编译期求值，且允许在需要"常量"的地方使用复杂表达式
    let v: [Vec<u32>; 3] = [const { Vec::new() }; 3]; // Vec 不是 Copy，以前这里报错
    println!("{}", v.len());
    // 输出: 3
}
```

### `LazyLock` / `LazyCell` / `OnceCell` / `OnceLock`

```rust
use std::cell::OnceCell;
use std::collections::HashMap;
use std::sync::{LazyLock, OnceLock};

// 全局、首次访问时才初始化、线程安全：取代 lazy_static! / once_cell::sync::Lazy
static TABLE: LazyLock<HashMap<&'static str, u32>> = LazyLock::new(|| {
    println!("初始化 TABLE（只会出现一次）");
    HashMap::from([("a", 1), ("b", 2)])
});

// 手动一次性赋值：值不是在定义处就能算出来的时候用
static CONFIG: OnceLock<String> = OnceLock::new();

fn main() {
    println!("{:?}", TABLE.get("a"));
    println!("{:?}", TABLE.get("b"));

    CONFIG.set("prod".to_string()).unwrap();
    println!("{:?} {:?}", CONFIG.get(), CONFIG.set("again".into()).is_err());

    // 单线程版本：OnceCell / LazyCell
    let cell: OnceCell<u32> = OnceCell::new();
    println!("{}", cell.get_or_init(|| 7));
    // 输出: 初始化 TABLE（只会出现一次） Some(1) Some(2) Some("prod") true 7
}
```

### `#[expect]`（1.81）

```rust
// allow：永远静默。expect：静默，但如果 lint 其实没触发，就产生 warning
// 好处：代码被修好后，这条 "豁免" 会自动提醒你删掉
#[expect(unused_variables)]
fn main() {
    let unused = 1;
}
```

> 🛠️ 社区实践：新代码里想压制 lint 时优先用 `#[expect(...)]`（带 `reason = "..."`），旧代码里的一大堆 `#[allow]` 逐步清理。clippy 有 `allow_attributes` 之类的 lint 可以强制这么做。

### `Option::is_some_and` / `is_none_or` / `std::iter::zip` / `core::error`

```rust
use std::iter::zip;

fn main() {
    let x = Some(5);
    println!("{} {}", x.is_some_and(|n| n > 3), x.is_none_or(|n| n > 9));

    for (a, b) in zip([1, 2, 3], ["a", "b", "c"]) {
        print!("{a}{b} ");
    }
    println!();

    // core::error::Error：no_std 也能用的 Error trait（std::error::Error 是它的再导出）
    fn takes_error(_: &dyn core::error::Error) {}
    takes_error(&std::fmt::Error);
    // 输出: true false  1a 2b 3c
}
```

### `std::iter::repeat_n`

```rust
fn main() {
    let s: String = std::iter::repeat_n("ab", 3).collect();
    println!("{s}");
    // 输出: ababab
}
```

## 六、新特性是怎么来的（官方书附录 G 的提炼）

### 发布列车：每 6 周一班

Rust 有三个通道（channel）：

| 通道 | 含义 | 更新频率 |
|---|---|---|
| **nightly** | 每晚从 `master` 构建；包含所有未稳定的特性 | 每天 |
| **beta** | 下一个 stable 的候选 | 每 6 周从 nightly 分出 |
| **stable** | 你平时用的 | 每 6 周 |

时间线（举例：1.97.0 = 2026-07-09；之后每 6 周）：

```text
master ───●────────●────────●────────────────►
          │ 分支     │
nightly ──┘          └─ 6 周后这条变成 beta，再 6 周变 stable
```

- 新特性从合入 `master` 到 stable，**至少** 12 周（两次列车）。
- **稳定特性永远不会被删除**（除了安全修复和极少数 soundness 问题），所以升级 stable 编译器几乎总是安全的。
- 发布日期规律：1.85（2025-02-20）→ 1.86（04-03）→ 1.87（05-15）→ 1.88（06-26）→ 1.89（08-07）→ 1.90（09-18）→ 1.91（10-30）→ 1.92（12-11）→ 1.93（2026-01-22）→ 1.94（03-05）→ 1.95（04-16）→ 1.96（05-28）→ 1.97（07-09）。每次间隔 42 天。

### 从 RFC 到 stable：一个特性的一生

1. **想法**：论坛 [internals.rust-lang.org](https://internals.rust-lang.org/) 或 Zulip 讨论。
2. **RFC**（Request for Comments）：在 [rust-lang/rfcs](https://github.com/rust-lang/rfcs) 提交文档，描述动机、设计、替代方案。相关团队（lang / libs / cargo / compiler / ...）审阅，进入"最终评论期（FCP）"后合并或关闭。
3. **实现**：在 nightly 里加上，放在 **feature gate** 后面，并创建一个 **tracking issue**（追踪问题，记录未解决问题和稳定化进度）。
4. **试用与打磨**：nightly 用户用 `#![feature(xxx)]` 试用、报 bug。
5. **稳定化报告（stabilization report）+ FCP**：相关团队同意后合并"稳定化 PR"。
6. 进入 nightly → beta → stable（至少 12 周）。

小的库 API（比如 `Vec::pop_if`）不走 RFC，而是走 **ACP**（API Change Proposal）+ tracking issue，流程轻一些。

> 🔍 想不起名字时：想知道某个特性现在进展？搜 "`<特性名>` tracking issue"，或在 [Rust 不稳定特性手册（Unstable Book）](https://doc.rust-lang.org/nightly/unstable-book/) 里按 feature 名查。tracking issue 标题通常是 "Tracking Issue for xxx"。

### 怎么读一个 RFC

- 先读 **Summary** 和 **Motivation**，判断是否你关心的问题。
- 看 **Guide-level explanation**：像文档一样讲给用户听，最有用。
- **Reference-level explanation** 是给实现者的细节，不必读透。
- **Drawbacks / Rationale and alternatives / Unresolved questions** 告诉你"为什么不是别的做法"以及还没定的部分。
- RFC 文件名 = `NNNN-slug.md`，编号即 RFC 号（如 RFC 3668 是 async closures）。

### Feature gate 与 `#![feature]`

在 stable 编译器里写：

```text
#![feature(let_chains)]
error[E0554]: `#![feature]` may not be used on the stable release channel
```

只有 **nightly** 才能用 `#![feature(xxx)]`。三个实用建议：

- 学习阶段**不要碰** nightly 特性；生产代码更不要。
- 想试某个 nightly 特性，用 **`rustup toolchain install nightly`** 然后 `cargo +nightly run`（Homebrew 没有 rustup，见下一节）。
- 库作者想"在 nightly 开更多功能"时用 `#[cfg_attr(docsrs, feature(doc_cfg))]` 这类条件写法；别把整个 crate 绑死 nightly。

### MSRV 与 `rust-version`

**MSRV**（Minimum Supported Rust Version）= 你的 crate 保证能用的最低编译器版本。

```toml
[package]
name = "mylib"
version = "0.1.0"
edition = "2024"
rust-version = "1.85"   # 声明 MSRV
```

- Cargo 会在编译时检查：用户编译器低于 `rust-version`，直接报错，而不是给一堆莫名其妙的语法错误。
- 2024 edition 的默认 `resolver = "3"` 会**优先选择兼容你 `rust-version` 的依赖版本**（MSRV 感知解析）。
- 也可以按需配置：`[resolver] incompatible-rust-versions = "fallback"`（`cargo` 配置里，选版本时回退到兼容版本）。
- 库的约定：提升 MSRV 一般视为"次要版本"变更并在 changelog 说明；应用程序没必要维护 MSRV。
- 在 CI 里用 `cargo +1.85 check` 验证 MSRV（需要 rustup，或 [cargo-msrv](https://github.com/foresterre/cargo-msrv) 工具）。

### `rust-toolchain.toml`

在仓库根目录写：

```toml
[toolchain]
channel = "1.97.1"
components = ["rustfmt", "clippy"]
profile = "minimal"
```

用 rustup 的人进入目录自动切换到指定工具链，团队版本统一。

<a id="toolchain-homebrew"></a>

> ⚠️ 坑：**本机用的是 Homebrew 安装的 Rust，没有 rustup，`rust-toolchain.toml` 不会生效**（Homebrew 的 `cargo` 根本不读它）。这意味着：
> - 不能 `cargo +nightly ...`，也不能 `rustup target add ...`、`rustup component add miri`。
> - 版本由 `brew upgrade rust` 决定，常常比官方 stable 落后几周（本章写作时上游 master 已到 1.99，而这台机器是 1.97.1）。
> - 想用 nightly / 交叉编译 / 多版本并存：安装 rustup（`brew install rustup`，装完之后 `rustup default stable`），并注意 `PATH` 里 rustup 的 shims 要排在 Homebrew 的 `rust` 之前，或者先 `brew uninstall rust`。**换工具链会改变整个机器的开发环境，操作前请自己确认。** 本仓库的演示不依赖 rustup。

## 七、官方书附录 F：翻译

官方书有多种语言的社区翻译（简体中文、繁体中文、日语、韩语、法语、德语、俄语、西班牙语等），列表在 [Appendix F](https://doc.rust-lang.org/book/appendix-06-translation.html)。中文读者常用：

- 简体中文版《Rust 程序设计语言》：[kaisery.github.io/trpl-zh-cn](https://kaisery.github.io/trpl-zh-cn/)（跟随官方更新，但版本可能略有滞后）
- 《通过例子学 Rust》（Rust by Example 中文）、《Rust 语言圣经》（Rust Course）等社区资料

> ⚠️ 坑：翻译版可能比英文版晚一两个 edition，凡是涉及新特性（如本章的 let chains、`unsafe extern`），以英文版和本章为准。

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 查某特性从哪个版本起可用 | "since" 表 | [三](#三某特性从哪个版本开始能用总表) |
| 把项目升级到 2024 | `cargo fix --edition` → 改 `edition` → 构建/测试 | [一](#迁移流程cargo-fix---edition) |
| 在 `if` 里串联多个 `let` | `if let A = a && cond && let B = b` | [二（5）](#5-let-chains188仅-2024-edition) |
| 返回 `impl Trait` 时不借用参数 | `+ use<>` | [二（1）](#1-rpit-捕获规则返回-impl-trait) |
| 把老 `extern "C" {}` 改成 2024 | `unsafe extern "C" {}`，`safe fn` | [二（3）](#3-unsafe-externunsafe-属性static-mut) |
| 导出 C 符号 | `#[unsafe(no_mangle)]` | [二（3）](#3-unsafe-externunsafe-属性static-mut) |
| 用 `gen` 当变量名 | `r#gen` | [二（4）](#4-gen-保留字) |
| 全局懒初始化 | `static X: LazyLock<T> = LazyLock::new(\|\| ...)` | [五](#五你听过名字的特性逐个看) |
| 声明 MSRV | `rust-version = "1.85"` | [六](#msrv-与-rust-version) |
| 固定工具链 | `rust-toolchain.toml`（需 rustup） | [六](#rust-toolchaintoml) |
| 压制 lint 并保持"可清理" | `#[expect(lint)]` | [五](#五你听过名字的特性逐个看) |
| 断言匹配模式 | `assert_matches!` | [四（1.96）](#196202605assert_matches) |

## 常见编译错误

| 错误 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| `let chains are only allowed in Rust 2024 or later` | 用 2015/2018/2021 编译 let chains | `if let Some(a) = x && a > 2 {}` + `--edition 2021` | `Cargo.toml` 设 `edition = "2024"`，或用 `rustc --edition 2024` |
| `expected identifier, found reserved keyword gen` | 2024 里 `gen` 是关键字 | `let gen = 1;` | 改名，或 `r#gen` |
| `extern blocks must be unsafe` | 2024 的 extern 块要标 unsafe | `extern "C" { fn f(); }` | `unsafe extern "C" { ... }` |
| `unsafe attribute used without unsafe` | 2024 里 `no_mangle` 等是 unsafe 属性 | `#[no_mangle] fn f() {}` | `#[unsafe(no_mangle)]` |
| `creating a shared reference to mutable static`（deny） | `static mut` 引用 | `&COUNTER` | `&raw const COUNTER` 或改用原子 / `Mutex` |
| E0700 | `impl Trait` 返回值的隐藏类型捕获了 bounds 里没写的生命周期 | 2021 下 `fn f<'a>(x:&'a Vec<u32>)->impl Iterator<Item=u32>{x.iter().copied()}` | 升级 2024，或加 `+ use<'a>` / `+ '_` |
| E0554 | stable 上使用 `#![feature]` | `#![feature(...)]` | 换 nightly，或别用该特性 |
| `` `async` is a keyword in the 2018 edition`` 一类 | 用 2015 edition 编译带 async 的代码 | 单文件直接 `rustc x.rs`（默认 2015） | `rustc --edition 2024 x.rs` |

> ⚠️ 坑：**用 `rustc` 直接编译单个文件默认是 2015 edition**。从网上复制来的代码在单文件里报语法错，先加 `--edition 2024` 再怀疑代码。

## 动手实验

1. 新建 `/tmp/ed/a.rs`，写一个 `let gen = 1;`，分别用 `rustc --edition 2021 a.rs` 和 `rustc --edition 2024 a.rs` 编译，对比结果。
2. 把上面 `unsafe extern` 例子里的 `unsafe` 去掉，用 2024 编译，观察错误；再换成 `--edition 2021`，看它如何变成合法。
3. 运行 `cargo run -p lab --bin d05_overflow_and_sizes` 与 `cargo run --release -p lab --bin d05_overflow_and_sizes`：这是 debug / release 行为差异，不是 edition 差异，但新手常把两者混在一起，亲手区分一次。
4. 打开 [RELEASES.md](https://github.com/rust-lang/rust/blob/master/RELEASES.md)，找出 1.88 的 Language 一节，对照本章 "since" 表验证你自己用的特性。
5. 在一个空的 `/tmp/ed` 项目里写 `rust-version = "1.99"` 到 `Cargo.toml`，运行 `cargo check`，读 Cargo 的报错（本机编译器是 1.97.1，会因为版本不够而拒绝构建）。

## 自测题

1. Edition 和编译器版本是同一件事吗？

   <details><summary>答案</summary>不是。编译器版本（1.97.1）是工具；edition（2024）是 crate 选择的"语言方言"。新编译器支持所有旧 edition，不同 edition 的 crate 可以互相依赖。</details>

2. 2021 edition 的闭包捕获规则改了什么？

   <details><summary>答案</summary>按字段（disjoint）捕获，而不是整个变量。闭包只用 `s.a` 时只借用 `s.a`。</details>

3. 2024 edition 里 `-> impl Trait` 的捕获规则怎么变？怎么表达"不捕获"？

   <details><summary>答案</summary>默认捕获作用域内所有泛型参数和生命周期；不想捕获时写 `+ use<>`（或 `use<T>` 列出要捕获的）。</details>

4. let chains 是哪个版本、哪个 edition 可用？

   <details><summary>答案</summary>1.88 起，仅 2024 edition。</details>

5. `#[expect(lint)]` 和 `#[allow(lint)]` 区别？

   <details><summary>答案</summary>`expect` 在 lint 没有被触发时反而产生警告，提醒你移除多余豁免。</details>

6. 为什么 Homebrew 装的 Rust 不能用 `rust-toolchain.toml`？

   <details><summary>答案</summary>`rust-toolchain.toml` 由 rustup 的 shim 读取；Homebrew 的 `cargo`/`rustc` 是直接二进制，不经过 rustup。</details>

7. 从 RFC 合并到进入 stable 最少要几周？

   <details><summary>答案</summary>特性必须先实现并合入 master，然后经过 nightly → beta → stable，至少 12 周（两个 6 周列车）；RFC 合并本身不等于已实现。</details>

8. `rust-version` 字段有什么用？

   <details><summary>答案</summary>声明 MSRV；Cargo 在用户编译器过旧时报清晰错误；2024 edition 的 resolver 3 会据此选择兼容的依赖版本。</details>

9. 单文件 `rustc x.rs` 默认用哪个 edition？

   <details><summary>答案</summary>2015。要显式 `--edition 2024`。</details>

10. 2024 里 `static mut COUNTER` 为什么不能写 `&COUNTER`？

    <details><summary>答案</summary>`static_mut_refs` lint 在 2024 为 deny：创建指向可变 static 的引用在别处同时修改时是 UB；改用 `&raw const`、原子类型或 `Mutex`。</details>

## 关键词索引

- `#[expect]` → 五
- `#[unsafe(no_mangle)]` → 二（3）
- `&raw const` / `&raw mut` → 二（3）
- `assert_matches!` → 四（1.96）
- `async` closure → 四（1.85）
- `async fn` in trait → 五
- `cargo fix --edition` → 一
- `cfg_select!` → 四（1.95）
- `core::error::Error` → 五
- `core::range` → 四（1.95）
- const generics → 五
- `edition` → 一
- `feature gate` / `#![feature]` → 六
- GAT → 五
- `gen`（保留关键字）→ 二（4）
- inline const → 五
- `is_none_or` / `is_some_and` → 五
- `LazyCell` / `LazyLock` → 五
- let chains → 二（5）
- let-else → 五
- MSRV / `rust-version` → 六
- `OnceCell` / `OnceLock` → 五
- `pop_if` / `get_disjoint_mut` → 四（1.86）
- RFC / FCP / tracking issue → 六
- `r#` 原始标识符 → 二（4）
- `rust-toolchain.toml` → 六
- `static mut` → 二（3）
- trait upcasting → 四（1.86）
- `unsafe extern` / `safe fn` → 二（3）
- `use<>` → 二（1）

## 扩展阅读

- [Edition Guide](https://doc.rust-lang.org/edition-guide/)（每个 edition 的完整变更列表）
- [RELEASES.md](https://github.com/rust-lang/rust/blob/master/RELEASES.md) 和 [Rust 博客](https://blog.rust-lang.org/) 的发布公告（每个版本一篇，写得很清楚）
- [rust-lang/rfcs](https://github.com/rust-lang/rfcs)、[Unstable Book](https://doc.rust-lang.org/nightly/unstable-book/)
- [Cargo 参考：`rust-version`](https://doc.rust-lang.org/cargo/reference/rust-version.html)
- [This Week in Rust](https://this-week-in-rust.org/)：每周一期，社区动态与新稳定特性
- 工具：[cargo-msrv](https://github.com/foresterre/cargo-msrv)（找出 MSRV）、[cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks)（发布前检查 SemVer 破坏）
