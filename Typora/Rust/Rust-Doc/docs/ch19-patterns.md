# 第 19 章：模式与匹配（Patterns and Matching）

> 对应官方：<https://doc.rust-lang.org/book/ch19-00-patterns.html>、[19.1 所有可能用到模式的位置](https://doc.rust-lang.org/book/ch19-01-all-the-places-for-patterns.html)、[19.2 Refutability](https://doc.rust-lang.org/book/ch19-02-refutability.html)、[19.3 模式语法](https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html)；参考：[Reference: Patterns](https://doc.rust-lang.org/reference/patterns.html)
>
> 配套演示：
> - `cargo run -p lab --bin c19_places`（所有位置 + `let else`）
> - `cargo run -p lab --bin c19_syntax`（全部模式语法）
> - `cargo run -p lab --bin c19_slices_and_bindings`（切片模式、`ref`、默认绑定模式）
> - `cargo run -p lab --bin c19_modern_patterns`（`matches!`、let 链、常量模式、穷尽性、`#[non_exhaustive]`）
> - 实战：`cargo run -p lab --bin p01_expr_calculator`（`eval.rs` 里大量使用模式）
>
> 难度：入门到进阶　阅读时间：约 50 分钟

模式（pattern）是 Rust 里最"到处都是"的语法：`let`、函数参数、`for`、闭包参数……你从第 1 章起就在用它，只是没人告诉你它叫模式。把它系统学一遍，以后读别人的代码会顺畅得多。

> 🧠 对比：Swift 的 `switch`/`if case`/`guard case`、元组解构、`where` 子句，覆盖了 Rust 模式的大部分功能；JS 的解构赋值只是模式的"只能成功"子集；Python 3.10 的 `match` 语句很接近，但 Rust 的是**编译期穷尽检查**的。

## 本章你会学到

- 模式能出现的八个位置（match / if let / while let / for / let / 函数参数 / 闭包参数 / let else）
- 可反驳（refutable）与不可反驳（irrefutable）的区别，以及 E0005 怎么来的
- 模式语法全表：字面量、变量、`|`、范围、解构（struct/enum/tuple/引用/嵌套）、忽略、守卫、`@`
- 切片模式 `[first, .., last]` / `[head, rest @ ..]`
- `ref` / `ref mut` 与**默认绑定模式**（match ergonomics），以及 2024 edition 的收紧
- `matches!`、`let else`、`if let` 链（let chains）、常量模式、穷尽性检查、`#[non_exhaustive]`

---

## 19.1 所有可能用到模式的位置（All the Places Patterns Can Be Used）

### `match` 分支（match Arms）

```text
match VALUE {
    PATTERN => EXPRESSION,
    PATTERN if GUARD => EXPRESSION,
    _ => EXPRESSION,
}
```

`match` 必须**穷尽**（exhaustive）：所有可能的值都要被某个分支覆盖。常见做法是末尾放 `_` 通配。

```rust
#[derive(Debug)]
enum Msg {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

fn main() {
    for m in [Msg::Quit, Msg::Move { x: 1, y: 2 }, Msg::Write("hi".into())] {
        match m {
            Msg::Quit => println!("退出"),
            Msg::Move { x, y } => println!("移动到 {x},{y}"),
            Msg::Write(s) => println!("写 {s}"),
        }
    }
    // 输出: 退出
    // 输出: 移动到 1,2
    // 输出: 写 hi
}
```

漏掉一个分支：

```rust,compile_fail,E0004
fn main() {
    let b: u8 = 3;
    match b {
        0..=127 => {}
        128..=254 => {}
    }
}
```

```text
error[E0004]: non-exhaustive patterns: `u8::MAX` not covered
 --> e0004.rs:1:34
  |
1 | fn main() { let b: u8 = 3; match b { 0..=127 => {}, 128..=254 => {} } }
  |                                  ^ pattern `u8::MAX` not covered
  = note: the matched value is of type `u8`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
```

### 条件 `if let` 表达式（Conditional `if let` Expressions）

只关心一种情况时，`if let` 是 `match` 的简写。可以和 `else if`、`else if let`、`else` 混用，**不要求穷尽**：

```rust
fn main() {
    let favorite: Option<&str> = None;
    let is_tuesday = false;
    let age: Result<u8, _> = "34".parse::<u8>();

    if let Some(color) = favorite {
        println!("用你最喜欢的颜色 {color}");
    } else if is_tuesday {
        println!("周二是绿色的日子");
    } else if let Ok(age) = age {
        // 新的 age 遮蔽了外层的 age，作用域只在这个块里
        if age > 30 {
            println!("紫色"); // 输出: 紫色
        } else {
            println!("橙色");
        }
    } else {
        println!("蓝色");
    }
}
```

> ⚠️ 坑：`if let` 不检查穷尽性。写成 `if let` 后，编译器不会再提醒你"漏了 None 分支"。要强制处理所有情况，用 `match`。

### `while let` 条件循环（`while let` Conditional Loops）

只要模式持续匹配，就一直循环。经典用法：用栈/队列"弹到空为止"。

```rust
fn main() {
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!();
    // 输出: 3 2 1
}
```

其它常见：`while let Some(line) = lines.next()`、`while let Ok(msg) = rx.recv()`（channel 关闭时自然退出）。

### `for` 循环（`for` Loops）

`for` 后面紧跟的是**模式**，不是变量名：

```rust
fn main() {
    for (i, c) in "héy".chars().enumerate() {
        println!("{i}: {c}");
    }
    // 输出: 0: h
    // 输出: 1: é
    // 输出: 2: y
}
```

### `let` 语句（`let` Statements）

`let x = 5;` 里的 `x` 就是一个模式（"绑定整个值"）。所以才能写：

```rust
struct Point { x: i32, y: i32 }

fn main() {
    let (a, b, c) = (1, "two", 3.0);
    println!("{a} {b} {c}");           // 输出: 1 two 3

    let [p, q, r] = [10, 20, 30];      // 数组也行
    println!("{p} {q} {r}");           // 输出: 10 20 30

    let Point { x, y } = Point { x: 1, y: 2 };
    println!("{x} {y}");               // 输出: 1 2
}
```

元素数量不对会报错：

```rust,compile_fail,E0308
fn main() {
    let (x, y) = (1, 2, 3);
}
```

```text
error[E0308]: mismatched types
  expected a tuple with 3 elements, found one with 2 elements
```

### 函数参数（Function Parameters）

参数位置也是模式：

```rust
fn print_point(&(x, y): &(i32, i32)) {
    println!("坐标 ({x}, {y})");
}

fn main() {
    print_point(&(3, 5)); // 输出: 坐标 (3, 5)
}
```

模式必须和参数类型对得上。参数类型是 `(i32, i32)` 却写 `&(x, y)`，就是类型错误（反过来，`(x, y)` 去匹配 `&(i32, i32)` 是合法的，靠的是后面 19.4 讲的默认绑定模式）：

```rust,compile_fail,E0308
fn pp2(&(x, y): (i32, i32)) {
    println!("{x} {y}");
}
fn main() {}
```

```text
error[E0308]: mismatched types
```

### 闭包参数（Closure Parameters）

同理，闭包参数也是模式。迭代器链里最常见：

```rust
fn main() {
    let pairs = [(1, 'a'), (2, 'b')];
    // |&(n, ch)|：iter() 给的是 &(i32, char)，用 & 模式直接拆
    let s: Vec<String> = pairs.iter().map(|&(n, ch)| format!("{n}{ch}")).collect();
    println!("{s:?}"); // 输出: ["1a", "2b"]

    // HashMap 的 for_each 同理
    let mut total = 0;
    [(1, 10), (2, 20)].iter().for_each(|(_, v)| total += v);
    println!("{total}"); // 输出: 30
}
```

### `let ... else`（`let else`，1.65 稳定）

官方书里的 19.1 没有单独一节，但它是现代 Rust 的日常：**可反驳模式 + 失败就发散**。`else` 块必须以 `return` / `break` / `continue` / `panic!` 等**发散**（类型为 `!`）的表达式结束。

```rust
fn parse_kv(line: &str) -> Option<(&str, i32)> {
    let Some((k, v)) = line.split_once('=') else {
        return None;
    };
    let Ok(v) = v.trim().parse::<i32>() else {
        return None;
    };
    Some((k.trim(), v))
}

fn main() {
    for line in ["a = 1", "b=oops", "nonsense"] {
        match parse_kv(line) {
            Some((k, v)) => println!("{k} => {v}"),
            None => println!("{line:?} 无效"),
        }
    }
    // 输出: a => 1
    // 输出: "b=oops" 无效
    // 输出: "nonsense" 无效
}
```

好处：成功路径**不缩进**，不会形成 `if let { if let { if let {` 的金字塔。

> 🧠 对比：就是 Swift 的 `guard let ... else { return }`。区别：Rust 的 `let else` 可以用任意可反驳模式（`let Message::Hello { id } = msg else { ... }`），不限于 Optional。

> ⚠️ 坑：`else` 块里**不能** fall through。写 `else { println!("失败") }` 会报 E0308：`` `else` clause of `let...else` does not diverge``。
>
> 另一个坑：`let ... = expr else` 的 `expr` 不能以 `}` 结尾（例如 `let Some(x) = if c { a } else { b } else {...}`），报 "right curly brace `}` before `else` in a `let...else` statement not allowed"，要把表达式用括号包起来。

> 🔍 想不起名字时：`let else` 又叫 "refutable let" / "guard-let"；官方稳定公告叫 *let-else statements*。

---

## 19.2 可反驳性：模式是否可能匹配失败（Refutability: Whether a Pattern Might Fail to Match）

- **不可反驳**（irrefutable）：对任何可能的值都会匹配成功。例如 `let x = 5;` 里的 `x`、`let (a, b) = pair;`。
- **可反驳**（refutable）：可能失败。例如 `if let Some(x) = opt` 里的 `Some(x)`（遇到 `None` 就失败）。

规则：

| 位置 | 接受 |
|---|---|
| `let`、函数参数、闭包参数、`for` | **只接受不可反驳**模式（失败了没处可去） |
| `if let`、`while let`、`let else` | 接受可反驳（也接受不可反驳，但会警告） |
| `match` 分支 | 除最后一个外可反驳；整体必须穷尽 |

把可反驳模式放进 `let`：

```rust,compile_fail,E0005
fn main() {
    let opt: Option<i32> = Some(1);
    let Some(x) = opt;
    println!("{x}");
}
```

```text
error[E0005]: refutable pattern in local binding
 --> e0005.rs:1:49
  |
1 | fn main() { let opt: Option<i32> = Some(1); let Some(x) = opt; println!("{x}"); }
  |                                                 ^^^^^^^ pattern `None` not covered
  = note: `let` bindings require an "irrefutable pattern", like a `struct` or an `enum` with only one variant
  = note: for more information, visit https://doc.rust-lang.org/book/ch19-02-refutability.html
  = note: the matched value is of type `Option<i32>`
help: you might have meant to use `let...else` to handle the variant that isn't matched
  |
1 | fn main() { let opt: Option<i32> = Some(1); let Some(x) = opt else { todo!() }; println!("{x}"); }
  |                                                               ++++++++++++++++
```

两种修法：用 `if let`（失败时跳过），或 `let else`（失败时早退）。

反过来，把不可反驳的模式放进 `if let` 只是白费（编译器给出 warning，不是 error）：

```text
warning: irrefutable `if let` pattern
  = help: consider replacing the `if let` with a `let`
```

> 💡 小知识：编译器的"不可反驳"判断是类型驱动的。`Result<u8, Infallible>` 的 `Err` 分支不可能存在（`Infallible` 是空枚举），所以 `let Ok(v) = r;` **合法**。同理 `Result<T, !>`（nightly）。`"abc".parse::<String>()` 的错误类型就是 `Infallible`，所以 `let Ok(s) = "abc".parse::<String>();` 能编译通过（本机验证）。

---

## 19.3 模式语法（Pattern Syntax）

这一节是全表，建议先扫一遍，需要时回来查。运行 `c19_syntax` 逐段看输出。

### 匹配字面量（Matching Literals）

```rust
fn main() {
    let x = 1;
    match x {
        1 => println!("一"),
        2 => println!("二"),
        _ => println!("很多"),
    }
    // 输出: 一
}
```

字面量可以是整数、浮点（有警告风险，见下）、`char`、`bool`、字符串 `&str`。

> ⚠️ 坑：浮点字面量作模式合法（`0.0`、`1.5`），但**范围外的 NaN** 不会匹配任何分支，且编译器无法对浮点做穷尽检查，必须有 `_`。

### 匹配命名变量（Matching Named Variables）

命名变量是**不可反驳**的、能匹配任意值的模式。关键陷阱：**在 `match` 分支里引入的变量会遮蔽外层同名变量**。

```rust
fn main() {
    let x = Some(5);
    let y = 10;

    match x {
        Some(50) => println!("50"),
        Some(y) => println!("匹配 Some(y)，内层 y = {y}"), // 新变量！
        _ => println!("其它 x = {x:?}"),
    }
    println!("外层 y = {y}");
    // 输出: 匹配 Some(y)，内层 y = 5
    // 输出: 外层 y = 10
}
```

想"和外层变量比较"，不能靠写变量名，要用 **match 守卫**（见下）：`Some(n) if n == y`。

### 多个模式（Multiple Patterns）

`|` 表示"或"：

```rust
fn main() {
    for n in [1, 2, 3] {
        match n {
            1 | 2 => println!("{n}: 一或二"),
            _ => println!("{n}: 其它"),
        }
    }
    // 输出: 1: 一或二
    // 输出: 2: 一或二
    // 输出: 3: 其它
}
```

`|` 可以**嵌套**在模式内部：`Some(1 | 2)` 比 `Some(1) | Some(2)` 简洁。所有分支必须绑定**同一组变量、同一类型**：

```rust
fn main() {
    for o in [Some(1), Some(2), Some(9), None] {
        match o {
            Some(1 | 2) => println!("{o:?}: 一或二"),
            Some(n) => println!("Some({n})"),
            None => println!("None"),
        }
    }
    // 输出: Some(1): 一或二
    // 输出: Some(2): 一或二
    // 输出: Some(9)
    // 输出: None
}
```

```rust,compile_fail,E0408
fn main() {
    let t = (1, 2);
    match t {
        (x, 0) | (0, y) => println!("{x}"),
        _ => {}
    }
}
```

```text
error[E0408]: variable `y` is not bound in all patterns
 --> e0408.rs:1:39
  |
1 | fn main() { let t = (1, 2); match t { (x, 0) | (0, y) => println!("{x}"), _ => {} } }
  |                                       ^^^^^^       - variable not in all patterns
  |                                       |
  |                                       pattern doesn't bind `y`
```

同一个模式里同名变量不能出现两次：

```rust,compile_fail,E0416
fn main() {
    let (a, a) = (1, 2);
    println!("{a}");
}
```

```text
error[E0416]: identifier `a` is bound more than once in the same pattern
```

> 💡 小知识：`|` 也可以放在 `let`/`if let`/`while let` 的顶层（`let (Ok(x) | Err(x)) = r;`——两边类型一致时是不可反驳的），也可以写前导 `|`：`match x { | 1 | 2 => ... }`（rustfmt 会在多行时自动加）。

### 用 `..=` 匹配值范围（Matching Ranges of Values with `..=`）

范围只允许**数字和 `char`**（编译器能确定它们是连续的）：

```rust
fn main() {
    for n in [3, 9] {
        match n {
            1..=5 => println!("{n}: 1 到 5"),
            _ => println!("{n}: 其它"),
        }
    }
    for c in ['a', 'k', 'Z', '中'] {
        match c {
            'a'..='j' => println!("{c}: 前半小写"),
            'k'..='z' => println!("{c}: 后半小写"),
            'A'..='Z' => println!("{c}: 大写"),
            _ => println!("{c}: 其它"),
        }
    }
    // 输出: 3: 1 到 5
    // 输出: 9: 其它
    // 输出: a: 前半小写
    // 输出: k: 后半小写
    // 输出: Z: 大写
    // 输出: 中: 其它
}
```

**半开范围**（1.80 起 `a..b` 在模式里稳定；`a..`、`..=b` 更早）：

```rust
fn main() {
    for n in [0, 5, 100] {
        match n {
            ..0 => println!("{n}: 负数"),
            0..10 => println!("{n}: 0..10"),
            10.. => println!("{n}: >=10"),
        }
    }
    // 输出: 0: 0..10
    // 输出: 5: 0..10
    // 输出: 100: >=10
}
```

三个分支覆盖了 `i32` 的整个范围，所以**不需要 `_`**。编译器对整数范围做了完整的穷尽性分析。

空范围是错误：

```rust,compile_fail,E0030
fn main() {
    match 5u32 {
        10..=1 => {}
        _ => {}
    }
}
```

```text
error[E0030]: lower bound for range pattern must be less than or equal to upper bound
```

### 解构并分解值（Destructuring to Break Apart Values）

#### 解构结构体（Destructuring Structs）

```rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 0, y: 7 };

    let Point { x: a, y: b } = p; // 字段改名
    println!("{a} {b}");           // 输出: 0 7

    let Point { x, y } = p;        // 简写：同名
    println!("{x} {y}");           // 输出: 0 7

    // 在 match 里混合字面量与变量
    match p {
        Point { x, y: 0 } => println!("在 x 轴上 {x}"),
        Point { x: 0, y } => println!("在 y 轴上 {y}"),  // 输出: 在 y 轴上 7
        Point { x, y } => println!("都不在 {x},{y}"),
    }
}
```

漏字段要么全列，要么加 `..`：

```rust,compile_fail,E0027
struct P { x: i32, y: i32, z: i32 }
fn main() {
    let p = P { x: 1, y: 2, z: 3 };
    let P { x, y } = p;
    println!("{x}{y}");
}
```

```text
error[E0027]: pattern does not mention field `z`
 --> e0027.rs:2:49
  |
2 | fn main() { let p = P { x: 1, y: 2, z: 3 }; let P { x, y } = p; println!("{x}{y}"); }
  |                                                 ^^^^^^^^^^ missing field `z`
help: include the missing field in the pattern
  |
2 | fn main() { let p = P { x: 1, y: 2, z: 3 }; let P { x, y, z } = p; println!("{x}{y}"); }
  |                                                         +++
help: if you don't care about this missing field, you can explicitly ignore it
  |
2 | fn main() { let p = P { x: 1, y: 2, z: 3 }; let P { x, y, z: _ } = p; println!("{x}{y}"); }
  |                                                         ++++++
help: or always ignore missing fields here
  |
2 | fn main() { let p = P { x: 1, y: 2, z: 3 }; let P { x, y, .. } = p; println!("{x}{y}"); }
  |                                                         ++++
```

元组结构体同理：`Wrapper(inner)`、`Meters(m)`；`..` 可以代替任意个字段：`Rgb(r, ..)`。

#### 解构枚举（Destructuring Enums）

枚举的模式要和变体的数据形状一致：

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

fn main() {
    let msgs = [
        Message::Quit,
        Message::Move { x: 3, y: 4 },
        Message::Write("hi".into()),
        Message::ChangeColor(0, 160, 255),
    ];
    for m in msgs {
        match m {
            Message::Quit => println!("没有数据可拆"),
            Message::Move { x, y } => println!("移动 {x},{y}"),
            Message::Write(text) => println!("文本 {text}"),
            Message::ChangeColor(r, g, b) => println!("颜色 {r},{g},{b}"),
        }
    }
    // 输出: 没有数据可拆
    // 输出: 移动 3,4
    // 输出: 文本 hi
    // 输出: 颜色 0,160,255
}
```

> 💡 小知识：在 `impl` 内部可以用 `Self::Variant` 代替枚举名，写 `match self { Self::Quit => ..., Self::Move { x, y } => ... }`，改枚举名时不用动 match。

#### 解构嵌套的结构体和枚举（Destructuring Nested Structs and Enums）

```rust
enum Color {
    Rgb(i32, i32, i32),
    Hsv(i32, i32, i32),
}
enum Message {
    ChangeColor(Color),
    Hello { id: i32 },
}

fn main() {
    let msgs = [
        Message::ChangeColor(Color::Rgb(0, 160, 255)),
        Message::ChangeColor(Color::Hsv(210, 100, 50)),
        Message::Hello { id: 3 },
    ];
    for m in msgs {
        match m {
            Message::ChangeColor(Color::Rgb(r, g, b)) => println!("RGB {r},{g},{b}"),
            Message::ChangeColor(Color::Hsv(h, s, v)) => println!("HSV {h},{s},{v}"),
            Message::Hello { id } => println!("hello {id}"),
        }
    }
    // 输出: RGB 0,160,255
    // 输出: HSV 210,100,50
    // 输出: hello 3
}
```

#### 解构结构体与元组（Destructuring Structs and Tuples）

可以任意混搭、任意深度：

```rust
struct Point { x: i32, y: i32 }

fn main() {
    let ((feet, inches), Point { x, y }) = ((3, 10), Point { x: 3, y: -10 });
    println!("{feet}'{inches}\" ({x},{y})"); // 输出: 3'10" (3,-10)
}
```

#### 解构引用（Destructuring References）

两种方式处理引用：

- 用 `&` 模式**去掉一层引用**：`|&(a, b)|` 匹配 `&(i32, i32)`；
- 靠**默认绑定模式**自动处理（见 [19.4](#194-切片模式与绑定模式)）：直接写 `(a, b)`，`a`、`b` 自动变成 `&i32`。

```rust
fn main() {
    let pairs = [(1, 2), (3, 4)];
    let sum: i32 = pairs.iter().map(|&(a, b)| a + b).sum();
    println!("{sum}"); // 输出: 10

    let t = &(1, 2);
    let &(a, b) = t;     // 显式 &：a, b 是 i32
    let (c, d) = t;      // 默认绑定模式：c, d 是 &i32
    println!("{a}{b}{c}{d}"); // 输出: 1212
}
```

### 忽略模式中的值（Ignoring Values in a Pattern）

| 写法 | 含义 | 是否绑定/移动 |
|---|---|---|
| `_` | 通配，什么也不绑定 | 否，**不会**移动所有权 |
| `_x` | 绑定到名为 `_x` 的变量，只是不报"未使用"警告 | 是，**会**移动 |
| `..` | 忽略剩余的所有字段/元素 | 否 |
| `x @ ..` | 切片里把"剩余部分"绑定出来 | 是 |

```rust
struct Point3 { x: i32, y: i32, z: i32 }

fn main() {
    // 1. 整个值：fn foo(_: i32) 常见于 trait 方法里不用的参数
    let (first, _, third) = (1, 2, 3);
    println!("{first} {third}"); // 输出: 1 3

    // 2. _ 不会绑定，所以不会移动
    let s = Some(String::from("hello"));
    if let Some(_) = s {
        println!("匹配到了");
    }
    println!("{s:?}"); // 输出: Some("hello")    ← s 还在

    // 3. .. 忽略剩余
    let p = Point3 { x: 1, y: 2, z: 3 };
    let Point3 { x, .. } = p;
    println!("{x} {}", p.y); // 输出: 1 2
    let nums = (2, 4, 8, 16, 32);
    let (first, .., last) = nums;
    println!("{first} {last}"); // 输出: 2 32
}
```

把 `_` 换成 `_s`，所有权就被移走了：

```rust,compile_fail,E0382
fn main() {
    let s = Some(String::from("hello"));
    if let Some(_s) = s {
        println!("匹配到了");
    }
    println!("{s:?}");
}
```

```text
error[E0382]: borrow of partially moved value: `s`
```

`..` 必须没有歧义，一个元组/结构体模式里只能出现一次：

```rust,compile_fail
enum E { A(i32, i32, i32) }
fn main() {
    let e = E::A(1, 2, 3);
    match e { E::A(x, .., ..) => {} }
}
```

```text
error: `..` can only be used once per tuple struct pattern
```

> 🛠️ 社区实践：`let _ = expr;` 会**立刻丢弃** `expr` 的值，而 `let _guard = expr;` 会保留到作用域结束。对 `MutexGuard`、`tracing::span::Entered` 这类 RAII 值，写成 `let _ = lock.lock();` 是经典 bug：锁立刻释放了。

### 用匹配守卫提供额外条件（Extra Conditionals with Match Guards）

守卫（match guard）是分支后面的 `if` 条件。它能引用分支里绑定的变量，也能引用外层变量：

```rust
fn main() {
    let num = Some(4);
    match num {
        Some(n) if n % 2 == 0 => println!("{n} 是偶数"), // 输出: 4 是偶数
        Some(n) => println!("{n} 是奇数"),
        None => (),
    }

    // 用守卫"和外层变量比较"
    let x = Some(5);
    let y = 5;
    match x {
        Some(50) => println!("50"),
        Some(n) if n == y => println!("n 等于外层 y"), // 输出: n 等于外层 y
        _ => println!("其它"),
    }
}
```

**优先级**：守卫作用于 `|` 连接的**整个**模式，而不是最后一个：

```rust
fn main() {
    let x = 4;
    let y = false;
    match x {
        4 | 5 | 6 if y => println!("yes"),
        _ => println!("no"), // 输出: no
    }
}
```

（读成 `(4 | 5 | 6) if y`，不是 `4 | 5 | (6 if y)`。）

> ⚠️ 坑：**带守卫的分支不参与穷尽性分析**。`match n { x if x < 0 => .., x if x >= 0 => .. }` 在编译器看来没覆盖，会报 E0004。末尾要有无守卫的兜底。

> ⚠️ 坑：守卫里不要写有副作用的表达式。编译器可能不按你想象的顺序、次数求值。

### `@` 绑定（`@` Bindings）

`@`（at 运算符）让你**在测试值是否匹配某个模式的同时，把值绑定到变量**：

```rust
enum Message {
    Hello { id: i32 },
}

fn main() {
    for id in [5, 12, 99] {
        match id {
            v @ 3..=7 => println!("id {v} 在 3..=7"),     // 既测范围又拿到值
            10..=12 => println!("id 在 10..=12 （拿不到值）"),
            other => println!("id {other}"),
        }
    }
    // 输出: id 5 在 3..=7
    // 输出: id 在 10..=12 （拿不到值）
    // 输出: id 99

    // 和解构结合
    let msg = Message::Hello { id: 5 };
    match msg {
        Message::Hello { id: id_var @ 3..=7 } => println!("范围内的 id: {id_var}"),
        Message::Hello { id: 10..=12 } => println!("另一个范围"),
        Message::Hello { id } => println!("其它 id: {id}"),
    }
    // 输出: 范围内的 id: 5
}
```

`@` 的右边可以是任何模式，括号里放 `|` 也行：`Some(x @ (1 | 2))`。

> 🔍 想不起名字时：`@` 叫 "binding mode `@`" / "at-binding" / "named capture"。

---

## 19.4 切片模式与绑定模式

这一节是官方书没讲、但日常大量出现的内容。配套 `c19_slices_and_bindings`。

### 切片与数组模式（Slice Patterns）

方括号模式匹配**数组**和**切片**。`..` 匹配"任意多个元素"，`name @ ..` 把这一段绑定出来：

```rust
fn describe(xs: &[i32]) -> String {
    match xs {
        [] => "空".into(),
        [x] => format!("一个: {x}"),
        [first, last] => format!("两个: {first}, {last}"),
        [first, .., last] => format!("多个: 首 {first} 尾 {last}"),
    }
}

fn sum(xs: &[i32]) -> i32 {
    match xs {
        [] => 0,
        [head, rest @ ..] => head + sum(rest), // rest 是 &[i32]
    }
}

fn main() {
    for v in [&[][..], &[1], &[1, 2], &[1, 2, 3, 4]] {
        println!("{v:?} -> {}", describe(v));
    }
    // 输出: [] -> 空
    // 输出: [1] -> 一个: 1
    // 输出: [1, 2] -> 两个: 1, 2
    // 输出: [1, 2, 3, 4] -> 多个: 首 1 尾 4
    println!("{}", sum(&[1, 2, 3, 4])); // 输出: 10

    // 数组：固定长度；rest 是数组 [i32; 3]
    let arr = [1, 2, 3, 4, 5];
    let [a, b, rest @ ..] = arr;
    println!("{a} {b} {rest:?}"); // 输出: 1 2 [3, 4, 5]

    // 中间一段
    if let [_, mid @ .., _] = &arr[..] {
        println!("{}", mid.iter().sum::<i32>()); // 输出: 9
    }

    // 命令行参数风格：匹配字面量 + 余下参数
    let words = vec!["cmd", "arg1", "arg2"];
    match words.as_slice() {
        ["cmd", args @ ..] => println!("命令，参数 {args:?}"), // 输出: 命令，参数 ["arg1", "arg2"]
        _ => println!("未知"),
    }
}
```

规则：

- 每个切片模式里 `..` **至多一个**。
- 对**切片**（长度运行期才知道），编译器要求你覆盖所有长度：漏掉 `[]` 就是 E0004。
- 对**数组**（长度编译期已知），不匹配的长度直接是类型错误（E0527）。

```rust,compile_fail,E0527
fn main() {
    let a = [1, 2];
    let [x, y, z] = a;
}
```

```text
error[E0527]: pattern requires 3 elements but array has 2
```

> ⚠️ 坑：**`str` 不能做切片模式**。字符串想拆开，用 `chars()`、`split_first`、`strip_prefix`、`split_once`，或把 `&[&str]` 当切片匹配。

> 🛠️ 社区实践：解析命令行参数的小工具里，`match args.as_slice() { [cmd, rest @ ..] => ... }` 比一堆 `if args.len() == ...` 清晰得多（`p01_expr_calculator` 的 `main` 就这么做）。

### `ref` 与 `ref mut`：老式借用绑定

绑定一个变量默认是**移动**（非 Copy 类型）或**复制**（Copy 类型）。`ref` 改成"借用"：

```rust
fn main() {
    let pair = (String::from("left"), String::from("right"));
    let (ref l, ref r) = pair; // 借用，不移动
    println!("{l} {r} {}", pair.0); // 输出: left right left   ← pair 仍然完整

    let mut t = (1, 2);
    let (ref mut m, _) = t;
    *m += 10;
    println!("{t:?}"); // 输出: (11, 2)
}
```

`ref` 出现在**模式**里，而 `&` 出现在**表达式**里；`&x` 作为模式的意思是"解引用匹配"，和 `ref` 方向相反：

| 写法 | 位置 | 含义 |
|---|---|---|
| `let r = &x;` | 表达式 | 取引用 |
| `let ref r = x;` | 模式 | 等价于 `let r = &x;` |
| `let &r = &x;` | 模式 | 去掉一层引用（x 要是 Copy） |

没有默认绑定模式之前（2018 之前），到处要写 `ref`。现在大多数情况可以省略，见下。

### 默认绑定模式（Default Binding Modes / match ergonomics）

**规则**：当你用一个**非引用模式**（`Some(x)`、`(a, b)`、`Point { x, y }`）去匹配一个**引用**（`&T` / `&mut T`），编译器自动**解引用并把绑定模式切换为 `ref` / `ref mut`**。

```rust
fn main() {
    let opt: Option<String> = Some("hello".into());
    // 匹配的是 &Option<String>：s 自动成为 &String，不会移动 opt
    if let Some(s) = &opt {
        println!("{s} len={}", s.len()); // 输出: hello len=5
    }
    println!("{opt:?}"); // 输出: Some("hello")

    let mut opt2: Option<String> = Some("hey".into());
    if let Some(s) = &mut opt2 {
        s.push('!'); // s: &mut String
    }
    println!("{opt2:?}"); // 输出: Some("hey!")
}
```

对比"没有默认绑定模式"的世界，你得写 `if let &Some(ref s) = &opt`。现在只需 `Some(s)` + 在被匹配的表达式前加 `&`/`&mut`，或直接对一个本来就是引用的值匹配。

**经验法则**：

1. 想**借用**内部数据：给被匹配的表达式加 `&` 或 `&mut`（或它本来就是引用）。
2. 想**移动**走：直接匹配（所有权值）。
3. 部分移动后，原变量只剩没被移动的部分可用：

```rust,compile_fail,E0382
fn main() {
    let user = (String::from("a"), 3);
    let (name, _) = user;
    println!("{}", user.0);
}
```

```text
error[E0382]: borrow of moved value: `user.0`
 --> e0382.rs:1:85
  |
1 | fn main() { let user = (String::from("a"), 3); let (name, _) = user; println!("{}", user.0); }
  |                                                     ---- value moved here           ^^^^^^ value borrowed here after move
  = note: move occurs because `user.0` has type `String`, which does not implement the `Copy` trait
help: borrow this binding in the pattern to avoid moving the value
  |
1 | fn main() { let user = (String::from("a"), 3); let (ref name, _) = user; println!("{}", user.0); }
  |                                                     +++
```

#### 2024 edition：默认绑定模式下不能再显式写 `ref`/`mut`/`&`

在 2024 edition 里，当"编译器已经隐式帮你借用"时，**再写 `ref`、`ref mut` 或 `mut` 绑定修饰符会报错**（2021 允许）。这是为了给将来的模式语义留出空间：

```rust,compile_fail
fn main() {
    let o: &Option<String> = &Some("a".into());
    match o {
        Some(ref s) => println!("{s}"),
        None => {}
    }
}
```

```text
error: cannot explicitly borrow within an implicitly-borrowing pattern
 --> refbm.rs:1:72
  |
1 | fn main() { let o: &Option<String> = &Some("a".into()); match o { Some(ref s) => println!("{s}"), None => {} } }
  |                                                                        ^^^ explicit `ref` binding modifier not allowed when implicitly borrowing
  = note: for more information, see <https://doc.rust-lang.org/reference/patterns.html#binding-modes>
help: remove the unnecessary binding modifier
```

同一份代码在 `--edition 2021` 下编译通过并输出 `a`（本机验证）。修法：去掉 `ref`；或者把匹配对象换成所有权值；或者让整个模式显式（`&Some(ref s)`）。

另一条：在隐式借用的模式里再写 `&` 也是错误（`Some(&n)` 对 `&Option<i32>`），因为类型已经被解引用过了：

```rust,compile_fail,E0308
fn main() {
    let x: &Option<i32> = &Some(3);
    if let Some(&n) = x {
        println!("{n}");
    }
}
```

```text
error[E0308]: mismatched types
 --> binding2.rs:4:17
  |
4 |     if let Some(&n) = x { println!("{n}"); }
  |                 ^^    - this expression has type `&Option<i32>`
  |                 |
  |                 expected `i32`, found `&_`
help: consider removing `&` from the pattern
```

> 🧠 对比：Swift 的 `if case let .some(x) = optional` 没有"引用/所有权"概念，所以不存在这一整套。你可以把默认绑定模式想成 Rust 为"借用"做的语法糖。

### 箱子模式（box patterns）：不稳定

早期有 `box x` 模式来一次性解构 `Box<T>`。它至今只在 nightly 且已被标为实验（`box_patterns`）：

```text
error[E0658]: box pattern syntax is experimental
```

稳定版里，解构 `Box` 就先 `*boxed` 解引用，再匹配：`match *b { Expr::Num(n) => ... }`。`deref_patterns`（让所有智能指针都能被模式穿透）同样是 nightly 实验特性。`[未验证]` 它们何时稳定，别在生产代码里依赖。

---

## 19.5 现代 Rust 的模式工具

### `matches!`：把 match 变成布尔表达式

```rust
#[derive(Debug)]
enum Cmd {
    Go(u8),
    Stop,
}

fn main() {
    let c = Cmd::Go(3);
    println!("{}", matches!(c, Cmd::Go(_)));        // 输出: true
    println!("{}", matches!(c, Cmd::Go(n) if n > 2)); // 输出: true（带守卫）

    let v = [Some(1), None, Some(3)];
    let n = v.iter().filter(|x| matches!(x, Some(n) if *n > 1)).count();
    println!("{n}"); // 输出: 1

    // 模式里也可以用 |
    println!("{}", matches!('x', 'a'..='z' | 'A'..='Z')); // 输出: true
}
```

`matches!` 本身是个声明宏，展开就是 `match expr { pat if guard => true, _ => false }`。

> ⚠️ 坑：clippy 会建议 `x.is_some()` 代替 `matches!(x, Some(_))`；单纯判断变体时优先用已有的 `is_some`/`is_ok`/`is_none`。

### `if let` 链（let chains，edition 2024，1.88 稳定）

在**同一个** `if`/`while` 条件里用 `&&` 串联 `let` 与布尔表达式，免去多层嵌套：

```rust
use std::collections::HashMap;

fn main() {
    let mut m = HashMap::new();
    m.insert("age", "42");

    if let Some(s) = m.get("age")
        && let Ok(n) = s.parse::<u32>()
        && n >= 18
    {
        println!("成年: {n}"); // 输出: 成年: 42
    } else {
        println!("条件不满足");
    }

    // while 也支持：遇到 >= 100 就停
    let mut stack = vec![1, 2, 3, 100, 4];
    while let Some(top) = stack.pop()
        && top < 100
    {
        print!("{top} ");
    }
    println!("剩下 {stack:?}"); // 输出: 4 剩下 [1, 2, 3]  （100 被弹出后丢弃）
}
```

要点：

- 仅 **edition 2024** 可用（1.88 稳定）；2021 里是编译错误。本机 1.97.1 + edition 2024 验证通过。
- 只支持 `&&` 连接，不支持 `||`：

```rust,compile_fail
fn main() {
    let a = Some(1);
    if let Some(x) = a || x > 1 {}
}
```

```text
error: `||` operators are not supported in let chain conditions
 --> letchain_or.rs:1:49
```

- 前面绑定的变量可以在后面的条件里用（`n >= 18` 用了 `n`）。
- 2024 edition 还改了 `if let` 的临时值作用域：临时值在 `else` 之前就被释放，减少"锁/RefCell 借用拖到 else 里"的坑（见 [第 20 章·高级特性](ch20-advanced-features.md) 之后的 edition 章节 [x07](x07-editions-and-new-features.md)）。

### 常量模式与 `const` 表达式

`const` 和关联常量可以直接当模式用；**`static` 不行**：

```rust
const LIMIT: i32 = 100;

struct Config {
    port: u16,
}
impl Config {
    const DEFAULT_PORT: u16 = 8080;
}

fn main() {
    for n in [100, 5] {
        match n {
            LIMIT => println!("{n} 正好是上限"),
            _ => println!("{n} 不是"),
        }
    }
    let cfg = Config { port: 8080 };
    match cfg.port {
        Config::DEFAULT_PORT => println!("默认端口"), // 输出: 默认端口
        p => println!("自定义端口 {p}"),
    }
}
// 输出: 100 正好是上限
// 输出: 5 不是
```

```rust,compile_fail,E0530
static LIMIT: i32 = 5;
fn main() {
    match 5 {
        LIMIT => {}
        _ => {}
    }
}
```

```text
error[E0530]: match bindings cannot shadow statics
 --> e0530.rs:2:23
  |
1 | static LIMIT: i32 = 5;
  | ---------------------- the static `LIMIT` is defined here
2 | fn main() { match 5 { LIMIT => {}, _ => {} } }
  |                       ^^^^^ cannot be named the same as a static
```

> ⚠️ 坑：**全小写标识符会被当成变量绑定而不是常量**。如果你写了 `const limit: i32 = 5;` 并在模式里用 `limit`，它仍然会匹配常量（因为名字解析优先找到常量），但这违反命名规范（常量应 `SCREAMING_SNAKE_CASE`），rustc 会警告 `non_upper_case_globals`。更危险的是拼错常量名：`LIMTI => ...` 会变成一个"匹配一切"的新变量，编译器给出 `unreachable pattern` 警告——**别忽略它**。

### 整数范围的穷尽性

编译器理解整数范围，可以做精确的覆盖分析：

```rust
fn main() {
    for b in [0u8, 127, 128, 255] {
        let kind = match b {
            0..=127 => "ASCII",
            128..=255 => "高位", // 全覆盖，不需要 _
        };
        println!("{b}: {kind}");
    }
    // 输出: 0: ASCII
    // 输出: 127: ASCII
    // 输出: 128: 高位
    // 输出: 255: 高位

    let sign = |n: i32| match n {
        i32::MIN..=-1 => "负",
        0 => "零",
        1..=i32::MAX => "正",
    };
    println!("{} {} {}", sign(-5), sign(0), sign(7)); // 输出: 负 零 正
}
```

把 `128..=255` 改成 `128..=254`：E0004，信息指出 `u8::MAX` 未覆盖（见 19.1 的实测输出）。

### `#[non_exhaustive]`：给将来留空间

给公共 enum/struct/变体加 `#[non_exhaustive]` 表示"以后可能新增"。**在定义它的 crate 内部没有影响**；在别的 crate 里：

- 匹配这个 enum 必须带通配分支 `_ => ...`；
- 不能用结构体字面量或穷尽解构（必须用 `..`）；
- 好处：库作者新增变体不算破坏性变更（semver 兼容）。

```rust
#[non_exhaustive]
#[derive(Debug)]
pub enum ErrorKind {
    NotFound,
    PermissionDenied,
}

fn main() {
    let e = ErrorKind::NotFound;
    // 同一 crate 内不强制 `_`；换成另一个 crate 调用就必须加
    match e {
        ErrorKind::NotFound => println!("NotFound"), // 输出: NotFound
        ErrorKind::PermissionDenied => println!("Denied"),
    }
}
```

> 🛠️ 社区实践：`std::io::ErrorKind`、`reqwest::Error` 等几乎所有"错误种类"枚举都是 `non_exhaustive`。你自己写库时给**错误枚举**加这个属性是好习惯。

### 嵌套 `Option<Result<..>>` 与 `transpose`

```rust
fn main() {
    let items: [Option<Result<i32, String>>; 3] = [Some(Ok(1)), Some(Err("bad".into())), None];
    for it in &items {
        match it {
            Some(Ok(n)) => println!("值 {n}"),
            Some(Err(e)) => println!("错误 {e}"),
            None => println!("无"),
        }
    }
    // 输出: 值 1
    // 输出: 错误 bad
    // 输出: 无

    // Option<Result<T,E>> <-> Result<Option<T>,E>
    let flipped: Result<Option<i32>, String> = items[0].clone().transpose();
    println!("{flipped:?}"); // 输出: Ok(Some(1))
}
```

### 在 `for` / `let` / 函数参数里的"可反驳"陷阱

| 写法 | 结果 |
|---|---|
| `for (i, x) in v.iter().enumerate()` | ✅ 元组模式不可反驳 |
| `for Some(x) in opts` | ❌ E0005：想跳过 `None` 就用 `.flatten()` / `.filter_map(\|x\| x)` |
| `fn f(Some(x): Option<i32>)` | ❌ E0005 |
| `let Some(x) = o else { return };` | ✅ |
| `let [a, b] = v[..] else { .. }` | ✅（切片长度运行期才知道，所以要用 let else） |

```rust
fn main() {
    let opts = [Some(1), None, Some(3)];
    // 迭代 Option：flatten 自动跳过 None
    let total: i32 = opts.iter().flatten().sum();
    println!("{total}"); // 输出: 4
    // 切片长度运行期才知道，用 let else
    let v = [10, 20];
    let [a, b] = v[..] else {
        panic!("需要恰好两个元素");
    };
    println!("{a} {b}"); // 输出: 10 20
}
```

### 其它小点

- **`ref` 在 `match` 守卫里**：守卫中变量是共享引用，不能在守卫里移动绑定的值。
- **模式里的路径**：`std::cmp::Ordering::Less`、`Self::A`、`Option::Some(x)` 都可以；`use Ordering::*;` 能缩短，但遇到拼写错误会静默变成变量绑定——枚举变体通配导入要小心。
- **`Ordering` 的经典 match**：`match a.cmp(&b) { Less => .., Equal => .., Greater => .. }`（第 2 章猜数字游戏）。
- **模式与类型推导**：`let (a, b): (i32, f64) = ...` 的冒号写在整个模式外面。
- **`match` 是表达式**：每个分支类型必须一致；`!`（如 `return`/`panic!`/`continue`）可以和任何类型统一。

---

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 多分支且要穷尽检查 | `match` | 19.1 |
| 只关心一种情况 | `if let` | 19.1 |
| 弹栈/读队列直到空 | `while let Some(x) = s.pop()` | 19.1 |
| 失败就早退，保持主路径不缩进 | `let Some(x) = e else { return }` | 19.1 |
| 拆元组/结构体/数组 | `let (a, b) = ..; let P { x, y } = ..;` | 19.3 |
| 或 | `1 \| 2`，`Some(1 \| 2)` | 19.3 |
| 范围 | `1..=5`、`'a'..='z'`、`..0`、`10..` | 19.3 |
| 忽略 | `_`、`_x`、`..` | 19.3 |
| 额外条件 | `pat if cond` | 19.3 |
| 同时测试并绑定 | `n @ 1..=9`、`Some(x @ (1 \| 2))` | 19.3 |
| 切片首尾 / 头 + 余下 | `[first, .., last]`、`[head, rest @ ..]` | 19.4 |
| 借用而不是移动 | 对 `&x` 匹配；老写法 `ref` / `ref mut` | 19.4 |
| 只想要布尔结果 | `matches!(x, pat if guard)` | 19.5 |
| 同一条件里串联多个 let | `if let A = a && let B = b && cond` | 19.5 |
| 用常量当模式 | `const`、`Type::CONST` | 19.5 |
| 以后可能加变体 | `#[non_exhaustive]` | 19.5 |

## 常见编译错误

| 错误码 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| E0004 | match 不穷尽 | `match b { 0..=127 => .., 128..=254 => .. }` | 补分支或 `_` |
| E0005 | `let`/`for`/参数里用了可反驳模式 | `let Some(x) = opt;` | `if let` / `let else` |
| E0023 | 变体模式的字段数不对 | `Some(a, b)` | 对齐变体定义 |
| E0026 | 结构体模式里写了不存在的字段 | `P { z, .. }` | 改字段名 |
| E0027 | 结构体模式漏字段 | `let P { x, y } = p;`（P 有 z） | 加 `..` 或列全 |
| E0029 | 范围模式的端点不是数字/char | `"a"..="z"` | 只用数字和 char |
| E0030 | 空范围 | `10..=1` | 改端点 |
| E0308 | 模式与被匹配类型不符 | `let (x, y) = (1, 2, 3);` | 对齐形状 |
| E0382 | 模式移动了值，后面又用 | `let (name, _) = user; user.0` | 对 `&user` 匹配 / `ref` / clone |
| E0408 | `\|` 各分支绑定的变量不一致 | `(x, 0) \| (0, y)` | 统一变量名 |
| E0416 | 同一个模式里重复绑定同名变量 | `(a, a)` | 改名 |
| E0527 | 数组长度与模式不符 | `let [x, y, z] = [1, 2];` | 改模式 |
| E0530 | 绑定遮蔽了 `static` | `match 5 { LIMIT => .. }`（LIMIT 是 static） | 用 `const` |
| E0658 | 用到了不稳定特性 | `box x` 模式 | 先解引用再匹配 |

下面是本机实测的几条原文（其余见各节）：

```text
error[E0416]: identifier `a` is bound more than once in the same pattern
 --> e0416.rs:1:21
  |
1 | fn main() { let (a, a) = (1, 2); println!("{a}"); }
  |                     ^ used in a pattern more than once

error[E0527]: pattern requires 3 elements but array has 2

error[E0030]: lower bound for range pattern must be less than or equal to upper bound
 --> e0030.rs:1:26
  |
1 | fn main() { match 5u32 { 10..=1 => {}, _ => {} } }
  |                          ^^^^^^ lower bound larger than upper bound
```

## 动手实验

1. `cargo run -p lab --bin c19_places`：把 `let Ok(n) = input.parse::<i32>() else { ... continue }` 里的 `continue` 换成一句 `println!`，观察 `else` 必须发散的错误。
2. `cargo run -p lab --bin c19_syntax`：把 `Point3 { x, .. }` 的 `..` 删掉，得到 E0027；把 `let _unused` 改成 `let _ = String::from("x")` 并思考何时 drop。
3. `cargo run -p lab --bin c19_slices_and_bindings`：删掉 `describe` 里的 `[]` 分支，观察 E0004 提示漏掉了 `&[]`；再给 `Some(s)` 加上 `ref`，在 2024 edition 下看报错。
4. `cargo run -p lab --bin c19_modern_patterns`：把 `128..=255` 改成 `128..=254`；把 let 链里的 `&&` 换成 `||`。
5. `cargo run -p lab --bin p01_expr_calculator`：打开 `eval.rs`，数一数里面用了哪些模式（切片模式、`|`、守卫、元组匹配、字符串字面量匹配）。

## 自测题

<details>
<summary>1. 下面哪些位置只接受不可反驳模式：<code>let</code>、<code>if let</code>、<code>for</code>、函数参数、<code>while let</code>、<code>let else</code>？</summary>

`let`、`for`、函数参数（以及闭包参数）。`if let`、`while let`、`let else` 接受可反驳模式。
</details>

<details>
<summary>2. 为什么 <code>match x { Some(y) => .. }</code> 里的 <code>y</code> 不是外层的那个 <code>y</code>？怎么和外层变量比较？</summary>

模式里的新标识符总是新变量，遮蔽外层。用守卫：`Some(n) if n == y`。
</details>

<details>
<summary>3. <code>_</code> 与 <code>_x</code> 的区别？</summary>

`_` 不绑定，不移动所有权；`_x` 是普通绑定，只是不触发"未使用"警告，会移动所有权。
</details>

<details>
<summary>4. <code>4 | 5 | 6 if y</code> 的守卫作用于哪部分？</summary>

整个 `4 | 5 | 6`，即 `(4|5|6) if y`。
</details>

<details>
<summary>5. 怎样匹配"至少两个元素，取第一个和最后一个"的切片？</summary>

`[first, .., last]`（至少两个元素；单元素需要另写 `[x]` 分支）。
</details>

<details>
<summary>6. 为什么 <code>match n { x if x &lt; 0 =&gt; .., x if x &gt;= 0 =&gt; .. }</code> 编译不过？</summary>

带守卫的分支不参与穷尽性分析，编译器认为没覆盖所有值，报 E0004。要加无守卫的兜底。
</details>

<details>
<summary>7. 默认绑定模式的触发条件是什么？2024 edition 对它做了什么收紧？</summary>

用非引用模式匹配引用值时，自动解引用并切换为 `ref`/`ref mut` 绑定。2024 起，在这种隐式借用的模式里不能再显式写 `ref`、`ref mut`、`mut` 或额外的 `&`（报错）。
</details>

<details>
<summary>8. let 链（if let ... && let ...）哪个 edition 可用？支持 <code>||</code> 吗？</summary>

edition 2024（Rust 1.88 稳定）。不支持 `||`，只能用 `&&`。
</details>

<details>
<summary>9. <code>#[non_exhaustive]</code> 对同 crate 与下游 crate 分别有什么影响？</summary>

同 crate 内无影响；下游 crate 匹配该 enum 必须写通配分支，结构体不能字面量构造/穷尽解构。
</details>

<details>
<summary>10. <code>let _ = mutex.lock();</code> 为什么是 bug？</summary>

`_` 不绑定，返回的 `MutexGuard` 立即被丢弃，锁马上释放，临界区没有保护。应写 `let _guard = mutex.lock();`。
</details>

## 关键词索引

- `@` 绑定 → 19.3
- `..`、`..=`、`..0`、`10..` → 19.3
- `_`、`_x` → 19.3
- `|`（或模式）→ 19.3
- `const` 模式、关联常量模式 → 19.5
- `#[non_exhaustive]` → 19.5
- `if let`、`while let`、`let else`、let 链 → 19.1 / 19.5
- `matches!` → 19.5
- `match` 守卫（`if`）→ 19.3
- `ref`、`ref mut` → 19.4
- `transpose` → 19.5
- 默认绑定模式 / match ergonomics → 19.4
- 切片模式 `[a, .., b]`、`rest @ ..` → 19.4
- 穷尽性（exhaustiveness）→ 19.1 / 19.5
- 可反驳 / 不可反驳（refutable / irrefutable）→ 19.2
- box patterns、deref patterns（nightly）→ 19.4

## 扩展阅读

- 官方：[ch19](https://doc.rust-lang.org/book/ch19-00-patterns.html)、[Reference: Patterns](https://doc.rust-lang.org/reference/patterns.html)、[Reference: let else（let statements）](https://doc.rust-lang.org/reference/statements.html#let-statements)、[Rust 2024 Edition Guide: if let temporary scope / match ergonomics reservations](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
- Rust By Example：[Pattern matching](https://doc.rust-lang.org/rust-by-example/flow_control/match.html)
- 社区：Rust 编译器如何做穷尽性分析——Maranget 算法（论文《Warnings for pattern matching》）；`clippy::match_*` 系列 lint（`match_like_matches_macro`、`single_match`、`manual_let_else`、`redundant_pattern_matching`）
