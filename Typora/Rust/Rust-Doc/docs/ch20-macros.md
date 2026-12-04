# 第 20 章（下）：宏（Macros）

> 对应官方：[20.5 宏](https://doc.rust-lang.org/book/ch20-05-macros.html)（声明宏 `macro_rules!`、三种过程宏）；参考：[Reference: Macros By Example](https://doc.rust-lang.org/reference/macros-by-example.html)、[Reference: Procedural Macros](https://doc.rust-lang.org/reference/procedural-macros.html)、[The Little Book of Rust Macros](https://veykril.github.io/tlborm/)
>
> 配套演示：
> - `cargo run -p lab --bin c20_macro_rules`（声明宏：多规则、重复、全部片段说明符、卫生性、递归/计数、内部规则、tt-muncher、生成 enum）
> - `cargo run -p macro-demo`（过程宏：派生宏 `#[derive(Describe)]`、属性宏 `#[timed]`、函数式宏 `sql!`；宏本体在 `macro-derive/src/lib.rs`）
>
> 难度：高级　阅读时间：约 80 分钟

你在 ObjC 里用过 `#define`（纯文本替换，著名的"宏里的参数求值两次"坑），在 Swift 5.9 里见过 `@Observable`、`#Predicate`（编译器插件式宏）。Rust 的宏介于两者之间：**不是文本替换，而是对语法树片段（token）做模式匹配和重写**，有卫生性（hygiene），错误信息指向宏调用处。

## 本章你会学到

- 宏和函数的区别，什么时候该用宏
- 声明宏 `macro_rules!`：匹配规则、14 种片段说明符、重复 `$(...)*`、卫生性、递归与 tt-muncher、内部规则、作用域与 `#[macro_export]`/`$crate`
- 怎么调试宏：`cargo expand`、`-Zunpretty=expanded`（含在稳定版编译器上的可行办法）、`trace_macros!`、`compile_error!`
- 标准库宏速查表
- 过程宏的三种形态：派生宏、属性宏、函数式宏；`syn` / `quote` / `proc-macro2` 的分工
- 在 `macro-derive` / `macro-demo` 里真实编出三种宏并运行
- 社区宏 crate 怎么工作：serde、thiserror、clap、`#[tokio::main]`、async-trait

---

## 20.5.1 宏和函数的区别（The Difference Between Macros and Functions）

**元编程（metaprogramming）**：写"生成代码的代码"。`println!`、`vec!`、`#[derive(Debug)]` 都是宏。

| | 函数 | 宏 |
|---|---|---|
| 参数个数 | 固定 | **可变**（`println!("{} {}", a, b)`） |
| 作用时间 | 运行期 | **编译期**，展开后才类型检查 |
| 能实现 trait / 生成 item | 不能 | 能（`derive`） |
| 能读取调用处的"文本/形状" | 不能 | 能（`stringify!`、`dbg!` 打印表达式原文） |
| 可读性/调试难度 | 好 | 差：错误信息可能指向展开后的代码 |
| 必须先定义后使用 | 否 | **是**（`macro_rules!` 按文本顺序） |

> 🧠 对比：
> - ObjC/C 的 `#define MAX(a,b) ((a)>(b)?(a):(b))`：纯文本替换，没有卫生性，参数副作用被重复求值；Rust 宏操作的是 token 树，`$a:expr` 捕获的是**完整表达式**，天然带括号。
> - Swift 5.9 宏（`@freestanding`/`@attached`）：宏实现是**独立的可执行程序**（用 SwiftSyntax），沙盒运行，输入输出语法树，和 Rust 的过程宏思路一致。Rust 另有一层更轻的**声明宏**，不需要单独 crate。

**规则：能用函数/泛型/trait 解决就不要用宏。** 宏适合：可变参数、生成重复样板、DSL、需要编译期读取源码形状。

---

## 20.5.2 用于通用元编程的声明宏 `macro_rules!`（Declarative Macros with `macro_rules!` for General Metaprogramming）

声明宏（declarative macro，也叫 *macro by example*）用类似 `match` 的规则：**拿调用处的 token 去匹配模式，匹配上就按模板替换**。

### 最小例子：`vec!` 的简化版

```rust
macro_rules! my_vec {
    () => { Vec::new() };
    // $(...),+ ：一个或多个，逗号分隔；末尾 $(,)? 允许一个可选的尾逗号
    ($($x:expr),+ $(,)?) => {{
        let mut v = Vec::new();
        $( v.push($x); )+
        v
    }};
}

fn main() {
    let v: Vec<i32> = my_vec![1, 2, 3,];
    let e: Vec<i32> = my_vec![];
    println!("{v:?} {e:?}"); // 输出: [1, 2, 3] []
}
```

语法拆解：

```text
macro_rules! 名字 {
    (匹配器 matcher) => { 转录器 transcriber };   // 一条规则
    (匹配器) => { 转录器 };                        // 另一条，自上而下尝试，第一个匹配的生效
}
```

- 调用时括号随便：`my_vec![..]`、`my_vec!(..)`、`my_vec!{..}` 等价（惯例：`vec!` 用方括号，`println!` 用圆括号，item 位置的宏用花括号）。
- `$x:expr` 读作"把一个表达式捕获成 `$x`"。`$(...)sep rep` 是重复。
- 转录器外层 `{{ ... }}`：内层大括号是**生成的代码块**（让宏展开成一个表达式，里面可以有多条语句）；外层是规则的分隔符。
- 宏在**编译期**展开，所以 `my_vec![1, 2, 3,]` 最终变成一串 `push`。

宏调用出错时，编译器告诉你哪个 token 没有规则能匹配：

```rust,compile_fail
macro_rules! my_vec {
    ($($x:expr),+ $(,)?) => { vec![$($x),+] };
}
fn main() {
    let _v = my_vec![1, 2,, 3];
}
```

```text
error: no rules expected `,`
 --> m_norule.rs:2:35
  |
1 | macro_rules! my_vec { ($($x:expr),+ $(,)?) => { vec![$($x),+] }; }
  | ------------------- when calling this macro
2 | fn main() { let _v = my_vec![1, 2,, 3]; }
  |                                   ^ no rules expected this token in macro call
note: while trying to match meta-variable `$x:expr`
 --> m_norule.rs:1:26
  |
1 | macro_rules! my_vec { ($($x:expr),+ $(,)?) => { vec![$($x),+] }; }
  |                          ^^^^^^^
```

### 多条规则

按书写顺序尝试，所以**特殊的规则放前面，通用的放后面**：

```rust
macro_rules! say {
    () => {
        println!("(空调用)")
    };
    ($msg:expr) => {
        println!("say: {}", $msg)
    };
    ($fmt:expr, $($arg:tt)*) => {
        println!(concat!("say: ", $fmt), $($arg)*)
    };
}

fn main() {
    say!();                       // 输出: (空调用)
    say!("hello");                // 输出: say: hello
    say!("{} + {} = {}", 1, 2, 3); // 输出: say: 1 + 2 = 3
}
```

第三条规则里 `$($arg:tt)*` 是"把剩余的所有 token 原样转发"的惯用写法，常用来**包装** `println!`/`format!`。

### 片段说明符（Fragment Specifiers）

`$name:kind` 里的 `kind` 决定这一段 token 怎么解析。这是写声明宏最需要记的表：

| 说明符 | 匹配 | 例 |
|---|---|---|
| `expr` | 表达式 | `1 + 2`、`foo(x)`、`if a { b } else { c }` |
| `ident` | 标识符或关键字（不含 `_`） | `my_var`、`String` |
| `ty` | 类型 | `u8`、`Vec<String>`、`&'a str`、`(u8, u32)` |
| `pat` | 模式（2021+ 含顶层 `\|`） | `Some(x)`、`1..=9`、`A \| B` |
| `pat_param` | 模式，**不含**顶层 `\|`（2018 的老 `pat`） | `Some(x)` |
| `stmt` | 语句（**不含**末尾分号） | `let x = 1` |
| `block` | 花括号块 | `{ a; b }` |
| `item` | 条目（fn/struct/impl/use/mod ...） | `fn f() {}` |
| `path` | 路径 | `std::collections::HashMap`、`Vec::<u8>::new` |
| `tt` | **一个 token tree**：单个 token 或一对 `()`/`[]`/`{}` 括起来的整组 | `+`、`foo`、`(1 + 2)` |
| `meta` | 属性内容 | `derive(Debug)`、`cfg(unix)` |
| `lifetime` | 生命周期 | `'a` |
| `vis` | 可见性（**可以为空**） | `pub`、`pub(crate)`、（空） |
| `literal` | 字面量（可带负号） | `"hi"`、`42`、`-1.5`、`true` |

完整演示（每个说明符打印一行，运行 `c20_macro_rules` 看输出）：

```rust
macro_rules! show_fragments {
    (expr $e:expr) => { println!("expr  -> {}", $e) };
    (ident $i:ident) => { println!("ident -> {}", stringify!($i)) };
    (ty $t:ty) => { println!("ty    -> size_of = {}", std::mem::size_of::<$t>()) };
    (pat $p:pat) => {{ let v = 5; println!("pat   -> 5 匹配 {} ? {}", stringify!($p), matches!(v, $p)) }};
    (literal $l:literal) => { println!("literal -> {}", $l) };
    (block $b:block) => { println!("block -> {:?}", $b) };
    (path $p:path) => { println!("path  -> {}", stringify!($p)) };
    (lifetime $l:lifetime) => { println!("lifetime -> {}", stringify!($l)) };
    (tt $t:tt) => { println!("tt    -> {}", stringify!($t)) };
    (meta #[$m:meta]) => { println!("meta  -> {}", stringify!($m)) };
}

fn main() {
    show_fragments!(expr 1 + 2 * 3);          // 输出: expr  -> 7
    show_fragments!(ident my_variable);       // 输出: ident -> my_variable
    show_fragments!(ty (u8, u32));            // 输出: ty    -> size_of = 8
    show_fragments!(pat 1..=9);               // 输出: pat   -> 5 匹配 1..=9 ? true
    show_fragments!(literal "字面量");        // 输出: literal -> 字面量
    show_fragments!(block { 1 + 1 });         // 输出: block -> 2
    show_fragments!(path std::collections::HashMap); // 输出: path  -> std::collections::HashMap
    show_fragments!(lifetime 'a);             // 输出: lifetime -> 'a
    show_fragments!(tt (1 + 2));              // 输出: tt    -> (1 + 2)
    show_fragments!(meta #[derive(Debug)]);   // 输出: meta  -> derive(Debug)
}
```

**`stmt` / `item` / `vis`** 的典型用法是"生成声明"：

```rust
macro_rules! make_struct {
    ($vis:vis struct $name:ident { $($fvis:vis $field:ident : $ty:ty),* $(,)? }) => {
        #[derive(Debug, Default)]
        #[allow(dead_code)]
        $vis struct $name { $($fvis $field: $ty),* }
        impl $name {
            fn field_names() -> &'static [&'static str] {
                &[$(stringify!($field)),*]
            }
        }
    };
}

make_struct! {
    pub struct Config { pub host: String, port: u16 }
}

// item 片段：把任意条目原样转发
macro_rules! with_items {
    ($($i:item)*) => { $($i)* };
}
with_items! {
    fn helper_a() -> u8 { 1 }
    fn helper_b() -> u8 { 2 }
}

fn main() {
    let cfg = Config { host: "h".into(), port: 1 };
    println!("{:?} {:?}", cfg, Config::field_names()); // 输出: Config { host: "h", port: 1 } ["host", "port"]
    println!("{} {}", helper_a(), helper_b());        // 输出: 1 2
}
```

**关键规则（捕获后的"不透明性"）**：

- `expr`/`ty` 等被捕获后成为一个**不可再拆**的整体；你不能把一个已经捕获成 `$e:expr` 的东西再用 `$a:ident + $b:ident` 去匹配。想继续拆就用 `tt`。
- `expr` 被转录时**自动带括号**语义：`square!(1 + 2)` 里 `$x * $x` 是 `(1+2) * (1+2) = 9`，不像 C 宏会变成 `1 + 2 * 1 + 2 = 5`。
- 跟随限制（follow-set）：某些片段后面只能跟特定 token，防止歧义。`expr` 和 `stmt` 后面只能是 `=>`、`,`、`;`；`ty`/`path` 后面可以是 `=>`、`,`、`=`、`|`、`;`、`:`、`>`、`>>`、`[`、`{`、`as`、`where` 或 `block` 片段；`pat` 后面只能是 `=>`、`,`、`=`、`if`、`in`；`ident`/`tt`/`lifetime`/`vis`/`block`/`item`/`meta`/`literal` 几乎不限。违反时编译器报 "`$x:expr` is followed by `$y:ident`, which is not allowed for `expr` fragments"。

> 🔍 想不起名字时：`$x:expr` 的"expr"叫**片段说明符**（fragment specifier）；写 `$(...)` 的东西叫**重复**（repetition）；`$crate` 叫**crate 元变量**。

### 重复：`*`、`+`、`?`

| 写法 | 含义 |
|---|---|
| `$(...)*` | 0 次或多次 |
| `$(...)+` | 1 次或多次 |
| `$(...)?` | 0 次或 1 次（不允许分隔符） |
| `$(...),*` | 逗号分隔的 0 次或多次 |
| `$(...);*` | 分号分隔 |

在转录器里，用到重复变量的地方必须也带 `$(...)` 重复，且**重复次数要一致**：

```rust
use std::collections::HashMap;

macro_rules! hashmap {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut m = HashMap::new();
        $( m.insert($k, $v); )*
        m
    }};
}

// 嵌套重复：矩阵
macro_rules! matrix {
    ($([$($x:expr),* $(,)?]),* $(,)?) => {
        vec![ $( vec![ $($x),* ] ),* ]
    };
}

// 可选部分：$(...)?
macro_rules! greet {
    ($name:expr $(, title = $t:expr)?) => {{
        let mut s = String::new();
        $( s.push_str($t); s.push(' '); )?
        s.push_str($name);
        s
    }};
}

fn main() {
    let m = hashmap! { "a" => 1, "b" => 2 };
    let mut keys: Vec<_> = m.keys().collect();
    keys.sort();
    println!("{keys:?}");                   // 输出: ["a", "b"]
    println!("{:?}", matrix![[1, 2], [3, 4]]); // 输出: [[1, 2], [3, 4]]
    println!("{}", greet!("Alice"));         // 输出: Alice
    println!("{}", greet!("Alice", title = "Dr.")); // 输出: Dr. Alice
}
```

> 🛠️ 社区实践：标准库里的 `vec!`、`assert_eq!`、`matches!`，以及 `maplit::hashmap!`、`bitflags!`、`lazy_static!`、`thread_local!` 全是声明宏。

### 卫生性（Hygiene）

声明宏里**局部变量与标签**是卫生的：宏内部定义的 `a` 和调用处的 `a` 互不干扰。

```rust
macro_rules! using_a {
    ($e:expr) => {{
        let a = 42; // 宏内部的 a
        $e * a
    }};
}

macro_rules! double_it {
    ($v:ident) => { $v * 2 }; // 标识符是调用者传进来的，所以能引用调用者的变量
}

fn main() {
    let a = 1; // 调用者的 a
    println!("{}", using_a!(a)); // 输出: 42   （调用者的 a=1 乘以宏内的 a=42）
    let n = 21;
    println!("{}", double_it!(n)); // 输出: 42
}
```

反过来，宏里 `let a = 1;` 不会泄漏给调用者：

```rust,compile_fail,E0425
macro_rules! make_a {
    () => { let a = 1; };
}
fn main() {
    make_a!();
    println!("{a}");
}
```

```text
error[E0425]: cannot find value `a` in this scope
 --> m_hyg.rs:2:35
  |
2 | fn main() { make_a!(); println!("{a}"); }
  |                                   ^ not found in this scope
help: an identifier with the same name is defined here, but is not accessible due to macro hygiene
 --> m_hyg.rs:1:35
  |
1 | macro_rules! make_a { () => { let a = 1; }; }
  |                                   ^
2 | fn main() { make_a!(); println!("{a}"); }
  |             --------- in this macro invocation
```

想让宏"引入"调用者能看到的变量，名字必须**由调用者传入**（`$name:ident`）。

**卫生性的边界**：只有**局部变量和标签**卫生；`fn`、`struct`、`mod`、`static` 等 **item** 不卫生（宏里定义的函数调用处能看见，上面的 `with_items!` 就是例子）。

### 递归、计数与 tt-muncher

声明宏可以**调用自己**（受 `#![recursion_limit = "256"]` 限制，默认 128 层）。经典练习：数 token。

```rust
macro_rules! count {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + count!($($tail)*) };
}

macro_rules! max_of {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        let a = $x;
        let b = max_of!($($rest),+);
        if a > b { a } else { b }
    }};
}

fn main() {
    println!("{}", count!(a b c d));      // 输出: 4
    println!("{}", max_of!(3, 9, 4));     // 输出: 9
}
```

> 💡 小知识：上面的 `count!` 展开成 `1 + (1 + (1 + ...))`，token 很多时递归深、编译慢。长列表的计数用"数组长度"技巧：`<[()]>::len(&[$(replace_expr!($x ())),*])`，其中 `replace_expr!` 把任意 token 换成 `()`；或者直接用 `[$($x),*].len()`（元素是表达式时）。

**tt-muncher**：每次递归"吃掉"输入开头的几个 token，其余原样递归，适合写**迷你 DSL**：

```rust
// 解析 `key: value, key: value`，每对打印一行
macro_rules! kv_log {
    () => {};
    ($k:ident : $v:expr $(, $($rest:tt)*)?) => {
        println!("{} = {:?}", stringify!($k), $v);
        kv_log!($($($rest)*)?);
    };
}

fn main() {
    kv_log!(name: "rust", year: 2015, ok: true);
    // 输出: name = "rust"
    // 输出: year = 2015
    // 输出: ok = true
}
```

### 内部规则（Internal Rules）：`@` 前缀

声明宏没有"私有辅助宏"这种东西，惯例是在**同一个宏里**用 `@名字` 开头的规则当内部函数，避免污染命名空间。例：一个只支持 `+`/`-` 的左结合"计算器宏"：

```rust
macro_rules! calc {
    (@go $acc:expr ;) => { $acc };
    (@go $acc:expr ; + $n:literal $($rest:tt)*) => { calc!(@go ($acc + $n) ; $($rest)*) };
    (@go $acc:expr ; - $n:literal $($rest:tt)*) => { calc!(@go ($acc - $n) ; $($rest)*) };
    ($first:literal $($rest:tt)*) => { calc!(@go $first ; $($rest)*) };
}

fn main() {
    println!("{}", calc!(10 + 5 - 3 + 1)); // 输出: 13
}
```

`@go` 规则放在前面，因为通用的最后一条规则（`$first:literal ...`）也能匹配以 `@` 开头的吗？不能——`@` 不是字面量，但把内部规则放前面是惯例，避免意外匹配。

### 用宏生成 enum 与 impl

最常用的"消除样板"场景：

```rust
macro_rules! string_enum {
    ($name:ident { $($var:ident => $text:literal),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq)]
        enum $name { $($var),+ }
        impl $name {
            fn as_str(&self) -> &'static str {
                match self { $(Self::$var => $text),+ }
            }
            fn parse(s: &str) -> Option<Self> {
                match s { $($text => Some(Self::$var),)+ _ => None }
            }
            const ALL: &'static [Self] = &[$(Self::$var),+];
        }
    };
}

string_enum!(Level { Debug => "debug", Info => "info", Warn => "warn" });

fn main() {
    for l in Level::ALL {
        println!("{:?} -> {:?} -> {:?}", l, l.as_str(), Level::parse(l.as_str()));
    }
    // 输出: Debug -> "debug" -> Some(Debug)
    // 输出: Info -> "info" -> Some(Info)
    // 输出: Warn -> "warn" -> Some(Warn)
}
```

批量生成测试也是经典用法：

```rust
macro_rules! gen_tests {
    ($($name:ident: $input:expr => $expected:expr,)*) => {
        $(
            #[test]
            fn $name() {
                assert_eq!(double($input), $expected);
            }
        )*
    };
}

fn double(x: i32) -> i32 { x * 2 }

gen_tests! {
    zero: 0 => 0,
    one: 1 => 2,
    neg: -4 => -8,
}

fn main() {
    println!("{}", double(21)); // 输出: 42
}
```

> 🛠️ 社区实践：想在宏里**拼接标识符**（`concat_idents!` 在稳定版里不可用），用 `paste` crate：`paste::paste! { fn [<get_ $name>]() {} }`。

### 宏的作用域与导出

- **文本顺序**：`macro_rules!` 宏从定义处**往下**可见，调用必须出现在定义**之后**：

```rust,compile_fail
fn main() {
    early!();
}
macro_rules! early {
    () => {};
}
```

```text
error: cannot find macro `early` in this scope
 --> m_ord.rs:1:13
  |
1 | fn main() { early!(); }
  |             ^^^^^ consider moving the definition of `early` before this call
note: a macro with the same name exists, but it appears later
```

- **`mod` 边界**：宏定义在 `mod a { ... }` 里，默认出了 `mod` 就不可见。给 `mod` 加 `#[macro_use]` 能把里面的宏向外泄漏（老办法）。
- **`#[macro_export]`**：把宏放到 **crate 根**（不管定义在哪个模块），其它 crate 能 `use mycrate::my_macro;`；同 crate 里也可以用路径 `crate::my_macro!`。
- **`$crate`**：在导出宏里引用自家 crate 的东西，必须写 `$crate::...`，这样无论使用者怎么导入，路径都对。

```rust
mod util {
    pub fn helper(x: i32) -> i32 {
        x + 1
    }
}

#[macro_export]
macro_rules! add_one_twice {
    ($x:expr) => {
        // $crate 展开成"定义这个宏的 crate 的根路径"，使用者在别的 crate 里也能找到
        $crate::util::helper($crate::util::helper($x))
    };
}

fn main() {
    println!("{}", add_one_twice!(1)); // 输出: 3
}
```

> ⚠️ 坑：导出宏里**不要**依赖使用者环境里恰好存在的名字（`use` 过什么、有没有 `Vec` 的别名）。标准库类型也写绝对路径 `::std::vec::Vec`（开头两个冒号），防止使用者自己定义了 `std` 模块。`macro-derive` 里 `#[timed]` 生成的 `::std::time::Instant` 就是这么做的。

### 声明宏的局限

- 错误信息指向宏调用处，且常常不友好（"no rules expected the token"）。
- 不能做复杂的语法分析（比如条件检查字段是否存在）——需要过程宏。
- 不能生成新的标识符（拼接名字要 `paste`）。
- 递归深度、编译时间。
- IDE 对宏内部的补全支持有限。

---

## 20.5.3 调试宏

| 工具 | 做什么 | 可用性 |
|---|---|---|
| `cargo expand`（crate：`cargo-expand`） | 展开整个 crate 的宏并漂亮打印 | 需要 `cargo install cargo-expand`，内部调用 nightly 的 `-Zunpretty=expanded` |
| `cargo rustc -- -Zunpretty=expanded` | rustc 自带的展开输出 | **nightly 才允许**（本机验证见下） |
| rust-analyzer："Expand macro recursively" | 编辑器里右键/命令面板展开选中的宏 | 稳定，推荐日常使用 |
| `trace_macros!(true);` | 打印每次宏匹配/递归 | nightly（`#![feature(trace_macros)]`） |
| `log_syntax!(...)` | 编译期打印 token | nightly |
| `compile_error!("...")` | 触发自定义编译错误（宏里用来报"不支持的输入"） | 稳定 |
| `-Zmacro-backtrace` | 错误信息里显示宏展开栈 | nightly |
| `stringify!(...)`、`dbg!` | 把 token 变成字符串，在宏里临时探查 | 稳定 |

### 在稳定版编译器上查看展开

这台机器是 Homebrew 的 Rust 1.97.1（stable），直接传 `-Zunpretty` 会被拒绝：

```text
$ cargo rustc -p macro-demo --bin macro-demo -- -Zunpretty=expanded
error: the option `Z` is only accepted on the nightly compiler

help: consider switching to a nightly toolchain: `rustup default nightly`
```

**可行的办法**：设置环境变量 `RUSTC_BOOTSTRAP=1`，让稳定版编译器放行 `-Z` 选项。这是**官方不推荐、仅用于调试**的取巧手段（它会让稳定版编译器接受不稳定特性），不要在发布构建里用。本机实测可用：

```text
RUSTC_BOOTSTRAP=1 cargo rustc -p macro-demo --bin macro-demo -- -Zunpretty=expanded
```

（输出 103 行，下面摘录 `#[derive(Describe)]` 与 `#[timed]` 的展开结果，见 20.6 过程宏一节。）

另外两条路：安装 rustup + nightly，然后 `cargo +nightly rustc -- -Zunpretty=expanded` 或 `cargo install cargo-expand && cargo expand`；或者直接在 rust-analyzer 里展开。

> ⚠️ 坑：展开结果是 **AST 的漂亮打印**，不是原始 token：`println!` 展开成 `::std::io::_print(format_args!(...))`，里面有 `format_args!` 内建宏的展开，读的时候抓重点就行。

---

## 20.5.4 标准库宏速查表

| 宏 | 作用 | 备注 |
|---|---|---|
| `println!` / `print!` / `eprintln!` / `eprint!` | 格式化输出到 stdout / stderr | 编译期检查格式串 |
| `format!` | 格式化成 `String` | |
| `format_args!` | 格式化成 `fmt::Arguments`（不分配） | 日志库底层 |
| `write!` / `writeln!` | 往实现了 `fmt::Write`/`io::Write` 的目标写 | 返回 `Result` |
| `vec!` | 创建 `Vec` | `vec![x; n]`、`vec![a, b]` |
| `assert!` / `assert_eq!` / `assert_ne!` | 断言（release 也检查） | |
| `debug_assert!` 系列 | 只在 debug 构建检查 | |
| `panic!` / `unreachable!` / `unimplemented!` / `todo!` | 各种 panic，返回类型 `!` | `todo!` 表示"还没写" |
| `dbg!` | 打印 `文件:行 表达式 = 值` 到 stderr 并**返回该值** | 取得所有权，要用引用 `dbg!(&x)` |
| `matches!` | 模式匹配成布尔 | [第 19 章](ch19-patterns.md) |
| `stringify!` | 把 token 变成字符串字面量 | 不求值 |
| `concat!` | 编译期拼接字面量 | 参数必须是字面量 |
| `include_str!` / `include_bytes!` / `include!` | 编译期把文件内容嵌进来（`&str` / `&[u8; N]` / 源码） | 路径相对当前**源文件** |
| `env!` / `option_env!` | 编译期读取环境变量 | `env!("CARGO_PKG_VERSION")` 取版本号 |
| `cfg!` | 条件编译判断，展开成 `true`/`false` | 对应属性 `#[cfg]` |
| `line!` / `column!` / `file!` / `module_path!` | 当前位置信息 | 日志/断言库用 |
| `compile_error!` | 触发编译错误 | 配合 `#[cfg]` 提示"不支持的平台" |
| `thread_local!` | 声明线程局部变量 | [第 16 章](ch16-concurrency.md) |
| `std::ptr::addr_of!` / `addr_of_mut!` | 取裸指针（现在可用 `&raw const`） | 见 [20.1](ch20-advanced-features.md) |
| `std::pin::pin!` | 在栈上固定一个值 | async |
| `try!` | 老版 `?`，已弃用，2018 起要写 `r#try!` | 看到它是古代代码 |

```rust
fn main() {
    println!("{}:{}:{}", file!(), line!(), column!()); // 输出: 文件路径:行号:列号（由调用位置决定）
    println!("{}", module_path!());                     // 输出: 你的 crate 名（rustdoc 测试里是 rust_out）
    println!("{}", stringify!(1 + 2 * 3));              // 输出: 1 + 2 * 3
    println!("{}", concat!("a", 1, true, 2.5));         // 输出: a1true2.5
    println!("{:?}", option_env!("DEFINITELY_NOT_SET")); // 输出: None
    println!("{}", cfg!(target_pointer_width = "64"));   // 输出: true

    let x = 5;
    let y = dbg!(x * 2) + 1; // stderr: [src/main.rs:N:13] x * 2 = 10
    println!("{y}");         // 输出: 11
}
```

`compile_error!` 常配合 `cfg`：

```rust
#[cfg(not(any(unix, windows)))]
compile_error!("这个 crate 只支持 unix 和 windows");

fn main() {
    println!("ok"); // 输出: ok
}
```

> 🔍 想不起名字时："打印变量并返回它"是 `dbg!`；"编译期把文件读进来"是 `include_str!`；"取 Cargo.toml 里的版本号"是 `env!("CARGO_PKG_VERSION")`；"把代码变成字符串"是 `stringify!`；"当前文件名/行号"是 `file!()` / `line!()`；"让编译失败并给出信息"是 `compile_error!`。

---

`trace_macros!` 的真实输出（用上面 `count!` 宏，`RUSTC_BOOTSTRAP=1 rustc` 编译 `count!(a b)`）：

```text
note: trace_macro
  = note: expanding `count! { a b }`
  = note: to `1usize + count! (b)`
  = note: expanding `count! { b }`
  = note: to `1usize + count! ()`
  = note: expanding `count! {  }`
  = note: to `0usize`
```

违反跟随限制的真实报错：

```text
error: `$x:expr` is followed by `$y:ident`, which is not allowed for `expr` fragments
 --> fs.rs:1:27
  |
1 | macro_rules! m { ($x:expr $y:ident) => {}; }
  |                           ^^^^^^^^ not allowed after `expr` fragments
```

---

## 20.5.5 用于从属性生成代码的过程宏（Procedural Macros for Generating Code from Attributes）

**过程宏（procedural macro）**：一个**普通的 Rust 函数**，输入是 `TokenStream`（代码的 token 序列），输出也是 `TokenStream`。编译器在编译期**运行**这个函数，把返回的 token 替换到调用处。声明宏是"模式匹配 + 模板"，过程宏是"任意 Rust 代码"，所以能做复杂分析、报精确的错误。

三种形态：

| 形态 | 调用写法 | 入口属性 | 函数签名 | 典型用途 |
|---|---|---|---|---|
| **派生宏** derive | `#[derive(Describe)]` | `#[proc_macro_derive(Describe, attributes(describe))]` | `fn(TokenStream) -> TokenStream` | 为 struct/enum **追加**一个 impl（不改原定义）。serde、thiserror、clap |
| **属性宏** attribute-like | `#[timed]` / `#[route(GET, "/")]` | `#[proc_macro_attribute]` | `fn(attr: TokenStream, item: TokenStream) -> TokenStream` | **改写**被修饰的条目。`#[tokio::main]`、`#[test]`、`#[async_trait]` |
| **函数式宏** function-like | `sql!(...)` | `#[proc_macro]` | `fn(TokenStream) -> TokenStream` | 自定义语法/DSL。`sqlx::query!`、`html!`、`json!` |

### 为什么必须是独立的 crate

过程宏要**先编译好、再被加载进编译器**去处理别的 crate，所以：

1. 过程宏必须放在 `[lib] proc-macro = true` 的专用 crate 里；
2. 这个 crate **只能导出宏**（不能导出普通函数/类型）；
3. 使用方是另一个 crate（本仓库：`macro-derive` 是宏，`macro-demo` 是使用方）。想让库同时导出宏和普通类型，惯例是拆成两个 crate：`foo`（API，`pub use foo_derive::Foo;` 重新导出）+ `foo_derive`（宏），例如 `serde` + `serde_derive`、`thiserror` + `thiserror-impl`。

### 三个工具 crate

| crate | 作用 |
|---|---|
| `proc_macro`（标准库自带） | `TokenStream`；**只能在过程宏 crate 里使用**，在单元测试里不能构造 |
| `proc-macro2` | `proc_macro` 的"可测试版"：同样的 API，但能在普通程序里用；`syn`/`quote` 都基于它 |
| `syn` | 把 `TokenStream` **解析**成语法树（`DeriveInput`、`ItemFn`、`Expr`……）。features：`full`（解析所有语法）、`derive`（只够 derive）、`extra-traits`（让语法树类型实现 `Debug`）、`visit`/`visit-mut`（遍历） |
| `quote` | `quote! { ... }` 写**生成的代码**，用 `#var` 插入变量，`#(#items),*` 重复 |

`macro-derive/Cargo.toml`（本仓库实际文件）：

```toml
[lib]
proc-macro = true

[dependencies]
syn = { version = "2", features = ["full"] }
quote = "1"
proc-macro2 = "1"
```

### 例 1：派生宏 `#[derive(Describe)]`

目标：为带具名字段的结构体生成 `describe()`（类型名 + 字段清单）和 `FIELD_NAMES` 常量，支持辅助属性 `#[describe(skip)]` 与 `#[describe(rename = "别名")]`。

入口函数只做三件事：**解析 → 展开 → 错误转成编译错误**：

```rust,ignore
// macro-derive/src/lib.rs（节选；完整代码已在 macro-demo 中编译运行验证）
#[proc_macro_derive(Describe, attributes(describe))]
//                  ^^^^^^^^ 宏名      ^^^^^^^^^^^^^^^^^^^^^^ 声明辅助属性 #[describe(..)]，否则会 "cannot find attribute"
pub fn derive_describe(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand_describe(&input) {
        Ok(ts) => ts.into(),
        // 错误变成 compile_error!，编译器把红线画在 syn::Error 带的 span 上
        Err(e) => e.to_compile_error().into(),
    }
}
```

核心逻辑：

```rust,ignore
fn expand_describe(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;
    let fields = match &input.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(f) => &f.named,
            _ => {
                return Err(syn::Error::new_spanned(&input.ident, "Describe 目前只支持具名字段的结构体"));
            }
        },
        Data::Enum(e) => return Err(syn::Error::new(e.enum_token.span, "Describe 不支持 enum")),
        Data::Union(u) => return Err(syn::Error::new(u.union_token.span, "Describe 不支持 union")),
    };

    let mut lines = Vec::new();
    let mut names = Vec::new();
    for f in fields {
        let ident = f.ident.as_ref().unwrap();
        let ty = f.ty.to_token_stream().to_string().replace(' ', "");
        let mut skip = false;
        let mut shown = ident.to_string();
        // 解析辅助属性 #[describe(skip, rename = "x")]
        for attr in f.attrs.iter().filter(|a| a.path().is_ident("describe")) {
            let metas = attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
            for m in metas {
                match m {
                    Meta::Path(p) if p.is_ident("skip") => skip = true,
                    Meta::NameValue(nv) if nv.path.is_ident("rename") => { /* 取字符串字面量 */ }
                    other => return Err(syn::Error::new_spanned(other, "未知的 describe 选项")),
                }
            }
        }
        if skip { continue; }
        lines.push(format!("{shown}: {ty}"));
        names.push(shown);
    }
    let header = format!("{} {{ {} }}", name, lines.join(", "));
    let count = names.len();

    // 泛型要原样带上：impl<T: Bound> Foo<T>
    let (impl_g, ty_g, where_c) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_g #name #ty_g #where_c {
            pub fn describe() -> &'static str { #header }
            pub const FIELD_NAMES: [&'static str; #count] = [ #( #names ),* ];
        }
    })
}
```

要点：

- `parse_macro_input!(input as DeriveInput)`：解析失败时自动返回编译错误，不需要手写。
- `#[proc_macro_derive(Name, attributes(helper))]`：**辅助属性**必须在这里声明，否则用户写 `#[describe(...)]` 会报 "cannot find attribute `describe` in this scope"。
- 派生宏**只追加**代码，不改动原结构体（辅助属性会保留在原结构体上，下面的展开结果里可以看到）。
- 泛型：用 `split_for_impl()` 一次拿到 `impl<..>`、`Type<..>`、`where ..` 三段，原样插入模板。写 `impl #name {` 会让带泛型的类型编译失败。
- `quote!` 里 `#header`、`#count` 插入变量（需实现 `ToTokens`）；`#( #names ),*` 重复插入，`names` 是 `Vec<String>`，每项变成字符串字面量。

**使用**（`macro-demo/src/main.rs`）：

```rust,ignore
use macro_derive::{Describe, sql, timed};

#[derive(Describe)]
struct Person {
    name: String,
    age: u8,
    #[describe(skip)]
    secret: String,
    #[describe(rename = "昵称")]
    nick: Option<String>,
}

#[derive(Describe)]
struct Wrapper<T: Clone> {
    inner: Vec<T>,
}

fn main() {
    println!("{}", Person::describe());
    println!("字段名: {:?}", Person::FIELD_NAMES);
    println!("{}", Wrapper::<i32>::describe());
}
```

**真实展开结果**（`RUSTC_BOOTSTRAP=1 cargo rustc -p macro-demo --bin macro-demo -- -Zunpretty=expanded` 摘录）：

```rust,ignore
#[allow(dead_code)]
struct Person {
    name: String,
    age: u8,
    #[describe(skip)]
    secret: String,
    #[describe(rename = "昵称")]
    nick: Option<String>,
}
impl Person {
    #[doc = r" 由 #[derive(Describe)] 生成"]
    pub fn describe() -> &'static str {
        "Person { name: String, age: u8, 昵称: Option<String> }"
    }
    #[doc = r" 参与描述的字段名"]
    pub const FIELD_NAMES: [&'static str; 3usize] = ["name", "age", "昵称"];
}

impl<T: Clone> Wrapper<T> {
    pub fn describe() -> &'static str { "Wrapper { inner: Vec<T> }" }
    pub const FIELD_NAMES: [&'static str; 1usize] = ["inner"];
}
```

### 例 2：属性宏 `#[timed]`

属性宏拿到**两份**输入：`attr`（括号里的参数，`#[timed("标签")]` 的 `"标签"`；没有参数就是空）和 `item`（被修饰的整个函数）。返回的 token **替换**原函数：

```rust,ignore
#[proc_macro_attribute]
pub fn timed(attr: TokenStream, item: TokenStream) -> TokenStream {
    let label: Option<LitStr> = if attr.is_empty() { None } else { Some(parse_macro_input!(attr as LitStr)) };
    let func = parse_macro_input!(item as ItemFn);
    if func.sig.asyncness.is_some() {
        return syn::Error::new_spanned(func.sig.asyncness, "#[timed] 暂不支持 async fn")
            .to_compile_error()
            .into();
    }
    let ItemFn { attrs, vis, sig, block, .. } = func;
    let label = label.map(|l| l.value()).unwrap_or_else(|| sig.ident.to_string());
    quote! {
        #(#attrs)*
        #vis #sig {
            let __start = ::std::time::Instant::now();
            // 用闭包包住原函数体，这样 `return` 也能被计时
            let __result = (|| #block)();
            ::std::println!("[timed] {} 用时 {:?}", #label, __start.elapsed());
            __result
        }
    }
    .into()
}
```

使用与展开：

```rust,ignore
#[timed]
fn sum_to(n: u64) -> u64 { (1..=n).sum() }

#[timed("带标签的函数")]
fn early_return(x: i32) -> i32 {
    if x < 0 { return 0; }
    x * 2
}
```

```rust,ignore
// 展开后（节选）
fn early_return(x: i32) -> i32 {
    let __start = ::std::time::Instant::now();
    let __result = (|| { if x < 0 { return 0; } x * 2 })();
    {
        ::std::io::_print(format_args!("[timed] {0} 用时 {1:?}\n", "带标签的函数", __start.elapsed()));
    };
    __result
}
```

细节：

- **为什么用闭包 `(|| #block)()`**：原函数体里可能有 `return`，直接在后面追加"打印耗时"会被跳过；包进闭包后 `return` 只退出闭包。代价：函数体里的 `?` 在闭包里语义不变（返回类型由推断决定），但含 `.await`、借用 `self` 的复杂函数要更细致的处理。
- `__start`、`__result` 用 `__` 前缀，降低和用户变量冲突的可能。（过程宏默认**不卫生**；`quote!` 生成的标识符是 `Span::call_site()`，和用户代码同一作用域。要卫生用 `Span::mixed_site()`。）
- 路径一律用 `::std::...` 绝对路径。
- 保留原有属性 `#(#attrs)*` 和可见性 `#vis`，否则会吃掉用户写的 `#[inline]`、`pub`。

### 例 3：函数式宏 `sql!`

函数式宏的输入是括号里的任意 token，自己决定怎么解析。`syn` 提供 `Parse` trait：

```rust,ignore
struct SqlQuery {
    cols: Vec<Ident>,
    table: Ident,
    filter: Option<(Ident, Lit)>,
}

fn keyword(input: ParseStream, kw: &str) -> syn::Result<()> {
    // `where` 是 Rust 保留字，普通 Ident::parse 会拒绝，要用 IdentExt::parse_any
    let id = Ident::parse_any(input)?;
    if id.to_string().eq_ignore_ascii_case(kw) {
        Ok(())
    } else {
        Err(syn::Error::new(id.span(), format!("这里应该是关键字 `{kw}`")))
    }
}

impl Parse for SqlQuery {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        keyword(input, "select")?;
        let cols = Punctuated::<Ident, Token![,]>::parse_separated_nonempty(input)?
            .into_iter().collect::<Vec<_>>();
        keyword(input, "from")?;
        let table: Ident = input.parse()?;
        let filter = if input.is_empty() {
            None
        } else {
            keyword(input, "where")?;
            let col: Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            let lit: Lit = input.parse()?;
            Some((col, lit))
        };
        if !input.is_empty() {
            return Err(input.error("多余的内容"));
        }
        Ok(SqlQuery { cols, table, filter })
    }
}

#[proc_macro]
pub fn sql(input: TokenStream) -> TokenStream {
    let q = parse_macro_input!(input as SqlQuery);
    let text = q.render();
    quote!(#text).into()
}
```

> ⚠️ 坑：我第一次写时直接 `let id: Ident = input.parse()?;`，调用 `sql!(select a from t where n = 42)` 时报 `expected identifier, found keyword `where``——因为 `where` 是 Rust 保留字，`Ident` 的普通解析会拒绝它。解决：`use syn::ext::IdentExt;` 再用 `Ident::parse_any`。（这一条是写本章时真实踩到的。）

### 运行结果

`cargo run -p macro-demo` 实际输出（计时部分每次不同）：

```text
== 1. 派生宏 Describe ==
Person { name: String, age: u8, 昵称: Option<String> }
字段名: ["name", "age", "昵称"]
Wrapper { inner: Vec<T> }
== 2. 属性宏 #[timed] ==
[timed] sum_to 用时 14.873417ms
sum_to(1_000_000) = 500000500000
[timed] 带标签的函数 用时 42ns
early_return(-5) = 0
== 3. 函数式宏 sql! ==
SELECT name, age FROM users
SELECT id FROM orders WHERE status = 'paid'
SELECT a FROM t WHERE n = 42
```

### 错误报告：`syn::Error` 与 span

过程宏里**不要 `panic!`**（编译器会报 "proc macro panicked"，信息粗糙）。用 `syn::Error::new(span, msg)`，再 `.to_compile_error()`：它生成一个 `compile_error!("...")` 调用，且 **span 决定红线画在哪**。本仓库实测：

```text
error: 这里应该是关键字 `from`
 --> src/main.rs:2:42
  |
2 | fn main() { println!("{}", sql!(select a form t)); }
  |                                          ^^^^

error: Describe 不支持 enum
 --> src/main.rs:3:1
  |
3 | enum E { A }
  | ^^^^

error: 未知的 describe 选项
 --> src/main.rs:3:23
  |
3 | struct S { #[describe(foo)] a: u8 }
  |                       ^^^

error: #[timed] 暂不支持 async fn
 --> src/main.rs:3:1
  |
3 | async fn f() {}
  | ^^^^^
```

对应触发代码：`sql!(select a form t)`；`#[derive(Describe)] enum E { A }`；`#[describe(foo)] a: u8`；`#[timed] async fn f() {}`。

常见 span 选择：`syn::Error::new_spanned(&node, msg)`（`node` 可以是任意实现 `ToTokens` 的语法节点，span 覆盖整个节点）；`Error::new(token.span(), msg)`；`input.error(msg)`（在 `Parse` 里，指向当前位置）。收集多个错误时用 `err.combine(other)`，一次报全。

> 🛠️ 社区实践：
> - `darling`：用 `#[derive(FromDeriveInput, FromField)]` 声明式地解析宏属性（`#[describe(skip, rename = "x")]` 这种），省去手写 `Meta` 解析；
> - `proc-macro-error2`：`abort!` / `emit_error!`，更方便地报错；
> - `trybuild`：给宏写**编译失败测试**，对比期望的错误信息（`tests/ui/*.rs` + `*.stderr`）；
> - `macrotest` / `cargo expand` 做展开快照测试；
> - `syn` 的 `extra-traits` feature 能 `println!("{:#?}", input)` 查看语法树，调试解析逻辑时极其有用。

### 常见过程宏 crate 是怎么工作的

| crate / 宏 | 类型 | 概念上做了什么 |
|---|---|---|
| `#[derive(Serialize, Deserialize)]`（serde） | 派生 | 读结构体字段与 `#[serde(rename, skip, default, ...)]` 属性，生成 `impl Serialize for T`（调用 `serializer.serialize_struct` 并逐字段 `serialize_field`）。`Deserialize` 则生成一个访问者（Visitor）按字段名分派 |
| `#[derive(Error)]`（thiserror） | 派生 | 读 `#[error("...")]`、`#[from]`、`#[source]`，生成 `impl Display`、`impl Error`、`impl From<Source>` |
| `#[derive(Parser)]`（clap derive） | 派生 | 读字段名/类型/文档注释，生成命令行参数定义 + 解析代码，`Cli::parse()` 即可 |
| `#[derive(Debug, Clone, PartialEq, ...)]` | 派生（标准库内置） | 逐字段生成 `fmt::Formatter::debug_struct`、逐字段 clone、逐字段比较 |
| `#[tokio::main]` | 属性 | 见下 |
| `#[async_trait]` | 属性 | trait 里的 `async fn` 改写成返回 `Pin<Box<dyn Future + Send + '_>>`（1.75 起 trait 里可以直接写 `async fn`，静态分派场景不再需要它，但 `dyn Trait` 仍需要） |
| `#[tracing::instrument]` | 属性 | 在函数入口开一个 span，参数自动记录为字段 |
| `#[test]` | 属性（编译器内置） | 把函数登记到测试收集器 |
| `sqlx::query!("SELECT ...")` | 函数式 | **编译期连接数据库**检查 SQL 与列类型，生成强类型结构 |
| `serde_json::json!({...})` | 声明宏 | 用 tt-muncher 解析 JSON 字面量语法 |

**`#[tokio::main]` 在概念上展开成什么**：

```rust,ignore
// 你写的
#[tokio::main]
async fn main() {
    println!("hello");
}

// 宏展开后（概念上，细节随版本不同）
fn main() {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            println!("hello");
        })
}
```

就是**属性宏改写函数**：去掉 `async`，把原函数体包进 `async { }` 块交给运行时 `block_on`。这就是为什么你能在 `async fn main` 里写 `.await` 而 `main` 本身的签名不被标准库支持。完整示例见 [第 17 章](ch17-async.md)。

### 声明宏 vs 过程宏：怎么选

| | `macro_rules!` | 过程宏 |
|---|---|---|
| 定义位置 | 任何地方，当前文件即可 | **必须**单独的 `proc-macro` crate |
| 写法 | 模式匹配 + 模板 | 普通 Rust 代码（`syn`+`quote`） |
| 能为类型生成 `impl`（derive） | 否 | 是 |
| 能读取结构体字段、属性 | 否 | 是 |
| 报错质量 | 弱（"no rules expected"） | 强（自定义文本 + 精确 span） |
| 编译时间 | 低 | 高（要先编 `syn`，全特性约几秒到十几秒） |
| 适合 | 简单样板、小 DSL、`vec!` 式变参 | 派生、属性改写、复杂 DSL、需要校验 |

经验：**先试声明宏；需要看结构体字段、需要精细报错、需要 derive 时才上过程宏。**

> 🧠 对比 Swift 宏：
> - Swift 的 `@attached(member)`/`@attached(extension)` ≈ Rust 派生宏；`@freestanding(expression)`（`#stringify`、`#Predicate`）≈ 函数式宏；
> - 两者都在编译期把语法树变成新语法树；Swift 宏在**沙盒进程**里运行，Rust 过程宏**不沙盒**（能读文件、联网——`sqlx::query!` 就靠这个，所以 build 时要注意供应链安全）；
> - Swift 宏必须通过 SwiftPM 声明为 macro 目标，Rust 是专用 crate。

---

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 定义声明宏 | `macro_rules! name { (matcher) => { body }; }` | 20.5.2 |
| 捕获表达式/标识符/类型 | `$x:expr` / `$i:ident` / `$t:ty` | 片段说明符 |
| 重复 0+ / 1+ / 0-1 次 | `$(...),*` / `$(...),+` / `$(...)?` | 重复 |
| 允许尾逗号 | `$(,)?` | 重复 |
| 转发剩余 token | `$($rest:tt)*` | 递归 |
| 宏内辅助规则 | `(@helper ...) => {...}` | 内部规则 |
| 导出宏 / 引用自家 crate | `#[macro_export]` / `$crate::path` | 作用域与导出 |
| 查看展开 | `cargo expand`；`RUSTC_BOOTSTRAP=1 cargo rustc -- -Zunpretty=expanded` | 20.5.3 |
| 宏里报错 | `compile_error!("..")` / `syn::Error::to_compile_error()` | 错误报告 |
| 派生宏入口 | `#[proc_macro_derive(Name, attributes(helper))]` | 例 1 |
| 属性宏入口 | `#[proc_macro_attribute] fn(attr, item)` | 例 2 |
| 函数式宏入口 | `#[proc_macro] fn(input)` | 例 3 |
| 解析输入 | `parse_macro_input!(ts as DeriveInput)` | 例 1 |
| 生成代码 | `quote! { impl #name { ... } }` | 例 1 |
| 泛型类型的 impl | `let (g, t, w) = generics.split_for_impl();` | 例 1 |
| 带参数、跨 crate 打包 | 两个 crate：`foo` + `foo_derive` | 为什么必须独立 crate |

## 常见编译错误

| 错误 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| `no rules expected the token` | 没有规则匹配调用 | `my_vec![1, 2,, 3]` | 检查调用/补规则 |
| `` `$x:expr` is followed by `$y:ident`, which is not allowed for `expr` fragments`` | 违反跟随限制 | `($x:expr $y:ident)` | 在中间加 `,`/`;`/`=>` |
| `cannot find macro `x` in this scope` | 宏定义在调用之后 / 没导入 | 先调用后 `macro_rules!` | 移动定义；`#[macro_use]`/`use crate::x` |
| E0425 `cannot find value` + hygiene 提示 | 宏内局部变量对外不可见 | 宏里 `let a = 1;` 外面用 `a` | 让调用者传入标识符 |
| `recursion limit reached while expanding` | 宏递归太深 | 长列表的 `count!` | `#![recursion_limit = "512"]` 或改算法 |
| `proc-macro derive produced unparsable tokens` | 生成的代码有语法错误 | `quote!` 拼错 | `cargo expand` 看生成结果 |
| `cannot find attribute `describe` in this scope` | 没在 `attributes(...)` 里声明辅助属性 | 缺 `attributes(describe)` | 补上 |
| `proc-macro derive panicked` | 宏里 `panic!`/`unwrap` | 对输入做 `.unwrap()` | 改成 `syn::Result` + `to_compile_error` |
| `` `proc-macro` crate types currently cannot export any items other than functions tagged with `#[proc_macro]`...`` | 在 proc-macro crate 里导出了普通项 | `pub struct X;` | 移到别的 crate |
| E0658 / `the option Z is only accepted on the nightly compiler` | 用了 nightly 选项 | `-Zunpretty=expanded` | 换 nightly 或 `RUSTC_BOOTSTRAP=1`（仅调试） |

## 动手实验

1. `cargo run -p lab --bin c20_macro_rules`：把 `my_vec![1, 2, 3,]` 改成 `my_vec![1, 2,, 3]`，读 `no rules expected` 报错。
2. 同一个程序里加 `macro_rules! square { ($x:expr) => { $x * $x }; }`，调用 `square!(1 + 2)`，验证结果是 9（不是 5）。
3. 在 `c20_macro_rules.rs` 里新写一个 `min_of!`（参照 `max_of!`），再写 `bitflags` 简化版：`flags! { A = 1, B = 2 }` 生成一个 `enum` 与 `fn bits(&self) -> u32`。
4. `cargo run -p macro-demo`；把 `sql!` 里的 `from` 改成 `form`，对照本章的真实报错；给 `#[derive(Describe)]` 的字段加 `#[describe(foo)]`。
5. 给 `macro-derive` 的 `Describe` 加一个选项 `#[describe(prefix = "x_")]`（struct 级别属性），所有字段名加前缀（练习：解析 `input.attrs`）。
6. 在本机用 `RUSTC_BOOTSTRAP=1 cargo rustc -p macro-demo --bin macro-demo -- -Zunpretty=expanded` 查看展开；然后装 `cargo-expand` 比较两者输出。
7. 给 `#[timed]` 增加对 `async fn` 的支持（提示：把原函数体包进 `async { ... }.await`，计时跨越 await）。

## 自测题

<details>
<summary>1. 声明宏的 <code>$x:expr</code> 和 <code>$x:tt</code> 有什么区别？什么时候选 tt？</summary>

`expr` 把一整个表达式解析成不可再拆的整体；`tt` 只吃一个 token tree（单个 token 或一对括号及其内容）。想"原样转发"剩余输入或自己逐个 token 解析（tt-muncher）时用 `tt`。
</details>

<details>
<summary>2. 宏的"卫生性"保护什么？不保护什么？</summary>

保护局部变量与标签：宏内部的 `let a` 不会与调用处的 `a` 冲突。不保护 item（函数、结构体、模块等）。
</details>

<details>
<summary>3. 为什么导出宏里要写 <code>$crate::foo</code>，并用 <code>::std::...</code>？</summary>

使用者可能没有导入你的模块、或自己定义了同名的 `std`/`Vec`。`$crate` 展开成定义宏的 crate 根；`::std` 以全局根开头，避免被本地名字遮蔽。
</details>

<details>
<summary>4. 为什么过程宏必须在单独的 crate 里？</summary>

编译器要先把它编译成动态库并加载，才能用它处理别的 crate 的代码；所以 crate 类型是 `proc-macro`，且只能导出宏。
</details>

<details>
<summary>5. 派生宏能修改被派生的结构体吗？</summary>

不能。它只能**追加**新的 item（通常是 `impl`）。要改写原条目需要属性宏。
</details>

<details>
<summary>6. <code>#[proc_macro_derive(Describe, attributes(describe))]</code> 里的 <code>attributes(...)</code> 是做什么的？</summary>

声明"辅助属性"。没有它，用户在字段上写 `#[describe(...)]` 会报 "cannot find attribute"。
</details>

<details>
<summary>7. 过程宏里怎样报错才有好的体验？</summary>

返回 `syn::Error::new_spanned(node, msg).to_compile_error()`，让编译器在用户代码对应位置画出红线；不要 `panic!`。
</details>

<details>
<summary>8. <code>quote!</code> 里 <code>#var</code> 和 <code>#(#items),*</code> 分别是什么？</summary>

`#var` 插入单个实现了 `ToTokens` 的变量；`#(#items),*` 对可迭代的 `items` 逐项插入，项之间用逗号分隔。
</details>

<details>
<summary>9. <code>#[tokio::main]</code> 属性宏做了什么？</summary>

去掉函数的 `async`，生成同名同参的普通 `fn main`，里面构建 tokio 运行时并 `block_on(async { 原函数体 })`。
</details>

<details>
<summary>10. 在稳定版编译器上怎么临时看到宏展开？</summary>

`RUSTC_BOOTSTRAP=1 cargo rustc -- -Zunpretty=expanded`（仅调试用的取巧手段），或装 `cargo-expand`（内部需要 nightly），或用 rust-analyzer 的展开命令。
</details>

## 关键词索引

- `$crate` → 作用域与导出
- `#[macro_export]`、`#[macro_use]` → 作用域与导出
- `#[proc_macro]`、`#[proc_macro_attribute]`、`#[proc_macro_derive]` → 20.5.5
- `attributes(...)`（派生宏辅助属性）→ 例 1
- `cargo expand`、`-Zunpretty=expanded`、`RUSTC_BOOTSTRAP` → 20.5.3
- `compile_error!` → 20.5.3 / 速查
- `darling`、`proc-macro-error2`、`trybuild` → 错误报告
- `dbg!`、`stringify!`、`concat!`、`include_str!`、`env!`、`cfg!`、`line!` → 20.5.4
- `Ident::parse_any`（`IdentExt`）→ 例 3
- `log_syntax!`、`trace_macros!` → 20.5.3
- `macro_rules!` → 20.5.2
- `parse_macro_input!`、`DeriveInput`、`ItemFn`、`Punctuated`、`ParseStream` → 20.5.5
- `paste` crate → 声明宏
- `proc-macro2`、`syn`、`quote`、`TokenStream` → 20.5.5
- `quote!`、`format_ident!`、`quote_spanned!` → 20.5.5
- `split_for_impl` → 例 1
- `syn::Error`、`to_compile_error` → 错误报告
- 片段说明符 `expr ident ty tt pat pat_param literal block stmt item path lifetime vis meta` → 20.5.2
- 重复 `*` `+` `?` → 20.5.2
- 卫生性（hygiene）→ 20.5.2
- 内部规则 `@name` → 20.5.2
- tt-muncher → 20.5.2

## 扩展阅读

- 官方：[ch20-05 宏](https://doc.rust-lang.org/book/ch20-05-macros.html)、[Reference: Macros By Example](https://doc.rust-lang.org/reference/macros-by-example.html)、[Reference: Procedural Macros](https://doc.rust-lang.org/reference/procedural-macros.html)、[std 宏列表](https://doc.rust-lang.org/std/#macros)
- 书：[The Little Book of Rust Macros](https://veykril.github.io/tlborm/)（声明宏的权威指南）
- crate：[syn](https://docs.rs/syn)、[quote](https://docs.rs/quote)、[proc-macro2](https://docs.rs/proc-macro2)、[darling](https://docs.rs/darling)、[trybuild](https://docs.rs/trybuild)、[cargo-expand](https://github.com/dtolnay/cargo-expand)、[paste](https://docs.rs/paste)、[serde_derive](https://github.com/serde-rs/serde/tree/master/serde_derive)（读真实派生宏的最佳样本）
- dtolnay 的 [proc-macro-workshop](https://github.com/dtolnay/proc-macro-workshop)：5 个循序渐进的过程宏练习（derive Builder、`seq!`、`#[sorted]` 等）
- Swift 对照：[SE-0382 Expression Macros](https://github.com/swiftlang/swift-evolution/blob/main/proposals/0382-expression-macros.md)
