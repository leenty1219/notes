# 语法速查（Syntax Cheat Sheet）

本页按语法结构分组。每一行给出写法、含义，以及可以翻阅的章节。章节链接指向 `docs/` 下对应的文件。

- 忘了某个写法的名字？先看 [cheat-04-i-remember-there-is.md](cheat-04-i-remember-there-is.md)。
- 每个分组末尾的代码块都是完整的文档测试，可以用 `rustdoc --edition 2024 --test docs/cheat-01-syntax.md` 检查。

## 变量与常量（Variables and Constants）

| 写法 | 含义 | 见哪一节 |
| --- | --- | --- |
| `let x = 5;` | 不可变绑定，之后不能再赋值 | [ch03 §3.1](ch03-common-concepts.md) |
| `let mut x = 5;` | 可变绑定，允许 `x = 6;` 或 `x += 1;` | [ch03 §3.1](ch03-common-concepts.md) |
| `let x = x + 1;` | 遮蔽（shadowing）：新建同名变量，类型可以变 | [ch03 §3.1 遮蔽](ch03-common-concepts.md) |
| `let x: u8;`，之后 `x = 1;` | 先声明后赋值（延迟初始化），使用前必须赋值 | [ch03 §3.1](ch03-common-concepts.md) |
| `const MAX: u32 = 100;` | 编译期常量，必须写类型，每次使用都会内联 | [ch03 §3.1 常量](ch03-common-concepts.md) |
| `static NAME: &str = "x";` | 全局静态变量，有固定地址 | [ch03 §3.1](ch03-common-concepts.md) |
| `static C: AtomicU32 = AtomicU32::new(0);` | 多线程安全的全局计数器 | [ch16 原子类型](ch16-concurrency.md) |
| `static mut X: i32 = 0;` | 可变全局变量，读写都需要 `unsafe`，尽量避免 | [ch20 §20.1 可变静态变量](ch20-advanced-features.md) |
| `let _ = expr;` | 丢弃结果；对已有变量写 `let _ = x;` 不会移动 `x` | [ch04 补充：Drop](ch04-ownership.md) |
| `let _x = expr;` | 有名字但暂不使用，值会活到作用域结束 | [ch04 补充：Drop](ch04-ownership.md) |

```rust
fn main() {
    let x = 5;
    let mut total = 1;
    total += x;
    let x = x as f64 * 2.0; // 遮蔽：同名新变量，类型从 i32 变成 f64
    let (a, b): (u8, char) = (1, 'z');
    let arr: [i32; 3] = [0; 3];
    assert_eq!(total, 6);
    assert_eq!(x, 10.0);
    assert_eq!((a, b, arr), (1, 'z', [0, 0, 0]));

    let later: i32;
    later = 9; // 先声明后赋值
    assert_eq!(later, 9);
}
```

## 类型（Types）

| 写法 | 含义 | 见哪一节 |
| --- | --- | --- |
| `i8`..`i128`、`u8`..`u128`、`isize`、`usize` | 整数类型；下标和长度用 `usize` | [ch03 §3.2 整数类型](ch03-common-concepts.md) |
| `f32`、`f64` | 浮点类型，默认 `f64` | [ch03 §3.2 浮点类型](ch03-common-concepts.md) |
| `bool`、`char` | 布尔（1 字节）；`char` 是 Unicode 标量值（4 字节） | [ch03 §3.2 布尔与字符](ch03-common-concepts.md) |
| `(i32, f64)`、`()` | 元组；`()` 是单元类型，表示“没有有意义的值” | [ch03 §3.2 元组](ch03-common-concepts.md) |
| `[i32; 3]` | 固定长度数组，长度是类型的一部分 | [ch03 §3.2 数组](ch03-common-concepts.md) |
| `&[i32]` | 切片，借用一段连续元素，长度运行时才知道 | [ch04 §4.3 切片](ch04-ownership.md) |
| `&str`、`String` | 借用的字符串切片；拥有的可增长字符串 | [ch04 §4.3](ch04-ownership.md)、[ch08 §8.2](ch08-collections.md) |
| `Vec<T>` | 堆上可增长的数组 | [ch08 §8.1](ch08-collections.md) |
| `Option<T>`、`Result<T, E>` | 可能没有值；可能失败的枚举 | [ch06 §6.1](ch06-enums-and-match.md)、[ch09 §9.2](ch09-error-handling.md) |
| `Box<T>`、`Rc<T>`、`Arc<T>` | 堆指针；单线程共享；多线程共享 | [ch15 §15.1](ch15-smart-pointers.md)、[ch16](ch16-concurrency.md) |
| `fn(i32) -> i32` | 函数指针类型，可接受不捕获环境的函数和闭包 | [ch13 §13.1.8](ch13-closures-iterators.md) |
| `!` | never 类型，表示永不返回 | [ch03 §3.3 `!`](ch03-common-concepts.md) |
| `dyn Trait` | trait 对象，只能放在指针后面，如 `Box<dyn Trait>` | [ch10-traits trait 对象](ch10-traits.md)、[ch15 §15.1](ch15-smart-pointers.md) |
| `impl Trait` | 不写具体类型名，只说明它实现了哪个 trait | [ch10-traits 把 trait 用作参数](ch10-traits.md) |

```rust
fn main() {
    let small: u8 = 255;
    let big: u128 = u128::MAX;
    let t: (i32, f64, char) = (1, 2.5, 'c');
    let arr: [u8; 4] = [1, 2, 3, 4];
    let slice: &[u8] = &arr[1..3];
    let b: bool = small > 100;
    assert_eq!(small, 255);
    assert!(big > 0);
    assert_eq!(t.0, 1);
    assert_eq!(slice, &[2, 3]);
    assert!(b);
}
```

## 字面量（Literals）

| 写法 | 含义 | 见哪一节 |
| --- | --- | --- |
| `1_000_000` | 数字中间可以加下划线 | [ch03 §3.2 整数字面量](ch03-common-concepts.md) |
| `0xff`、`0o77`、`0b1010` | 十六进制、八进制、二进制 | [ch03 §3.2 整数字面量](ch03-common-concepts.md) |
| `1u8`、`2.5f32` | 带类型后缀 | [ch03 §3.2 整数字面量](ch03-common-concepts.md) |
| `b'A'` | 字节字面量，类型是 `u8` | [ch03 §3.2 整数字面量](ch03-common-concepts.md) |
| `"a\n\u{1F600}"` | 字符串字面量，支持转义 | [ch08 §8.2.9 字符串字面量](ch08-collections.md) |
| `r"..."`、`r#"..."#` | 原始字符串，不处理转义，`#` 可用来包住内部的引号 | [ch08 §8.2.9 字符串字面量](ch08-collections.md) |
| `b"abc"` | 字节串，类型是 `&[u8; 3]` | [ch08 §8.2.7 字节串字面量](ch08-collections.md) |
| `c"hi"` | C 字符串字面量，类型是 `&CStr` | [ch20 §20.1 extern 与字符串](ch20-advanced-features.md) |
| `'\u{263A}'` | 字符字面量，类型是 `char` | [ch03 §3.2 字符](ch03-common-concepts.md) |

```rust
fn main() {
    assert_eq!(1_000_000, 1000000);
    assert_eq!(0xff, 255);
    assert_eq!(0b1010, 10);
    assert_eq!(b'A', 65u8);
    assert_eq!(r"a\nb", "a\\nb");
    assert_eq!(r#"say "hi""#, "say \"hi\"");
    assert_eq!(b"ab", &[97u8, 98]);
    assert_eq!('\u{263A}'.len_utf8(), 3);
}
```

## 运算符（Operators）

| 写法 | 含义 | 见哪一节 |
| --- | --- | --- |
| `+ - * / %` | 算术。整数除法向零截断；溢出在 debug 构建中 panic | [ch03 §3.2 数值运算](ch03-common-concepts.md) |
| `a.wrapping_add(b)`、`checked_add`、`saturating_add`、`overflowing_add` | 显式选择溢出行为：回绕、返回 `None`、卡在边界、返回标志 | [ch03 §3.2 整数溢出](ch03-common-concepts.md) |
| `== != < <= > >=` | 比较，需要 `PartialEq` 或 `PartialOrd` | [ch10-traits 标准库 trait](ch10-traits.md) |
| `&&`、`\|\|`、`!` | 逻辑运算，`&&` 和 `\|\|` 短路求值 | [ch03 §3.2 数值运算](ch03-common-concepts.md) |
| `& \| ^ << >>` | 位运算 | [ch03 §3.2 数值运算](ch03-common-concepts.md) |
| `x as u8` | 显式类型转换；整数截断，浮点转整数饱和 | [ch03 §3.2 类型转换](ch03-common-concepts.md) |
| `u8::try_from(x)`、`i64::from(x)` | 可能失败的转换 / 不会失败的转换 | [ch03 §3.2 类型转换](ch03-common-concepts.md) |
| `a..b`、`a..=b`、`..`、`a..` | 区间：半开、闭区间、全部、从 `a` 起 | [ch03 §3.5 区间](ch03-common-concepts.md) |
| `x?` | 出错则提前返回 `Err` 或 `None`，否则取出值 | [ch09 §9.2.6](ch09-error-handling.md) |
| `&x`、`&mut x`、`*r` | 借用、可变借用、解引用 | [ch04 §4.2](ch04-ownership.md) |
| `x.field`、`x.method()`、`Type::func()` | 字段、方法、关联函数 | [ch05 §5.3](ch05-structs.md) |

```rust
fn main() {
    assert_eq!(7 / 2, 3);
    assert_eq!(-7 % 3, -1);
    assert_eq!(200u8.wrapping_add(100), 44);
    assert_eq!(200u8.checked_add(100), None);
    assert_eq!(200u8.saturating_add(100), 255);
    assert_eq!(300i32 as u8, 44);
    assert_eq!(u8::try_from(300i32).is_err(), true);
    assert_eq!(1 << 4 | 1, 17);
    let r: Vec<i32> = (1..=3).collect();
    assert_eq!(r, vec![1, 2, 3]);
}
```

## 函数与闭包（Functions and Closures）

| 写法 | 含义 | 见哪一节 |
| --- | --- | --- |
| `fn f(a: i32) -> i32 { a + 1 }` | 函数；最后一个不带分号的表达式是返回值 | [ch03 §3.3](ch03-common-concepts.md) |
| `return x;` | 提前返回 | [ch03 §3.3 返回值](ch03-common-concepts.md) |
| `fn f() -> !` | 永不返回的函数 | [ch03 §3.3 `!`](ch03-common-concepts.md) |
| `const fn f() -> u32` | 可在编译期求值的函数，函数体受限 | [ch20 §20.4](ch20-advanced-features.md) |
| `pub(crate) fn`、`pub(super) fn` | 限定可见范围的函数 | [ch07 §7.2](ch07-modules-and-packages.md) |
| `unsafe fn f()` | 调用方必须在 `unsafe` 块中调用它 | [ch20 §20.1](ch20-advanced-features.md) |
| `extern "C" fn f()` | 使用 C 调用约定，用于 FFI | [ch20 §20.1](ch20-advanced-features.md) |
| `async fn f()` | 异步函数，调用后得到一个 future | [ch17 §17.1](ch17-async.md) |
| `\|x\| x + 1` | 闭包（匿名函数），参数类型通常可推断 | [ch13 §13.1.1](ch13-closures-iterators.md) |
| `move \|x\| ...` | 闭包取得所捕获变量的所有权 | [ch13 §13.1.3](ch13-closures-iterators.md) |
| `F: Fn(i32) -> i32`、`FnMut`、`FnOnce` | 闭包的三种 trait：只读调用、可修改、只能调用一次 | [ch13 §13.1.4](ch13-closures-iterators.md) |
| `-> impl Fn(i32) -> i32` | 返回一种具体的闭包类型 | [ch13 §13.1.5](ch13-closures-iterators.md) |
| `-> Box<dyn Fn(i32) -> i32>` | 返回不同闭包之一，类型擦除 | [ch13 §13.1.5](ch13-closures-iterators.md) |
| `fn(i32) -> i32` 作参数 | 只接受函数指针，闭包不能捕获环境 | [ch13 §13.1.8](ch13-closures-iterators.md) |
| `.map(String::from)` | 把函数名直接当闭包用 | [ch13 §13.1.8](ch13-closures-iterators.md) |

```rust
fn add(a: i32, b: i32) -> i32 { a + b }
fn apply<F: Fn(i32) -> i32>(f: F, v: i32) -> i32 { f(v) }
fn make_adder(n: i32) -> impl Fn(i32) -> i32 { move |x| x + n }

fn main() {
    let k = 10;
    let plus_k = |x: i32| x + k; // 只读捕获 k
    assert_eq!(add(1, 2), 3);
    assert_eq!(apply(plus_k, 5), 15);
    assert_eq!(make_adder(3)(4), 7);
    let f: fn(i32, i32) -> i32 = add; // 函数指针
    assert_eq!(f(2, 2), 4);
    let words: Vec<String> = ["a", "b"].iter().copied().map(String::from).collect();
    assert_eq!(words, ["a", "b"]);
}
```

## 控制流（Control Flow）

| 写法 | 含义 | 见哪一节 |
| --- | --- | --- |
| `let x = if c { 1 } else { 2 };` | `if` 是表达式，两个分支类型必须相同 | [ch03 §3.5](ch03-common-concepts.md) |
| `if let Some(v) = x { }` | 只关心一种模式 | [ch06 §6.3](ch06-enums-and-match.md) |
| `let Some(v) = x else { return; };` | let-else：不匹配就执行 else，else 必须发散 | [ch06 §6.3](ch06-enums-and-match.md) |
| `if let A = a && cond { }` | let 链，edition 2024 中 1.88 起稳定 | [ch03 let 链](ch03-common-concepts.md)、[ch19 §19.5](ch19-patterns.md) |
| `match x { p => e, _ => e }` | 穷尽匹配，编译器检查所有情况 | [ch06 §6.2](ch06-enums-and-match.md) |
| `matches!(x, Some(1..=5))` | 只得到布尔结果 | [ch06 §6.2](ch06-enums-and-match.md) |
| `while let Some(x) = v.pop() { }` | 模式不再匹配时结束循环 | [ch06 §6.3](ch06-enums-and-match.md) |
| `for x in &v`、`for x in &mut v`、`for x in v` | 遍历：借用、可变借用、取得所有权 | [ch03 §3.5](ch03-common-concepts.md)、[ch13 §13.2.1](ch13-closures-iterators.md) |
| `loop { break 值; }` | 无限循环，`break` 可以带返回值 | [ch03 §3.5](ch03-common-concepts.md) |
| `'outer: for ... { break 'outer; }` | 循环标签，跳出外层循环 | [ch03 §3.5 循环标签](ch03-common-concepts.md) |
| `continue` | 直接进入下一轮迭代 | [ch03 §3.5](ch03-common-concepts.md) |
| `(0..n).rev()` | 倒序遍历区间 | [ch03 §3.5 区间](ch03-common-concepts.md) |

```rust
fn classify(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "neg",
        0 => "zero",
        x @ 1..=9 if x % 2 == 0 => "small even",
        1..=9 => "small odd",
        _ => "big",
    }
}

fn main() {
    assert_eq!(classify(4), "small even");
    assert!(matches!(classify(3), "small odd"));

    let found = 'outer: loop {
        for i in 0.. {
            if i * i > 50 {
                break 'outer i;
            }
        }
    };
    assert_eq!(found, 8);

    let v = vec![1, 2, 3];
    let Some(first) = v.first() else { panic!("empty") };
    assert_eq!(*first, 1);

    let mut stack = vec![1, 2];
    let mut popped = 0;
    while let Some(_) = stack.pop() {
        popped += 1;
    }
    assert_eq!(popped, 2);
}
```

## 模式（Patterns）

| 写法 | 含义 | 见哪一节 |
| --- | --- | --- |
| `_` | 通配，忽略一个值 | [ch19 §19.3 忽略](ch19-patterns.md) |
| `..` | 忽略剩余的字段或元素 | [ch19 §19.3](ch19-patterns.md) |
| `1 \| 2`、`Some(1 \| 2)` | 或模式 | [ch19 §19.3](ch19-patterns.md) |
| `1..=5`、`'a'..='z'` | 闭区间范围模式 | [ch19 §19.3](ch19-patterns.md) |
| `x @ 1..=9` | 同时测试范围并绑定到 `x` | [ch19 §19.3](ch19-patterns.md) |
| `x if x > 0 =>` | 匹配守卫：模式匹配后再加条件 | [ch06 §6.2](ch06-enums-and-match.md) |
| `(a, b)`、`Point { x, y }`、`Shape::Circle(r)` | 解构元组、结构体、枚举 | [ch19 §19.3 解构](ch19-patterns.md) |
| `[first, .., last]`、`[head, rest @ ..]` | 切片模式 | [ch19 §19.4](ch19-patterns.md) |
| `&x`、`ref x`、`ref mut x`、`mut x` | 解引用模式；借用绑定；可变绑定 | [ch19 §19.4](ch19-patterns.md) |
| `MAX`（常量名） | 常量模式，与常量的值比较 | [ch19 §19.5](ch19-patterns.md) |

```rust
fn main() {
    let arr = [1, 2, 3, 4];
    if let [head, .., tail] = arr {
        assert_eq!((head, tail), (1, 4));
    }
    let pair = (3, "x");
    let (n, _) = pair;
    assert_eq!(n, 3);
    let opt: Option<&i32> = Some(&5);
    if let Some(&x @ 1..=9) = opt {
        assert_eq!(x, 5);
    }
}
```

## 结构体、枚举、trait 与 impl（Structs, Enums, Traits, impl）

| 写法 | 含义 | 见哪一节 |
| --- | --- | --- |
| `struct S { a: i32 }` | 具名字段结构体 | [ch05 §5.1](ch05-structs.md) |
| `struct P(i32, i32);` | 元组结构体，常用于 newtype | [ch05 §5.1 元组结构体](ch05-structs.md) |
| `struct U;` | 单元结构体，没有字段 | [ch05 §5.1 单元结构体](ch05-structs.md) |
| `S { a, ..other }` | 字段简写；结构体更新语法 | [ch05 §5.1](ch05-structs.md) |
| `#[derive(Debug, Clone, Copy, PartialEq, Default)]` | 自动实现常用 trait | [ch05 §5.2 派生 trait](ch05-structs.md) |
| `enum E { A, B(i32), C { x: f64 } }` | 枚举，变体可以带数据 | [ch06 §6.1](ch06-enums-and-match.md) |
| `E::B(1)`、`use E::*;` | 构造变体；把变体引入作用域 | [ch06 §6.1](ch06-enums-and-match.md) |
| `enum E { A = 1 }` 加 `#[repr(u8)]` | C 风格枚举，指定判别值和底层整数 | [ch06 C 风格枚举](ch06-enums-and-match.md) |
| `impl S { fn f(&self) {} }` | 方法：`&self` 只读，`&mut self` 可变，`self` 取得所有权 | [ch05 §5.3](ch05-structs.md) |
| `fn new() -> Self` | 关联函数（没有 `self` 参数）；`Self` 指当前类型 | [ch05 §5.3 关联函数](ch05-structs.md) |
| `const N: u32 = 1;`（写在 impl 中） | 关联常量 | [ch05 §5.3 关联常量](ch05-structs.md) |
| `trait T { fn f(&self); }` | 定义 trait | [ch10-traits 定义 trait](ch10-traits.md) |
| `impl T for S { ... }` | 为类型实现 trait；必须显式写出 | [ch10-traits 为类型实现 trait](ch10-traits.md) |
| `trait T { fn f(&self) {} }` | trait 默认方法，实现者可以不覆盖 | [ch10-traits 默认实现](ch10-traits.md) |
| `trait T: Super { }` | supertrait：实现 T 之前必须已实现 Super | [ch10-traits Supertrait](ch10-traits.md) |
| `type Item;` 与 `type Output = u32;` | 关联类型，由 trait 的实现者指定 | [ch10-traits 关联类型](ch10-traits.md) |
| `impl<T: Display> Tr for T {}` | blanket impl：给满足条件的所有类型实现 trait | [ch10-traits blanket impl](ch10-traits.md) |
| `impl Add for P { type Output = P; ... }` | 运算符重载 | [ch20 §20.2 运算符重载](ch20-advanced-features.md) |
| `impl Drop for S { fn drop(&mut self) {} }` | 析构函数，值离开作用域时调用 | [ch04 补充：Drop](ch04-ownership.md) |
| `unsafe trait T {}` 与 `unsafe impl T for S {}` | 带安全契约的 trait 及其实现 | [ch20 §20.1 unsafe trait](ch20-advanced-features.md) |

```rust
use std::fmt;
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Point { x: f64, y: f64 }

struct Meters(f64); // 元组结构体
struct Marker;      // 单元结构体

#[derive(Debug)]
enum Shape { Dot, Circle(f64), Rect { w: f64, h: f64 } }

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Dot => 0.0,
            Shape::Circle(r) => 3.0 * r * r,
            Shape::Rect { w, h } => w * h,
        }
    }
    fn unit() -> Self { Shape::Dot }
}

trait Describe {
    fn name(&self) -> String;
    fn describe(&self) -> String { format!("I am {}", self.name()) }
}

impl Describe for Point {
    fn name(&self) -> String { String::from("point") }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Add for Point {
    type Output = Point;
    fn add(self, o: Point) -> Point {
        Point { x: self.x + o.x, y: self.y + o.y }
    }
}

fn main() {
    let p = Point { x: 1.0, y: 2.0 };
    let q = Point { x: 3.0, ..p }; // 结构体更新；Point 是 Copy，p 仍可用
    assert_eq!(format!("{}", p + q), "(4, 4)");
    assert_eq!(p.describe(), "I am point");
    assert_eq!(Shape::Rect { w: 2.0, h: 3.0 }.area(), 6.0);
    assert_eq!(Shape::unit().area(), 0.0);
    assert_eq!(Point::default(), Point { x: 0.0, y: 0.0 });
    let _ = (Meters(1.5).0, Marker);
}
```

## 泛型与约束（Generics and Bounds）

| 写法 | 含义 | 见哪一节 |
| --- | --- | --- |
| `fn f<T>(x: T)` | 泛型函数 | [ch10-generics 在函数定义中使用泛型](ch10-generics.md) |
| `T: Display + Clone` | trait 约束，多个用 `+` 连接 | [ch10-traits 用 + 指定多个约束](ch10-traits.md) |
| `where T: Display, U: Clone` | 把约束写到签名之后 | [ch10-traits 用 where 简化](ch10-traits.md) |
| `x: impl Display` | 参数位置的 `impl Trait`，等价于匿名泛型参数 | [ch10-traits impl Trait 语法](ch10-traits.md) |
| `T: ?Sized` | 允许 `str`、`[T]` 等动态大小类型 | [ch20 §20.3 动态大小类型](ch20-advanced-features.md) |
| `f::<i32>()`、`"42".parse::<i32>()` | turbofish：显式指定类型参数 | [ch10-generics 显式指定类型](ch10-generics.md) |
| `struct W<T = i32>` | 默认类型参数 | [ch10-generics 默认类型参数](ch10-generics.md) |
| `struct B<const N: usize>` | 常量泛型：参数是一个值，不是类型 | [ch10-generics 常量泛型](ch10-generics.md) |
| `PhantomData<T>` | 占位字段，让未使用的类型参数参与类型检查 | [ch10-generics PhantomData](ch10-generics.md) |
| `<T as Trait>::method(x)` | 完全限定语法，消除同名方法的歧义 | [ch20 §20.2 完全限定语法](ch20-advanced-features.md) |
| `where Self: Sized`（写在方法上） | 该方法不参与 dyn 兼容性检查 | [ch10-traits 对象安全](ch10-traits.md) |
| `Box<dyn Trait>` 与 `T: Trait` | 运行期分派与编译期单态化的选择 | [ch10-generics 泛型 vs trait 对象](ch10-generics.md) |

```rust
use std::fmt::{Debug, Display};
use std::marker::PhantomData;

fn show<T: Display>(x: T) -> String { format!("<{x}>") }
fn show_both<T>(x: T) -> String where T: Debug + Clone { format!("{:?}", x.clone()) }
fn show_any(x: impl Display) -> String { x.to_string() }
fn unsized_len<T: ?Sized + AsRef<str>>(x: &T) -> usize { x.as_ref().len() }

struct Tagged<T> { id: u32, _t: PhantomData<T> }
struct Buf<const N: usize> { data: [u8; N] }
struct Pair<T = i32> { a: T, b: T }

fn main() {
    assert_eq!(show(5), "<5>");
    assert_eq!(show_both("a"), "\"a\"");
    assert_eq!(show_any(1.5), "1.5");
    assert_eq!(unsized_len("abc"), 3);
    let t: Tagged<String> = Tagged { id: 1, _t: PhantomData };
    assert_eq!(t.id, 1);
    assert_eq!(Buf::<4> { data: [0; 4] }.data.len(), 4);
    let p: Pair = Pair { a: 1, b: 2 };
    assert_eq!(p.a + p.b, 3);
    assert_eq!(<i32 as Default>::default(), 0);
    assert_eq!("42".parse::<i32>().unwrap(), 42);
}
```

## 生命周期（Lifetimes）

| 写法 | 含义 | 见哪一节 |
| --- | --- | --- |
| `'a` | 生命周期参数，是区间的名字，不是某个具体时刻 | [ch10-lifetimes 速记卡](ch10-lifetimes.md) |
| `fn f<'a>(x: &'a str) -> &'a str` | 返回的引用与参数借用同一区间 | [ch10-lifetimes 函数中的生命周期](ch10-lifetimes.md) |
| `struct S<'a> { r: &'a str }` | 结构体持有借用的字段 | [ch10-lifetimes 结构体定义中的生命周期](ch10-lifetimes.md) |
| `impl<'a> S<'a> { }` | 在 impl 块中声明生命周期 | [ch10-lifetimes 速记卡](ch10-lifetimes.md) |
| `impl S<'_> { }` | 匿名生命周期 `'_`，不需要命名 | [ch10-lifetimes 速记卡](ch10-lifetimes.md) |
| `&'static str` | 整个程序运行期间都有效的引用 | [ch10-lifetimes 静态生命周期](ch10-lifetimes.md) |
| `T: 'a` | 类型 `T` 中的引用至少活到 `'a` | [ch10-lifetimes 速记卡](ch10-lifetimes.md) |
| `'a: 'b` | `'a` 至少和 `'b` 一样长（outlives） | [ch10-lifetimes 速记卡](ch10-lifetimes.md) |
| `dyn Trait + 'a` | trait 对象中的生命周期约束 | [ch10-lifetimes trait 对象的生命周期](ch10-lifetimes.md) |
| `for<'a> Fn(&'a str) -> &'a str` | 高阶 trait 约束（HRTB），对任意生命周期成立 | [ch10-lifetimes 高阶 trait 约束](ch10-lifetimes.md) |
| `impl Iterator<Item = char> + use<'a>` | 2024 edition 中显式声明 impl Trait 捕获哪些生命周期 | [ch10-lifetimes use<..>](ch10-lifetimes.md) |

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn first_word(s: &str) -> &str { // 省略规则：只有一个引用输入，无需标注
    s.split(' ').next().unwrap_or("")
}

struct Excerpt<'a> { part: &'a str }

impl<'a> Excerpt<'a> {
    fn text(&self) -> &'a str { self.part }
}

fn apply_to<F>(f: F) -> usize where F: for<'a> Fn(&'a str) -> &'a str {
    f("abcd").len()
}

fn chars_of<'a>(s: &'a str) -> impl Iterator<Item = char> + use<'a> {
    s.chars()
}

fn main() {
    assert_eq!(longest("ab", "c"), "ab");
    assert_eq!(first_word("hi there"), "hi");
    let e = Excerpt { part: "text" };
    assert_eq!(e.text(), "text");
    assert_eq!(apply_to(|s| s), 4);
    assert_eq!(chars_of("xy").count(), 2);
    let s: &'static str = "static";
    assert_eq!(s, "static");
}
```

## 模块与路径（Modules and Paths）

| 写法 | 含义 | 见哪一节 |
| --- | --- | --- |
| `mod m { ... }` | 内联定义模块 | [ch07 §7.2](ch07-modules-and-packages.md) |
| `mod m;` | 从 `m.rs` 或 `m/mod.rs` 加载模块 | [ch07 §7.5](ch07-modules-and-packages.md) |
| `pub`、`pub(crate)`、`pub(super)`、`pub(in path)` | 可见性；不写就是私有 | [ch07 §7.2](ch07-modules-and-packages.md) |
| `crate::a::b` | 从 crate 根出发的绝对路径 | [ch07 §7.3](ch07-modules-and-packages.md) |
| `self::a`、`super::a` | 相对当前模块、相对父模块的路径 | [ch07 §7.3](ch07-modules-and-packages.md) |
| `use a::b::C;` | 把名字引入当前作用域 | [ch07 §7.4](ch07-modules-and-packages.md) |
| `use a::{b, c::{self, D}};` | 嵌套路径 | [ch07 §7.4 嵌套路径](ch07-modules-and-packages.md) |
| `use a::B as C;`、`use a::Trait as _;` | 改名；只为调用 trait 方法而引入 | [ch07 §7.4 as 改名](ch07-modules-and-packages.md) |
| `use a::*;` | glob 导入，所有公开项，谨慎使用 | [ch07 §7.4](ch07-modules-and-packages.md) |
| `pub use a::b;` | 重导出，把深层路径变成公共 API | [ch07 §7.4 pub use](ch07-modules-and-packages.md)、[ch14 pub use](ch14-cargo-and-crates-io.md) |

```rust
mod shapes {
    pub mod circle {
        pub fn area() -> u8 { super::helper() }
    }
    fn helper() -> u8 { 1 }
    pub(crate) const SIDES: u8 = 0;
}

use shapes::circle;

fn main() {
    assert_eq!(circle::area(), 1);
    assert_eq!(shapes::SIDES, 0);
}
```

## 属性（Attributes）

| 写法 | 含义 | 见哪一节 |
| --- | --- | --- |
| `#[derive(Debug, Clone)]` | 自动生成 trait 实现 | [ch05 §5.2](ch05-structs.md) |
| `#[cfg(test)]`、`#[cfg(unix)]` | 只在满足条件时编译 | [ch14 cfg 与条件编译](ch14-cargo-and-crates-io.md) |
| `#[test]`、`#[should_panic]`、`#[ignore]` | 测试函数，以及“应该 panic”和“忽略”的标记 | [ch11 §11.1](ch11-testing.md) |
| `#[allow(lint)]`、`#[warn(lint)]`、`#[deny(lint)]` | 设置某个 lint 的级别；`#![...]` 作用于整个 crate 或模块 | [x04 §6 clippy 与 lint 表](x04-toolchain-and-workflow.md) |
| `#[must_use]` | 返回值被忽略时给出警告 | [x01 常用惯用法](x01-idioms-and-patterns.md) |
| `#[non_exhaustive]` | 允许以后增加字段或变体，外部 crate 的 `match` 必须有 `_` | [ch05 补充三](ch05-structs.md) |
| `#[repr(C)]`、`#[repr(u8)]` | 指定内存布局或判别值的底层类型 | [ch05 补充四](ch05-structs.md)、[ch20 §20.1](ch20-advanced-features.md) |
| `#[inline]` | 建议编译器把函数内联 | [x05 性能](x05-debugging-and-performance.md) |
| `#[track_caller]` | 让 panic 信息指向调用者的位置 | [ch09 §9.1](ch09-error-handling.md) |
| `#[doc(hidden)]`、`#[doc(inline)]` | 控制 rustdoc 是否展示该项 | [ch14 文档注释](ch14-cargo-and-crates-io.md) |
| `#[unsafe(no_mangle)]` | 2024 edition 中导出不被改名的符号，供 C 调用 | [ch20 §20.1 FFI](ch20-advanced-features.md) |

```rust
mod helpers {
    #[inline]
    pub fn double(x: i32) -> i32 { x * 2 }
}

#[derive(Debug, Default)]
#[allow(dead_code)]
struct Config { n: u32 }

#[must_use]
fn compute() -> i32 { 1 }

fn main() {
    assert_eq!(helpers::double(4), 8);
    let c = Config::default();
    assert_eq!(c.n, 0);
    assert_eq!(compute(), 1);
}
```

## 宏（Macros）

| 写法 | 含义 | 见哪一节 |
| --- | --- | --- |
| `println!`、`print!`、`eprintln!` | 格式化输出到标准输出或标准错误 | [ch20-macros 标准库宏速查](ch20-macros.md) |
| `format!`、`write!`、`writeln!` | 格式化成 `String`；写入实现了 `Write` 的目标 | [ch20-macros 标准库宏速查](ch20-macros.md) |
| `vec![1, 2]`、`vec![0; n]` | 创建 `Vec` | [ch20-macros 标准库宏速查](ch20-macros.md) |
| `assert!`、`assert_eq!`、`assert_ne!` | 断言；`debug_assert!` 系列只在 debug 构建检查 | [ch20-macros 标准库宏速查](ch20-macros.md) |
| `panic!`、`unreachable!`、`todo!`、`unimplemented!` | 各种 panic，类型都是 `!` | [ch20-macros 标准库宏速查](ch20-macros.md) |
| `dbg!(expr)` | 输出到 stderr 并返回该值；会移动所有权，常写 `dbg!(&x)` | [ch20-macros 标准库宏速查](ch20-macros.md) |
| `matches!(x, pat)` | 得到布尔值的模式匹配 | [ch06 §6.2](ch06-enums-and-match.md) |
| `stringify!`、`concat!`、`env!`、`cfg!` | 编译期的字符串化、拼接、读环境变量、条件判断 | [ch20-macros 标准库宏速查](ch20-macros.md) |
| `macro_rules! name { (pat) => { body }; }` | 定义声明宏 | [ch20-macros 声明宏](ch20-macros.md) |
| `$x:expr`、`$i:ident`、`$t:ty`、`$b:block` | 片段说明符：捕获表达式、标识符、类型、代码块 | [ch20-macros 片段说明符](ch20-macros.md) |
| `$( ... ),*`、`$( ... ),+`、`$( ... )?` | 重复 0 次以上、1 次以上、0 或 1 次 | [ch20-macros 重复](ch20-macros.md) |
| `#[macro_export]`、`$crate::path` | 导出宏；在宏里引用定义它的 crate | [ch20-macros 作用域与导出](ch20-macros.md) |
| `#[proc_macro_derive(..)]` 等 | 过程宏的入口：派生、属性、函数式 | [ch20-macros 过程宏](ch20-macros.md) |

```rust
macro_rules! square {
    ($x:expr) => { $x * $x };
}

macro_rules! make_var {
    ($name:ident, $value:expr) => {
        let $name = $value;
    };
}

fn main() {
    assert_eq!(square!(3 + 1), 16);
    make_var!(v, 7);
    assert_eq!(v, 7);
    assert_eq!(vec![0; 3].len(), 3);
    assert!(matches!(v, 1..=9));
}
```

## 异步（Async）

| 写法 | 含义 | 见哪一节 |
| --- | --- | --- |
| `async fn f() -> T` | 异步函数，调用后得到 future，不会立即执行 | [ch17 §17.1](ch17-async.md) |
| `async { ... }`、`async move { ... }` | 异步块 | [ch17 §17.1](ch17-async.md) |
| `fut.await` | 等待 future 完成；只能写在 async 上下文中 | [ch17 §17.1](ch17-async.md) |
| `#[tokio::main] async fn main()` | 用 tokio 运行时执行 `main` | [ch17 §17.1](ch17-async.md) |
| `tokio::spawn(fut)` | 在运行时中启动一个并发任务 | [ch17 §17.2](ch17-async.md) |
| `join!(a, b)`、`select!` | 等待多个 future 全部完成 / 谁先完成 | [ch17 §17.3](ch17-async.md) |
| `Pin<Box<dyn Future<Output = T>>>` | 把 future 存进 trait 对象 | [ch17 Pin 与 Unpin](ch17-async.md) |
| `async \|x\| x + 1` | 异步闭包，1.85 起稳定 | [ch17 async 闭包](ch17-async.md) |

```rust
async fn fetch() -> u32 { 1 }

async fn total() -> u32 {
    let a = fetch().await;
    let b = async { 2 }.await;
    a + b
}

fn main() {
    let _future = total(); // 只创建了 future；执行它需要运行时
    let add_one = async |x: u32| x + 1;
    let _ = add_one;
}
```

## 不安全代码（Unsafe）

| 写法 | 含义 | 见哪一节 |
| --- | --- | --- |
| `unsafe { ... }` | 允许执行 unsafe 操作的代码块 | [ch20 §20.1](ch20-advanced-features.md) |
| `*const T`、`*mut T` | 裸指针；解引用必须在 unsafe 中 | [ch20 §20.1 解引用裸指针](ch20-advanced-features.md) |
| `&raw const x`、`&raw mut x` | 直接得到裸指针，不先经过引用 | [ch20 速查表](ch20-advanced-features.md) |
| `unsafe fn`、`unsafe trait`、`unsafe impl` | 声明或实现带安全契约的代码 | [ch20 §20.1](ch20-advanced-features.md) |
| `static mut X` | 可变全局变量，读写都需要 unsafe | [ch20 §20.1 可变静态变量](ch20-advanced-features.md) |
| `union U { a: u32, b: f32 }` | 联合体，字段共享内存，读字段需要 unsafe | [ch20 §20.1 联合体](ch20-advanced-features.md) |
| `unsafe extern "C" { pub safe fn f(); }` | 2024 edition 的外部函数块，`safe` 标记可直接调用的函数 | [ch20 §20.1 extern](ch20-advanced-features.md)、[x07 §二](x07-editions-and-new-features.md) |

```rust
union IntOrFloat { i: u32, f: f32 }

unsafe fn read_raw(p: *const i32) -> i32 { unsafe { *p } }

fn main() {
    let x = 7;
    let p = &raw const x;
    let v = unsafe { read_raw(p) };
    assert_eq!(v, 7);

    let u = IntOrFloat { f: 1.0 };
    let bits = unsafe { u.i };
    assert_eq!(bits, 1.0f32.to_bits());
}
```

外部 C 函数的声明只作为片段展示，不在文档测试中调用，因为调用它需要链接到具体的 C 库：

```rust,ignore
unsafe extern "C" {
    pub safe fn abs(x: i32) -> i32; // safe：调用方无需 unsafe
    pub unsafe fn strlen(s: *const std::ffi::c_char) -> usize;
}
```
