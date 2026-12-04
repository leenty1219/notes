# 第 3 章 常见编程概念(Common Programming Concepts)

> 对应官方：[ch03-00 Common Programming Concepts](https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html)
>
> 配套演示：
> - `cargo run -p lab --bin c03_variables`(3.1 变量、可变性、遮蔽、常量)
> - `cargo run -p lab --bin c03_integers`(整数类型、字面量、溢出的四种处理)
> - `cargo run -p lab --bin c03_floats`(浮点数、NaN、精度)
> - `cargo run -p lab --bin c03_bool_char`(bool 与 char)
> - `cargo run -p lab --bin c03_compound`(元组、单元类型、数组、切片)
> - `cargo run -p lab --bin c03_casts`(`as`、`From`、`TryFrom`、`parse`)
> - `cargo run -p lab --bin c03_functions`(3.3 函数、语句与表达式、`!`)
> - `cargo run -p lab --bin c03_comments_dbg`(3.4 注释、`dbg!`、断言)
> - `cargo run -p lab --bin c03_control_if`(`if`、`if let`、`let-else`、let 链、`matches!`)
> - `cargo run -p lab --bin c03_loops`(3.5 循环、标签、`break` 带值、区间)
> - `cargo run -p lab --bin c03_match_intro`(`match` 入门)
> - `cargo run -p lab --bin c03_const_static`(`const`、`static`、`const fn`)
> - `cargo run -p lab --bin c03_format`(格式化迷你语言)
> - `cargo run -p lab --bin c03_classics`(章末练习的完整版)
>
> 难度：入门 · 阅读时间：约 90 分钟

## 本章你会学到

这一章是 Rust 的“语法地基”。它讲的概念在几乎所有语言里都有,但 Rust 的默认值和报错方式很不一样:变量默认不可变,整数溢出在 debug 和 release 下表现不同,`if` 和 `match` 都是表达式。

- 变量默认不可变,`mut` 才允许再赋值;遮蔽(shadowing)与 `mut` 的区别
- `const` 与 `static` 的区别,`const fn` 能做什么
- 整数、浮点数、`bool`、`char` 四类标量,以及元组、数组两类复合类型
- 数字字面量的写法:下划线、进制前缀、类型后缀、`b'A'`
- 整数溢出:裸运算符的 debug/release 差异,以及 `wrapping_`、`checked_`、`saturating_`、`overflowing_` 四个方法系列
- `as` 的截断与饱和规则,`From` / `TryFrom` 做安全的数字转换,`parse::<T>()` 解析字符串
- 函数的参数、返回值、语句与表达式的区别,以及 `!`(never 类型)
- 注释三种写法(`//`、`///`、`//!`)和 `dbg!`
- `if`、`if let`、`let-else`、`while let`、`matches!` 等控制流写法
- `loop` / `while` / `for` 三种循环,循环标签,`break` 带值,区间的写法
- 格式化迷你语言:`{:>8.2}`、`{:#?}`、`{:08b}`、`{:#x}`、`{:e}`、`width$`

游戏规则已经在第 2 章讲过,这一章不再重复。下面每个小节末尾都会指向对应的 demo。

## 3.1 变量与可变性(Variables and Mutability)

### 默认不可变(Immutability)

Rust 的变量默认是**不可变**的(immutable):绑定之后不能再赋新值。编译器会在赋值时拦住你。

```rust,compile_fail,E0384
fn main() {
    let x = 5;
    x = 6; // error[E0384]: cannot assign twice to immutable variable `x`
    println!("{x}");
}
```

这样设计的理由是:大多数变量在声明之后就不该变,把“会变”标出来,读代码的人一眼就能看出哪些状态是稳定的。

> 🧠 对比：C / Java / JavaScript 里 `let` 或 `int x` 默认可变,要变成不可变需要显式写 `const` / `final`。Rust 反过来:默认不可变,需要变化时才写 `mut`。

### 用 mut 允许修改

在名字前加 `mut`,变量就能再赋值:

```rust
fn main() {
    let mut x = 5;
    assert_eq!(x, 5);
    x = 6;
    assert_eq!(x, 6);
}
```

`mut` 只改变“能不能再赋值”,它不改变类型。对 `mut` 变量做赋值时,新值必须仍是原来的类型。

```rust,compile_fail,E0308
fn main() {
    let mut s = "hello";
    s = s.len(); // error[E0308]: mismatched types(expected `&str`, found `usize`)
}
```

想换类型,要用下面的遮蔽。

> 💡 小知识：变量“不可变”不等于“值不可变”。`let v = vec![1];` 之后 `v` 不能再赋新的 `Vec`,但如果 `v` 是 `mut`,仍然可以 `v.push(2)`。是否能改内容,看的是 `mut` 有没有写在绑定上。

### 常量(Constants)

常量用 `const` 声明,名字全大写加下划线,**必须**标注类型,并且**必须**能在编译期算出值:

```rust
const SECONDS_IN_THREE_HOURS: u32 = 60 * 60 * 3;

fn main() {
    assert_eq!(SECONDS_IN_THREE_HOURS, 10_800);
}
```

常量可以放在任何作用域,包括全局。它和不可变变量的区别:

- 常量不能写 `mut`(`const mut X: i32 = 5;` 是错误)
- 常量没有运行期的内存地址;每次使用时,编译器都把它的值直接内联进去
- 常量的值只能来自编译期可求值的表达式,不能调用普通函数(只能调用 `const fn`,见 3.3 之后的 `const fn` 小节)

演示:`cargo run -p lab --bin c03_variables` 的步骤 5 打印了常量。

### 遮蔽(Shadowing)

用 `let` 再声明一个同名变量,就是**遮蔽**:旧变量被盖住,新变量从这一行开始生效。遮蔽允许换类型,这是它和 `mut` 最大的区别。

```rust
fn main() {
    let spaces = "   ";        // &str
    let spaces = spaces.len(); // usize,同名,类型变了
    assert_eq!(spaces, 3);
}
```

遮蔽的作用域只到它所在的块为止:

```rust
fn main() {
    let z = 5;
    let z = z + 1; // 6
    {
        let z = z * 2; // 12,内层块里的 z
        assert_eq!(z, 12);
    }
    assert_eq!(z, 6); // 块结束后,外层的 z 还是 6
}
```

遮蔽有一个常见用法:一步步加工数据,最后用不带 `mut` 的同名变量冻结它。

```rust
fn main() {
    let data = "  3,1,2  ";
    let data = data.trim();
    let mut data: Vec<u32> = data.split(',').map(|s| s.parse().unwrap()).collect();
    data.sort();
    let data = data; // 再遮蔽一次,不带 mut:之后不能再修改
    assert_eq!(data, vec![1, 2, 3]);
}
```

> ⚠️ 坑：遮蔽不是赋值。`let x = x + 1;` 是创造了一个新的 `x`,旧的 `x` 还在,只是被盖住;如果旧的 `x` 是 `mut`,新的 `x` 默认不是 `mut`。新手常以为“遮蔽后还能改”,其实要再写一次 `mut`。

### 先声明后赋值(延迟初始化)

可以先声明变量、之后再赋值,但编译器会检查每条路径是否都赋过值:

```rust
fn main() {
    let later: i32;
    let flag = true;
    if flag {
        later = 1;
    } else {
        later = 2;
    }
    assert_eq!(later, 1);
}
```

如果有一条路径没赋值就使用,会得到 `E0381`(`used binding isn't initialized`)。

> 💡 小知识：以 `_` 开头的变量名(如 `_unused`)告诉编译器“我故意不用它”,不会触发 unused 警告。单独的 `_` 则根本不绑定名字,值会立刻被丢弃。

演示:`cargo run -p lab --bin c03_variables`。

## 3.2 数据类型(Data Types)

Rust 是静态类型语言:每个值在编译期都有确定的类型。大多数时候编译器能推断类型,只有在有歧义时才需要你写出来(比如 `parse`)。

Rust 分两大类:

- **标量类型**(scalar):整数、浮点数、`bool`、`char`,每个值只代表一个东西
- **复合类型**(compound):元组(tuple)、数组(array)

### 整数类型(Integer Types)

| 位数 | 有符号 | 无符号 | 说明 |
|---|---|---|---|
| 8 位 | `i8`(-128 ~ 127) | `u8`(0 ~ 255) | 字节 |
| 16 位 | `i16`(-32 768 ~ 32 767) | `u16`(0 ~ 65 535) | |
| 32 位 | `i32`(-2 147 483 648 ~ 2 147 483 647) | `u32`(0 ~ 4 294 967 295) | 不写类型时的默认整数 |
| 64 位 | `i64` | `u64` | |
| 128 位 | `i128` | `u128` | |
| 平台指针宽度 | `isize` | `usize` | 64 位机器上是 64 位;数组下标和 `len()` 用 `usize` |

有符号数用**补码**(two's complement)表示。`i8` 的最小值 `-128` 的二进制是 `10000000`,`-1` 的二进制是 `11111111`。

每种整数类型都有关联常量 `MIN`、`MAX`、`BITS`:

```rust
fn main() {
    assert_eq!(u8::MAX, 255);
    assert_eq!(i8::MIN, -128);
    assert_eq!(u16::BITS, 16);
    assert_eq!(usize::BITS, usize::BITS); // 具体值取决于平台
}
```

演示:`cargo run -p lab --bin c03_integers` 的步骤 1 打印了 12 种整数的范围。

> 💡 小知识：不写类型时,整数字面量默认是 `i32`,浮点字面量默认是 `f64`。编译器会根据用法推断,例如把值传给接受 `u64` 的函数,字面量就会变成 `u64`。

### 整数字面量(Integer Literals)

| 写法 | 示例 | 值 |
|---|---|---|
| 十进制 | `98_222` | 98222 |
| 十六进制 | `0xff` | 255 |
| 八进制 | `0o77` | 63 |
| 二进制 | `0b1111_0000` | 240 |
| 字节 | `b'A'` | 65,类型是 `u8` |
| 类型后缀 | `57u8`、`1_000_i64` | 指定类型 |

下划线 `_` 只为了好读,随便放在哪里都行。

```rust
fn main() {
    assert_eq!(98_222, 98222);
    assert_eq!(0xff, 255);
    assert_eq!(0o77, 63);
    assert_eq!(0b1111_0000, 240);
    assert_eq!(b'A', 65u8);
    assert_eq!(1_000_i64, 1000);
}
```

### 整数溢出(Integer Overflow)

整数是有界的。`u8` 最大是 255,再加 1 就“溢出”。Rust 对溢出的处理分两层:

- **裸运算符** `+`、`-`、`*`:debug 构建下溢出会 **panic**;release 构建下按补码**回绕**(255 + 1 变成 0)。这样做的目的是 debug 时尽早暴露 bug,release 时不为检查付出性能代价。
- **显式方法**:四个系列在 debug 和 release 下行为**完全一致**,你自己决定溢出时怎么办。

| 方法 | 溢出时的结果 | `250_u8.方法(10)` 的结果 |
|---|---|---|
| `wrapping_add` | 回绕 | `4` |
| `checked_add` | 返回 `None` | `None` |
| `saturating_add` | 卡在边界 | `255` |
| `overflowing_add` | 返回 `(结果, 是否溢出)` | `(4, true)` |

```rust
fn main() {
    let a: u8 = 250;
    let b: u8 = 10;
    assert_eq!(a.wrapping_add(b), 4);
    assert_eq!(a.checked_add(b), None);
    assert_eq!(a.saturating_add(b), 255);
    assert_eq!(a.overflowing_add(b), (4, true));
    assert_eq!(a.checked_add(5), Some(255)); // 没溢出时 checked_add 返回 Some
}
```

`wrapping_`、`checked_`、`saturating_`、`overflowing_` 对 `sub`、`mul`、`pow`、`neg`、`abs`、`div` 等也都有。注意 `i8::MIN.abs()` 本身会溢出:`i8` 的正数最大只有 127,`-128` 的绝对值放不下。

```rust
fn main() {
    assert_eq!(i8::MIN.wrapping_abs(), -128);
    assert_eq!(i8::MIN.checked_abs(), None);
    assert_eq!(0_u8.checked_sub(1), None);
    assert_eq!(0_u8.saturating_sub(1), 0);
    assert_eq!(7_i32.checked_div(0), None); // 除零不 panic,而是 None
}
```

要亲眼看到 debug 下裸 `+` 的 panic,可以运行 `cargo run -p lab --bin c03_integers -- --overflow`。这个参数会故意触发溢出 panic,退出码是 101,这是预期行为。

> ⚠️ 坑：不要依赖 release 下的回绕。如果一段逻辑“溢出了也没关系”,应该写成 `wrapping_add` 把意图写明;如果“溢出就是 bug”,应该写成 `checked_add` 并处理 `None`。

> 🛠️ 社区实践：库代码和协议解析里,常用 `checked_*` 把溢出变成 `Option` / `Result`,再交给调用方决定。哈希、校验和、随机数等需要回绕的场景,显式用 `wrapping_*`。

演示:`cargo run -p lab --bin c03_integers` 的步骤 5 对比了四个系列。

### 浮点类型(Floating-Point Types)

Rust 有 `f32` 和 `f64` 两种浮点数,默认是 `f64`。它们遵循 IEEE-754 标准,用二进制近似十进制小数,所以有些值不能精确表示。

```rust
fn main() {
    let x = 2.0;   // f64
    let y: f32 = 3.0;
    assert!(0.1 + 0.2 != 0.3); // 二进制近似导致的,JavaScript、Python 里同样如此
    assert_eq!(x, 2.0);
    assert_eq!(y, 3.0);
}
```

浮点运算有几个特殊值:

- 除以 0 **不会 panic**,得到 `inf` 或 `-inf`;`0.0 / 0.0` 得到 `NaN`
- `NaN != NaN`,所以要判断是否为 `NaN`,用 `x.is_nan()`
- `f64` 没有实现 `Eq` 和 `Ord`,因为 `NaN` 破坏了全序关系,所以不能直接 `sort()`,也不能做 `HashMap` 的 key

```rust,compile_fail,E0277
fn main() {
    let mut v = vec![3.5, 1.0, 2.25];
    v.sort(); // error[E0277]: the trait bound `{float}: Ord` is not satisfied
}
```

排序浮点数用 `total_cmp`,它把 `NaN` 放在固定的位置:

```rust
fn main() {
    let mut v: Vec<f64> = vec![3.5, 1.0, 2.25];
    v.sort_by(|a, b| a.total_cmp(b));
    assert_eq!(v, vec![1.0, 2.25, 3.5]);
}
```

演示:`cargo run -p lab --bin c03_floats`。

> 💡 小知识：浮点数的 `Display` 不会打印多余的 `.0`,`1.0_f64` 显示为 `1`;`Debug` 会保留 `1.0`。这就是 `println!("{}", 1.0)` 和 `println!("{:?}", 1.0)` 输出不同的原因。

### 数值运算(Numeric Operations)

```rust
fn main() {
    let sum = 5 + 10;
    let difference: f64 = 95.5 - 4.3;
    let product = 4 * 30;
    let quotient: f64 = 56.7 / 32.2;
    let truncated = -5 / 3; // 整数除法向 0 取整
    let remainder = 43 % 5;
    assert_eq!(sum, 15);
    assert_eq!(product, 120);
    assert_eq!(truncated, -1);
    assert_eq!(remainder, 3);
    assert!((difference - 91.2).abs() < 1e-9);
    assert!((quotient - 1.76).abs() < 0.01);
}
```

整数和浮点数**不会自动混算**,必须显式转换:

```rust,compile_fail,E0277
fn main() {
    let n = 5;
    let r = n / 2.0; // error[E0277]: cannot divide `{integer}` by `{float}`
}
```

```rust
fn main() {
    let n = 5;
    let r = n as f64 / 2.0;
    assert_eq!(r, 2.5);
}
```

演示:`cargo run -p lab --bin c03_floats`(步骤里有数值运算)与 `cargo run -p lab --bin c03_integers`(整数方法)。

### 布尔类型(Boolean)

`bool` 只有 `true` 和 `false`,占 1 字节。Rust **没有**“非零即真”:`if 1 {}` 是类型错误。

```rust
fn main() {
    let t = true;
    let f: bool = false;
    assert_eq!(t && f, false);
    assert_eq!(t ^ f, true);      // 异或
    assert_eq!(true as i32, 1);   // bool 转整数要用 as
    assert_eq!((3 > 2).then_some("大"), Some("大"));
}
```

`&&` 和 `||` 短路:左边已经能决定结果时,右边不执行。`&` 和 `|` 在 `bool` 上**不短路**,两边都会执行。

### 字符类型(Character)

`char` 是一个 Unicode 标量值,占 **4 字节**,可以是字母、汉字、emoji。用单引号。

```rust
fn main() {
    let z = 'ℤ';
    let han = '中';
    assert_eq!(z.len_utf8(), 3);       // 在 UTF-8 里占 3 字节
    assert_eq!(han as u32, 0x4E2D);    // 码点 U+4E2D
    assert_eq!(std::mem::size_of::<char>(), 4);
    assert_eq!('\u{4E2D}', han);       // 用码点写字符
}
```

> ⚠️ 坑：屏幕上看起来是“一个字”,不等于一个 `char`。下面两种 `é` 显示一样,但 `char` 数量不同,字节也不同:

```rust
fn main() {
    assert_eq!("\u{e9}".len(), 2);            // 预组合 é,UTF-8 占 2 字节
    assert_eq!("e\u{301}".chars().count(), 2); // e + 组合重音符,2 个 char
    assert_ne!("\u{e9}", "e\u{301}");
}
```

国旗 emoji `🇨🇳` 是两个 char,肤色 emoji `🧑🏽` 也是两个 char。想按“用户眼里的字”切分,要用 `unicode-segmentation` 这个 crate。

> 🛠️ 社区实践：处理文本时,`String::len()` 返回字节数,`chars().count()` 返回 char 数,两者不要混用。终端对齐要用 `unicode-width` 来算显示宽度,因为汉字在终端里通常占 2 格。

演示:`cargo run -p lab --bin c03_bool_char`。

### 元组(Tuple)

元组把几个**类型可以不同**的值放在一起,长度固定:

```rust
fn main() {
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tup;     // 解构
    assert_eq!(x, 500);
    assert_eq!(y, 6.4);
    assert_eq!(tup.2, 1);    // 用 .0 .1 .2 访问
    assert_eq!(z, 1);
}
```

访问不存在的下标是编译错误:

```rust,compile_fail,E0609
fn main() {
    let t = (1, 2);
    let _ = t.2; // error[E0609]: no field `2` on type `({integer}, {integer})`
}
```

没有元素的元组叫**单元类型** `()`,它大小为 0,是“没有返回值”的返回值(见 3.3)。只有一个元素的元组要写逗号:`(5,)` 是元组,`(5)` 只是加了括号的 `5`。

### 数组(Array)

数组的所有元素类型相同,长度**固定**,长度是类型的一部分。数组直接放在栈上。

```rust
fn main() {
    let a = [1, 2, 3, 4, 5];
    let months = ["一月", "二月", "三月"];
    let threes = [3; 5]; // 5 个 3
    assert_eq!(a[0], 1);
    assert_eq!(threes, [3, 3, 3, 3, 3]);
    assert_eq!(months.len(), 3);
}
```

长度不同的数组是不同的类型,不能互相赋值:

```rust,compile_fail,E0308
fn main() {
    let a = [1, 2, 3];
    let b: [i32; 4] = a; // error[E0308]: mismatched types
}
```

数组下标越界,运行时会 panic。用 `get` 返回 `Option` 则不会崩溃:

```rust
fn main() {
    let a = [1, 2, 3, 4, 5];
    assert_eq!(a.get(10), None);
}
```

注意:下标是**字面量**时,编译器会直接在编译期报错(`this operation will panic at runtime`);只有下标是运行期才知道的值时,才是运行期 panic。

下标必须是 `usize`:

```rust,compile_fail,E0277
fn main() {
    let i: i32 = 1;
    let a = [1, 2, 3];
    let _ = a[i]; // error[E0277]: the type `[{integer}]` cannot be indexed by `i32`
}
```

> 💡 小知识：数组的切片 `&a[1..4]` 是一个**视图**,类型是 `&[T]`,不拥有数据。切片的细节在第 4 章讲。

演示:`cargo run -p lab --bin c03_compound`(元组、单元类型、数组、切片)。

### 类型转换(Casting)

Rust 数字之间**没有隐式转换**。有三种主要方式,安全性递减:

1. `From` / `Into`:绝不丢信息的转换,永远成功。
2. `TryFrom` / `try_into`:可能失败的转换,返回 `Result`。
3. `as`:强制转换,**从不报错**,可能截断、回绕或饱和。

```rust
fn main() {
    let small: u8 = 200;
    let big: u32 = u32::from(small);     // 不丢信息,From
    let wide: i64 = i64::from(7_i32);
    let code: u32 = u32::from('A');      // char -> u32
    assert_eq!((big, wide, code), (200, 7, 65));
}
```

```rust
fn main() {
    assert_eq!(u8::try_from(200_i32), Ok(200));
    assert!(u8::try_from(300_i32).is_err()); // 300 放不进 u8
    assert!(u8::try_from(-1_i32).is_err());  // 负数放不进 u8
}
```

`i32` 到 `i64` 有 `From`,而 `i64` 到 `i32` 没有(可能丢信息),所以 `i32::from(big_i64)` 是编译错误,应该用 `i32::try_from`。

`as` 的规则要记住:

```rust
fn main() {
    assert_eq!(300_i32 as u8, 44);       // 截断低 8 位:300 = 256 + 44
    assert_eq!(-1_i32 as u8, 255);       // 符号被当作位模式重新解释
    assert_eq!(255_u8 as i8, -1);
    assert_eq!(3.99_f64 as i32, 3);      // 浮点转整数:向 0 截断
    assert_eq!(300.0_f64 as u8, 255);    // 浮点转整数:饱和到边界
    assert_eq!(-5.0_f64 as u8, 0);
    assert_eq!(f64::NAN as i32, 0);      // NaN 转整数得 0
}
```

`as` 的限制:`char` 只能从 `u8` 直接 `as` 得到,`u32` 不行。

```rust,compile_fail,E0604
fn main() {
    let c = 66_u32 as char; // error[E0604]: only `u8` can be cast as `char`, not `u32`
}
```

字符串不能用 `as` 转数字:

```rust,compile_fail,E0606
fn main() {
    let n = "5" as i32; // error[E0606]: casting `&str` as `i32` is invalid
}
```

> ⚠️ 坑：`as` 是最容易埋 bug 的写法,因为它从不报错。能用 `From` 就用 `From`;可能丢信息就用 `try_from`;只有明确想要截断或位重解释时才用 `as`。

> 🧠 对比：Java 的 `(int) longValue` 同样静默截断;C 的隐式整数转换更宽松。Rust 不做隐式转换,所以你读到的每一个 `as` 都是有意的。

### 字符串与数字:parse

字符串转数字用 `parse::<T>()`,返回 `Result`:

```rust
fn main() {
    let n: u32 = "42".parse().unwrap();   // 类型从变量标注推断
    assert_eq!(n, 42);
    assert_eq!("42".parse::<i32>(), Ok(42));
    assert_eq!("3.14".parse::<f64>(), Ok(3.14));
    assert_eq!("true".parse::<bool>(), Ok(true));
    assert_eq!("x".parse::<char>(), Ok('x'));
}
```

`parse` 对输入很严格:任何空白(包括结尾的 `\n`)都是非法字符,所以读取用户输入后要先 `trim()`。

```rust
fn main() {
    assert!("5\n".parse::<u32>().is_err());
    assert_eq!("5\n".trim().parse::<u32>(), Ok(5));
    assert!("abc".parse::<f64>().is_err());
    assert_eq!("+7".parse::<u32>(), Ok(7)); // 正号可以
    assert!("-7".parse::<u32>().is_err());  // 无符号类型不接受负号
    assert!("65536".parse::<u16>().is_err()); // 超出 u16 范围
}
```

数字转字符串用 `to_string()` 或 `format!`。

演示:`cargo run -p lab --bin c03_casts`(四种转换方式的完整对比)。

## 3.3 函数(Functions)

函数用 `fn` 声明。函数名和参数名用 `snake_case`。

```rust
fn main() {
    another_function();
    print_labeled(5, 'h');
}

fn another_function() {
    println!("我是 another_function");
}

fn print_labeled(value: i32, unit_label: char) {
    println!("测量值是 {value}{unit_label}");
}
```

### 参数必须标注类型

Rust 要求每个函数参数都写类型。这让编译器不需要推断函数签名,也让函数接口在阅读时一目了然。

```rust,compile_fail,E0061
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let _ = add(1); // error[E0061]: this function takes 2 arguments but 1 argument was supplied
}
```

Rust 没有默认参数、没有函数重载、没有可变参数。需要这些能力时,用结构体、`Option`、泛型或宏代替。

### 语句与表达式(Statements and Expressions)

Rust 是**基于表达式**的语言。

- **语句**(statement)执行某个动作,没有返回值。`let y = 6;` 是语句。
- **表达式**(expression)会求值,产生一个值。`5 + 6`、`{ let x = 3; x + 1 }`、`if`、`match` 都是表达式。

块 `{ ... }` 的值是**最后一个没有分号的表达式**。加上分号,它就变成语句,块的值变成 `()`。

```rust
fn main() {
    let y = {
        let x = 3;   // 语句
        x + 1        // 表达式,没有分号,块的值是 4
    };
    assert_eq!(y, 4);
}
```

```rust
fn main() {
    let z = {
        let x = 3;
        x + 1;       // 加了分号,变成语句
    };
    assert_eq!(z, ());
}
```

`let` 是语句,所以不能把它当表达式用。`let x = (let y = 6);` 会报解析错误。

> 🧠 对比：C 的 `x = y = 6;` 是链式赋值。Rust 的赋值 `=` 也是表达式,但它的值是 `()`,所以 `let a = b = 6;` 能编译,却让 `a` 变成 `()`,不是 6。

### 返回值

函数的返回类型写在 `->` 后面。函数体最后一个没有分号的表达式就是返回值,不必写 `return`。

```rust
fn plus_one(x: i32) -> i32 {
    x + 1 // 没有分号:这是返回值
}

fn main() {
    assert_eq!(plus_one(5), 6);
}
```

最经典的新手错误是在返回表达式后面加了分号:

```rust,compile_fail,E0308
fn plus_one(x: i32) -> i32 {
    x + 1; // 分号让函数体的值变成 ()
}

fn main() {
    let _ = plus_one(5);
}
```

编译器会提示 "remove this semicolon to return this value"。

`return` 用于提前返回:

```rust
fn first_even(xs: &[i32]) -> Option<i32> {
    for &x in xs {
        if x % 2 == 0 {
            return Some(x); // 提前返回
        }
    }
    None // 末尾表达式
}

fn main() {
    assert_eq!(first_even(&[1, 3, 4, 6]), Some(4));
    assert_eq!(first_even(&[1, 3]), None);
}
```

> 💡 小知识：想返回多个值,用元组。`fn div_rem(a: i32, b: i32) -> (i32, i32)` 之后用解构 `let (q, r) = div_rem(17, 5);` 接收。

### `!`(never 类型)

`!` 读作 never,表示“这里永远不会正常返回”。`panic!`、`return`、`break`、`continue`、`loop {}`(没有 `break` 的死循环)的类型都是 `!`。

`!` 能被强制转换成任何类型,所以可以放在 `match` 的某个分支里:

```rust
fn fail(msg: &str) -> ! {
    panic!("致命错误:{msg}")
}

fn main() {
    let n: i32 = match "42".parse::<i32>() {
        Ok(v) => v,
        Err(_) => fail("无法解析"), // fail 返回 !,可以当作 i32 使用
    };
    assert_eq!(n, 42);
}
```

`let x: i32 = panic!();` 这种写法之所以合法,也是因为 `panic!` 的类型是 `!`。

> 🔍 想不起名字时：`!` 叫 never type 或 “bottom type”。它和 `()` 不同:`()` 是只有一个值的类型,`!` 是一个没有值的类型。

### 函数指针

函数名可以赋给“函数指针”类型 `fn(i32) -> i32`,然后当作值传递:

```rust
fn square(x: i32) -> i32 {
    x * x
}

fn apply_twice(f: fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

fn main() {
    let f: fn(i32) -> i32 = square;
    assert_eq!(f(7), 49);
    assert_eq!(apply_twice(square, 3), 81);
}
```

闭包也能传进接受函数指针的地方,只要它不捕获环境。

演示:`cargo run -p lab --bin c03_functions`。

## 3.4 注释(Comments)

Rust 的普通注释和 C 类似,但有三种额外的文档注释。

```rust
// 行注释:到行尾为止

/* 块注释
   可以写多行 */

/* Rust 的块注释可以嵌套:/* 内层 */ 外层仍然有效 */

/// 文档注释:描述紧跟在后面的东西(函数、结构体……)。
/// 支持 Markdown。
fn documented() {}

//! 内部文档注释:描述包含它的东西。通常只出现在文件开头,
//! 比如 `lib.rs` 或 `main.rs`。
```

`///` 和 `//!` 的内容会被 `cargo doc` 渲染成网页,而且其中的 ```` ```rust ```` 代码块会在 `cargo test` 时作为测试运行(第 11 章会讲)。

注释的一般建议:

- 注释写“为什么”,代码已经说明了“做什么”
- 公开的函数写 `///`,说明参数、返回值和会 panic 的情况
- 过时的注释比没有注释更糟

> 🛠️ 社区实践：函数文档里常用 `# Panics`、`# Errors`、`# Safety` 小节,标准库就是这样写的。

### dbg! 与断言

`dbg!` 是调试利器。它把**文件名:行号、表达式原文、值**写到 stderr,并且把值原样返回,所以可以套在表达式外面而不改变程序行为:

```rust
fn main() {
    let w = dbg!(2 * 3); // stderr: [src/main.rs:2:13] 2 * 3 = 6
    assert_eq!(w, 6);
}
```

`dbg!` 会拿走非 `Copy` 类型参数的所有权。想继续用就写 `dbg!(&x)`。

`debug_assert!` 只在 debug 构建下检查,release 构建会把它整个去掉:

```rust
fn main() {
    debug_assert!(1 + 1 == 2);
}
```

演示:`cargo run -p lab --bin c03_comments_dbg`。`cargo doc -p lab --bin c03_comments_dbg --no-deps --document-private-items --open` 可以看到文档注释渲染后的样子。

## 3.5 控制流(Control Flow)

### if 表达式

`if` 的条件**必须是 `bool`**,条件不需要括号,但花括号必须有。

```rust
fn main() {
    let number = 6;
    if number % 4 == 0 {
        println!("number 能被 4 整除");
    } else if number % 3 == 0 {
        println!("number 能被 3 整除");
    } else {
        println!("number 不能被 4 或 3 整除");
    }
}
```

```rust,compile_fail,E0308
fn main() {
    let n = 3;
    if n { // error[E0308]: mismatched types(expected `bool`, found integer)
    }
}
```

要判断非零,要写 `if n != 0`。

`if` 是表达式,可以放在 `let` 的右边。两个分支的类型必须相同:

```rust
fn main() {
    let condition = true;
    let number = if condition { 5 } else { 6 };
    assert_eq!(number, 5);
}
```

```rust,compile_fail,E0308
fn main() {
    let x = if true { 5 } else { "six" }; // error[E0308]: `if` and `else` have incompatible types
}
```

带值的 `if` 必须有 `else`:

```rust,compile_fail,E0317
fn main() {
    let x = if true { 5 }; // error[E0317]: `if` may be missing an `else` clause
}
```

### if let:只关心一种模式

`if let` 是只处理一种模式的 `match`:

```rust
fn main() {
    let config_max = Some(3u8);
    if let Some(max) = config_max {
        assert_eq!(max, 3);
    } else {
        panic!("没有配置");
    }
}
```

`matches!` 宏只回答“是不是”,不取出里面的值:

```rust
fn main() {
    assert!(matches!(Some(3), Some(n) if n > 2));
    assert!(matches!('c', 'a'..='f'));
}
```

### let-else:不匹配就提前退出

`let ... else` 在模式不匹配时执行 `else` 块。`else` 块必须发散(`return`、`break`、`continue`、`panic!`),这样成功路径不需要额外缩进:

```rust
fn parse_port(s: &str) -> Option<u16> {
    let Ok(port) = s.trim().parse::<u16>() else {
        return None;
    };
    Some(port)
}

fn main() {
    assert_eq!(parse_port(" 443 "), Some(443));
    assert_eq!(parse_port("70000"), None);
}
```

### let 链(let chains)

2024 版次起,`if` 和 `while` 的条件里可以用 `&&` 连接多个条件和 `let` 模式:

```rust
fn main() {
    let x = Some(10);
    let y = Some(5);
    if let Some(a) = x && let Some(b) = y && a > b {
        assert_eq!(a + b, 15);
    }
}
```

本仓库的 `edition = "2024"`,所以这个写法可以直接用。第 2 章的 `Cargo.toml` 里就是这个版次。

演示:`cargo run -p lab --bin c03_control_if`。

### 循环:loop、while、for

Rust 有三种循环:

- `loop`:无限循环,直到 `break`
- `while`:条件为真时循环
- `for`:遍历迭代器,日常写法里占大多数

```rust
fn main() {
    // loop:无限循环,靠 break 退出
    let mut counter = 0;
    loop {
        counter += 1;
        if counter == 3 {
            break;
        }
    }
    assert_eq!(counter, 3);

    // while:条件循环
    let mut number = 3;
    while number != 0 {
        number -= 1;
    }
    assert_eq!(number, 0);
}
```

`for` 遍历区间、数组和集合:

```rust
fn main() {
    let a = [10, 20, 30, 40, 50];
    for element in a {
        print!("{element} ");
    }
    for element in &a {
        // element 是 &i32
        let _ = element;
    }
    for (index, value) in a.iter().enumerate() {
        let _ = (index, value);
    }
    println!();
}
```

遍历数组用 `for x in a` 或 `for x in &a`,不要用下标循环。下标循环每次都要检查越界,而且下标算错了会 panic。

```rust
fn main() {
    let a = [10, 20, 30];
    let mut sum = 0;
    for i in 0..a.len() {
        sum += a[i]; // 能用,但不如直接遍历
    }
    assert_eq!(sum, 60);
}
```

### 区间(Ranges)

`a..b` 是**半开区间**,不含 `b`;`a..=b` 是**闭区间**,含 `b`。

```rust
fn main() {
    let mut s = Vec::new();
    for n in 1..4 {
        s.push(n);
    }
    assert_eq!(s, vec![1, 2, 3]);

    let closed: Vec<i32> = (1..=4).collect();
    assert_eq!(closed, vec![1, 2, 3, 4]);

    let down: Vec<i32> = (1..4).rev().collect();
    assert_eq!(down, vec![3, 2, 1]);

    let stepped: Vec<i32> = (0..10).step_by(3).collect();
    assert_eq!(stepped, vec![0, 3, 6, 9]);
}
```

空区间不会报错,也不会执行循环体:`(5..0)` 的迭代次数是 0。要倒着数,用 `(0..5).rev()`,不要写 `5..0`。

### 循环标签(Loop Labels)

标签 `'name:` 让内层的 `break` 或 `continue` 直接跳到外层:

```rust
fn main() {
    let grid = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
    let mut found = None;
    'rows: for (r, row) in grid.iter().enumerate() {
        for (c, &v) in row.iter().enumerate() {
            if v == 6 {
                found = Some((r, c));
                break 'rows; // 直接跳出外层
            }
        }
    }
    assert_eq!(found, Some((1, 2)));
}
```

### break 带值

`loop` 可以用 `break 值;` 把值交给整个 `loop` 表达式。`while` 和 `for` 不行,因为它们可能一次都不执行。

```rust
fn main() {
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2;
        }
    };
    assert_eq!(result, 20);
}
```

```rust,compile_fail,E0571
fn main() {
    let x = while true {
        break 5; // error[E0571]: `break` with value from a `while` loop
    };
}
```

带标签的块也能 `break` 出值(Rust 1.65 起):

```rust
fn classify(n: i32) -> &'static str {
    'check: {
        if n < 0 {
            break 'check "负数";
        }
        if n == 0 {
            break 'check "零";
        }
        "正数" // 块的最后一个表达式是默认值
    }
}

fn main() {
    assert_eq!(classify(-3), "负数");
    assert_eq!(classify(0), "零");
    assert_eq!(classify(9), "正数");
}
```

### while let:模式不匹配时结束

`while let` 反复匹配模式,模式不再匹配时结束。常用于栈、队列和迭代器:

```rust
fn main() {
    let mut stack = vec![1, 2, 3];
    let mut popped = Vec::new();
    while let Some(top) = stack.pop() {
        popped.push(top);
    }
    assert_eq!(popped, vec![3, 2, 1]);
    assert!(stack.is_empty());
}
```

### 用 match 处理多分支

`match` 是第 6 章的主角,这里只看入门形式。`match` 是表达式,分支从上到下匹配,第一个命中的执行。它必须**穷尽**所有可能的值,`_` 表示“其他所有”。

```rust
fn describe(n: i32) -> &'static str {
    match n {
        0 => "零",
        n if n > 0 => "正数",
        _ => "负数",
    }
}

fn main() {
    assert_eq!(describe(0), "零");
    assert_eq!(describe(5), "正数");
    assert_eq!(describe(-5), "负数");
}
```

```rust,compile_fail,E0004
fn describe(n: i32) -> &'static str {
    match n {
        0 => "零",
        n if n > 0 => "正数",
        // 缺少 `_`:守卫 `if` 不算穷尽,负数没有被覆盖
    }
}

fn main() {
    let _ = describe(1);
}
```

演示:`cargo run -p lab --bin c03_loops`(循环、标签、break 带值、区间、`while let`)与 `cargo run -p lab --bin c03_match_intro`(`match` 入门)。

## 声明常量与静态变量(Constants and Statics)

这一部分是官方书之外的补充,但和 3.1 的常量紧密相关。

### const 与 static 的区别

| | `const` | `static` |
|---|---|---|
| 内存 | 没有固定地址,每次使用都内联 | 整个程序只有一份,地址固定 |
| 可变性 | 不可变 | 默认不可变;可变要 `static mut` + `unsafe`,或用原子类型、`Mutex` |
| 初始化 | 编译期求值 | 编译期求值 |
| 类型标注 | 必须 | 必须 |

```rust
static APP_NAME: &str = "rust-lab";
const LIMIT: u32 = 100;

fn main() {
    assert_eq!(APP_NAME, "rust-lab");
    assert_eq!(LIMIT, 100);
}
```

> 🧠 对比：`const` 近似 C 的 `#define`,`static` 近似 C 的全局变量。Swift 的全局 `let` 更接近 Rust 的 `static` 不可变版本。

### const fn

`const fn` 是可以在编译期调用的函数。它的结果可以用来初始化 `const`、`static` 和数组长度:

```rust
const fn square(x: u32) -> u32 {
    x * x
}

const NINE: u32 = square(3);
const LOOKUP: [u32; 4] = [square(0), square(1), square(2), square(3)];

fn main() {
    assert_eq!(NINE, 9);
    assert_eq!(LOOKUP, [0, 1, 4, 9]);
    assert_eq!(square(5), 25); // 运行期也能正常调用
}
```

`const fn` 里能做的事是受限的。`println!`、`vec!`、堆分配都不行:

```rust,compile_fail,E0015
const fn show(x: u32) -> u32 {
    println!("{x}"); // error[E0015]: cannot call non-const formatting macro in constant functions
    x
}

fn main() {
    let _ = show(1);
}
```

### 全局可变状态

`static mut` 读写需要 `unsafe`,在 2024 版次里对它取引用也会报错。通常用原子类型替代:

```rust
use std::sync::atomic::{AtomicU32, Ordering};

static CALL_COUNT: AtomicU32 = AtomicU32::new(0);

fn bump() -> u32 {
    CALL_COUNT.fetch_add(1, Ordering::Relaxed) + 1
}

fn main() {
    bump();
    bump();
    assert_eq!(bump(), 3);
}
```

```rust,compile_fail,E0133
static mut COUNTER: u32 = 0;

fn main() {
    COUNTER += 1; // error[E0133]: use of mutable static is unsafe and requires unsafe block
}
```

`vec!` 和 `String` 这类要堆分配的值不能放进 `const`。全局的 `Vec`、`HashMap` 要用 `LazyLock` 或 `OnceLock`,它们在第一次使用时才初始化。

演示:`cargo run -p lab --bin c03_const_static`。

## 格式化输出(Formatting)

`println!`、`format!`、`print!`、`write!` 共用同一套格式串语法。格式串的结构是:

```text
{ 参数 : 填充 对齐 符号 # 0 宽度 .精度 类型 }
```

每一部分都可以省略。

| 部分 | 含义 | 例子 |
|---|---|---|
| 参数 | 序号、名字,或留空按顺序 | `{0}`、`{name}`、`{}` |
| 对齐 | `<` 左、`^` 居中、`>` 右 | `{:>8}` |
| 填充 | 对齐时用的字符(放在对齐符号前) | `{:*^9}` |
| 符号 | `+` 强制显示正号 | `{:+}` |
| `#` | 备用格式:加进制前缀、多行美化 | `{:#x}`、`{:#?}` |
| `0` | 用 0 补宽度 | `{:08b}` |
| 宽度 | 最小宽度,可以是字面量或变量 | `{:8}`、`{:width$}` |
| 精度 | 浮点的小数位,字符串的最大长度 | `{:.2}`、`{:.3}` |
| 类型 | 空=Display,`?`=Debug,`x` `X` `o` `b` `e` `E` `p` | `{:x}`、`{:?}`、`{:e}` |

### 基础占位符

```rust
fn main() {
    let name = "Ferris";
    assert_eq!(format!("{} {}", "a", "b"), "a b");
    assert_eq!(format!("{1} {0} {1}", "a", "b"), "b a b");
    assert_eq!(format!("{name}!"), "Ferris!"); // 内联捕获变量名
    assert_eq!(format!("{0} {0}", 7), "7 7");
}
```

表达式不能直接写进花括号,要先算出来再当参数传进去:

```rust
fn main() {
    let total = 1 + 2;
    assert_eq!(format!("{total}"), "3");
}
```

### 进制与类型字母

```rust
fn main() {
    assert_eq!(format!("{:x}", 255), "ff");
    assert_eq!(format!("{:X}", 255), "FF");
    assert_eq!(format!("{:o}", 255), "377");
    assert_eq!(format!("{:b}", 5), "101");
    assert_eq!(format!("{:#x}", 255), "0xff");
    assert_eq!(format!("{:#b}", 5), "0b101");
    assert_eq!(format!("{:08b}", 5_u8), "00000101");
    assert_eq!(format!("{:#06x}", 255), "0x00ff");
    assert_eq!(format!("{:e}", 1234.5), "1.2345e3");
    assert_eq!(format!("{:x}", -1_i8), "ff"); // 负数按补码显示
}
```

### 宽度、对齐、填充

```rust
fn main() {
    assert_eq!(format!("[{:8}]", 42), "[      42]");   // 数字默认右对齐
    assert_eq!(format!("[{:8}]", "ab"), "[ab      ]"); // 字符串默认左对齐
    assert_eq!(format!("[{:<8}]", 42), "[42      ]");
    assert_eq!(format!("[{:^8}]", "ab"), "[   ab   ]");
    assert_eq!(format!("[{:*^9}]", "mid"), "[***mid***]");
    assert_eq!(format!("[{:0>5}]", 42), "[00042]");
    assert_eq!(format!("[{:05}]", -42), "[-0042]"); // 0 补位时符号在最前
}
```

### 精度(precision)

浮点的精度是小数位数,字符串的精度是最多保留的字符数:

```rust
fn main() {
    let pi = 3.14159;
    assert_eq!(format!("{:.2}", pi), "3.14");
    assert_eq!(format!("{:>8.2}", pi), "    3.14");
    assert_eq!(format!("{:<8.3}", pi), "3.142   ");
    assert_eq!(format!("{:08.3}", pi), "0003.142");
    assert_eq!(format!("{:+.1}", pi), "+3.1");
    assert_eq!(format!("{:.3}", "abcdef"), "abc");
}
```

> ⚠️ 坑：浮点精度是按二进制近似值舍入的。`format!("{:.2}", 2.675)` 得到 `2.67`,因为 `2.675` 实际存成了 `2.67499…`。不要指望它像小学算术那样四舍五入。

### 宽度与精度来自变量

宽度和精度可以写成 `name$`、`序号$`,或者用 `.*` 从参数里取:

```rust
fn main() {
    let width = 8;
    let precision = 2;
    assert_eq!(format!("[{:>width$.precision$}]", 3.14159), "[    3.14]");
    assert_eq!(format!("[{:>w$}]", 7, w = 4), "[   7]");
    assert_eq!(format!("[{:>1$}]", 7, 4), "[   7]");   // 序号 1 的参数当宽度
    assert_eq!(format!("{:.*}", 2, 3.14159), "3.14"); // 先给精度,再给值
}
```

### Debug 与美化 Debug

`{}` 需要类型实现 `Display`;`{:?}` 需要实现 `Debug`。自定义类型用 `#[derive(Debug)]` 得到 `Debug`。

```rust
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 1, y: -2 };
    assert_eq!(format!("{:?}", p), "Point { x: 1, y: -2 }");
    assert_eq!(format!("{:#?}", vec![1]), "[\n    1,\n]");
}
```

`{:#?}` 是多行美化输出,嵌套结构会逐级缩进,调试大结构时很有用。

```rust,compile_fail,E0277
struct P;

fn main() {
    println!("{}", P); // error[E0277]: `P` doesn't implement `std::fmt::Display`
}
```

```rust,compile_fail,E0277
struct P;

fn main() {
    println!("{:?}", P); // error[E0277]: `P` doesn't implement `Debug`
}
```

### 格式串的常见错误

```rust,compile_fail,E0425
fn main() {
    println!("{:>w$}", 1); // error[E0425]: cannot find value `w` in this scope
}
```

> ⚠️ 坑：宽度按**字符个数**补空格,不按终端显示宽度。汉字在终端里通常占 2 格,所以中英混排的表格会错位。要对齐中文表格,用 `unicode-width` 计算显示宽度。

> 🛠️ 社区实践：需要对齐的命令行表格,先算好每列的最大显示宽度,再用 `{:<w$}` 输出;只有纯 ASCII 内容才能直接依赖格式串的宽度。

演示:`cargo run -p lab --bin c03_format`(格式化迷你语言的每一行都是“格式串 → 结果”)。

## 章末练习(Exercises)

官方书在第 3 章末尾建议三个练习:温度转换、斐波那契、圣诞十二天。`c03_classics` 把它们做成了完整程序,另外还有 FizzBuzz 和一个小统计表。

- 温度转换:用 `f64` 做华氏与摄氏之间的转换
- 斐波那契:用 `u64` 加 `checked_add`,在第 94 项附近溢出时返回 `None`
- 圣诞十二天:用数组存礼物,用循环拼出歌词
- FizzBuzz:用 `match` 处理 3、5 以及两者的组合

演示:`cargo run -p lab --bin c03_classics`。

## 速查表

| 想做什么 | 写法 | 见哪一节 |
|---|---|---|
| 声明可变变量 | `let mut x = 5;` | 3.1 |
| 声明常量 | `const MAX: u32 = 100;` | 3.1 |
| 同名新变量换类型 | `let s = s.len();` | 3.1 遮蔽 |
| 整数字面量带下划线 | `1_000_000` | 3.2 整数字面量 |
| 十六进制、二进制、字节 | `0xff`、`0b1010`、`b'A'` | 3.2 整数字面量 |
| 溢出时回绕 | `a.wrapping_add(b)` | 3.2 整数溢出 |
| 溢出时返回 None | `a.checked_add(b)` | 3.2 整数溢出 |
| 溢出时卡在边界 | `a.saturating_add(b)` | 3.2 整数溢出 |
| 不丢信息的数字转换 | `i64::from(x)` | 3.2 类型转换 |
| 可能失败的数字转换 | `u8::try_from(x)` | 3.2 类型转换 |
| 字符串转数字 | `"42".parse::<i32>()` | 3.2 parse |
| 元组解构 | `let (a, b) = t;` | 3.2 元组 |
| 固定长度数组 | `[3; 5]` | 3.2 数组 |
| 函数返回值 | 末尾写表达式,不加分号 | 3.3 返回值 |
| 永不返回的函数 | `fn f() -> !` | 3.3 `!` |
| 文档注释 | `///`、`//!` | 3.4 注释 |
| 打印表达式和值 | `dbg!(expr)` | 3.4 dbg! |
| if 当表达式用 | `let x = if c { 1 } else { 2 };` | 3.5 if |
| 只匹配一种情况 | `if let Some(v) = x { }` | 3.5 if let |
| 不匹配就提前退出 | `let Some(v) = x else { return; };` | 3.5 let-else |
| 只判断是否匹配 | `matches!(x, Some(_))` | 3.5 matches! |
| 无限循环带返回值 | `loop { break 值; }` | 3.5 break 带值 |
| 跳出多层循环 | `'outer: for ... { break 'outer; }` | 3.5 循环标签 |
| 循环弹出直到空 | `while let Some(x) = v.pop() { }` | 3.5 while let |
| 倒着数 | `(0..n).rev()` | 3.5 区间 |
| 编译期函数 | `const fn f() -> u32 { }` | 常量与静态变量 |
| 全局计数器 | `static C: AtomicU32 = AtomicU32::new(0);` | 常量与静态变量 |
| 固定宽度格式化 | `format!("{:>8.2}", x)` | 格式化输出 |
| 二进制补零 | `format!("{:08b}", x)` | 格式化输出 |
| 带进制前缀 | `format!("{:#x}", x)` | 格式化输出 |
| 科学计数法 | `format!("{:e}", x)` | 格式化输出 |
| 宽度来自变量 | `format!("{:>w$}", x, w = 8)` | 格式化输出 |
| 多行美化调试 | `format!("{:#?}", x)` | 格式化输出 |

## 常见编译错误

| 错误码 | 含义 | 常见原因 | 修法 | 见哪一节 |
|---|---|---|---|---|
| `E0384` | cannot assign twice to immutable variable | 对不可变变量赋值 | 加 `mut`,或改用遮蔽 | 3.1 |
| `E0308` | mismatched types | 类型不匹配;函数末尾多了分号;`if` 两分支类型不同 | 去掉分号,或统一类型 | 3.1、3.3、3.5 |
| `E0277` | trait bound not satisfied | 整数和浮点混算;对 `f64` 调用 `sort`;下标不是 `usize` | 显式 `as` 或 `From`;用 `total_cmp`;下标用 `usize` | 3.2 |
| `E0604` | only `u8` can be cast as `char` | `u32 as char` | 先用 `char::from_u32` | 3.2 |
| `E0606` | casting is invalid | 字符串直接 `as` 数字 | 用 `parse` | 3.2 |
| `E0609` | no field on type | 元组下标越界 | 检查元组长度 | 3.2 |
| `E0061` | wrong number of arguments | 调用时参数个数不对 | 补齐参数 | 3.3 |
| `E0317` | `if` may be missing an `else` | 带值的 `if` 没有 `else` | 补上 `else` | 3.5 |
| `E0571` | `break` with value from `while` | `while` 里 `break` 带值 | 改用 `loop` | 3.5 |
| `E0004` | non-exhaustive patterns | `match` 没覆盖所有值 | 加 `_` 或补分支 | 3.5 |
| `E0425` | cannot find value | 变量在作用域外使用;格式串里的宽度变量没定义 | 检查作用域与名字 | 3.1、格式化 |
| `E0015` | cannot call non-const function in constant | `const` / `const fn` 里调用了运行期函数 | 改用运行期代码或 `static` + `LazyLock` | 常量与静态变量 |
| `E0133` | use of mutable static is unsafe | 读写 `static mut` 没有 `unsafe` | 改用原子类型 | 常量与静态变量 |
| `E0596` | cannot borrow as mutable | 对不可变绑定调用需要 `&mut self` 的方法 | 加 `mut` | 3.1 |
| `E0382` | borrow of moved value | `dbg!(x)` 拿走了所有权 | 写 `dbg!(&x)` | 3.4 |

## 动手实验

每个 demo 都有头注释,列出了“试着改改”的实验,每条都写了预期的报错。建议按顺序做:

1. `cargo run -p lab --bin c03_variables`:改一个 `let` 为 `mut`,再尝试对不可变变量赋值,看 `E0384`。
2. `cargo run -p lab --bin c03_integers`:在 debug 下运行 `-- --overflow`,看 panic;再用 `cargo run -p lab --bin c03_integers --release` 对比(release 下的结果 [未验证])。
3. `cargo run -p lab --bin c03_casts`:把 `u8::try_from(300_i32)` 换成 `300_i32 as u8`,观察静默截断成 44。
4. `cargo run -p lab --bin c03_functions`:在 `plus_one` 的表达式后面加分号,看 `E0308` 的提示。
5. `cargo run -p lab --bin c03_loops`:写一个 `for i in (0..10).step_by(0) {}`,观察 panic。
6. `cargo run -p lab --bin c03_control_if`:把 let 链改回嵌套的 `if let`,比较缩进差异。
7. `cargo run -p lab --bin c03_format`:对中文字符串使用 `{:^10}`,观察宽度为什么对不齐。
8. `cargo run -p lab --bin c03_classics`:把斐波那契里的 `checked_add` 换成 `+`,在 debug 和 release 下各跑一次。

## 自测题

1. 为什么 `mut` 不能把 `let s = "a";` 改成 `s = 5;`,而遮蔽可以?

<details>
<summary>答案</summary>

`mut` 只允许给同一个变量赋**同类型**的新值。`let s = 5;` 声明的是一个新变量,它和旧的 `s` 同名,但类型可以不同。遮蔽本质上是新变量,所以允许换类型。
</details>

2. `const` 和 `static` 各有什么区别?什么时候用哪一个?

<details>
<summary>答案</summary>

`const` 是编译期常量,每次使用都内联,没有固定地址。`static` 在程序里只有一份,地址固定,可以用来放全局计数器或全局配置。不需要固定地址的值用 `const`;需要共享状态时用 `static`,并配合原子类型或 `OnceLock` 之类的同步原语。
</details>

3. `250_u8 + 10` 在 debug 和 release 下分别是什么结果?怎样让两种模式下行为一致?

<details>
<summary>答案</summary>

debug 下 panic(`attempt to add with overflow`),release 下回绕得到 `4`。要让两种模式行为一致,用显式方法:`wrapping_add` 得到 `4`,`checked_add` 得到 `None`,`saturating_add` 得到 `255`。
</details>

4. `300_i32 as u8` 和 `u8::try_from(300_i32)` 有什么区别?

<details>
<summary>答案</summary>

`as` 截断低 8 位,结果是 `44`,不报错。`try_from` 返回 `Err(TryFromIntError)`,因为 300 放不进 `u8`。能失败的转换应该用 `try_from`,让调用方处理错误。
</details>

5. `let x = if c { 1 } else { "two" };` 为什么不能编译?`if` 的条件为什么必须是 `bool`?

<details>
<summary>答案</summary>

`if` 是表达式,两个分支的类型必须相同,`1` 是整数而 `"two"` 是 `&str`,所以报 `E0308`。Rust 没有“非零即真”,条件必须明确是 `bool`,避免把整数误当成布尔值。
</details>

6. `loop` 能 `break 值`,而 `while` 和 `for` 不能。为什么?

<details>
<summary>答案</summary>

`loop` 只有通过 `break` 才会结束,所以它的值一定由某个 `break` 给出。`while` 和 `for` 可能一次都不执行,那时没有 `break` 可以提供值,所以它们的结果只能是 `()`。
</details>

7. `let ... else` 里的 `else` 块为什么必须发散?

<details>
<summary>答案</summary>

成功路径要求模式已经匹配,变量已经绑定。如果 `else` 块能继续往下走,后面的代码就拿不到绑定的变量。所以 `else` 块必须用 `return`、`break`、`continue` 或 `panic!` 离开当前作用域,类型是 `!`。
</details>

8. `"5\n".parse::<u32>()` 为什么失败?应该怎么写?

<details>
<summary>答案</summary>

`parse` 对输入很严格,`\n` 是非法字符。读取用户输入时,先 `trim()` 去掉首尾空白,再 `parse`:`"5\n".trim().parse::<u32>()` 得到 `Ok(5)`。
</details>

## 关键词索引

| 术语 | 说明 | 章节 |
|---|---|---|
| `!`(never 类型) | 永不正常返回的类型 | 3.3 |
| `[T; N]` | 定长数组 | 3.2 |
| `as` | 强制类型转换,从不报错 | 3.2 |
| `b'A'` | 字节字面量,类型 `u8` | 3.2 |
| `bool` | 布尔类型 | 3.2 |
| `break` | 跳出循环,可带值 | 3.5 |
| `char` | Unicode 标量值,4 字节 | 3.2 |
| `checked_*` | 溢出时返回 `None` 的方法系列 | 3.2 |
| `const` | 编译期常量 | 3.1 |
| `const fn` | 可在编译期调用的函数 | 常量与静态变量 |
| `continue` | 跳过本轮剩余部分 | 3.5 |
| `dbg!` | 打印表达式和值到 stderr,并返回该值 | 3.4 |
| `debug_assert!` | 只在 debug 构建下检查的断言 | 3.4 |
| `else`(let-else) | 模式不匹配时执行,必须发散 | 3.5 |
| `f32` / `f64` | 浮点类型 | 3.2 |
| `for` | 遍历迭代器 | 3.5 |
| `From` / `Into` | 不丢信息的类型转换 | 3.2 |
| 格式串 | `{}` 占位符与格式说明 | 格式化输出 |
| `if let` | 只匹配一种模式的 `if` | 3.5 |
| `i32` / `i64` / ... | 有符号整数类型 | 3.2 |
| `let` | 声明变量 | 3.1 |
| let 链 | `if` 条件里用 `&&` 连接 `let` | 3.5 |
| `loop` | 无限循环 | 3.5 |
| `matches!` | 判断值是否匹配模式 | 3.5 |
| `match` | 穷尽式模式匹配 | 3.5 |
| `mut` | 允许再赋值 | 3.1 |
| `parse` | 字符串转其他类型 | 3.2 |
| 遮蔽(shadowing) | 同名新变量覆盖旧变量 | 3.1 |
| `saturating_*` | 溢出时卡在边界的方法系列 | 3.2 |
| `static` | 全局唯一、地址固定的变量 | 常量与静态变量 |
| 语句与表达式 | 语句无值,表达式有值 | 3.3 |
| 切片 `&[T]` | 数组的一段视图 | 3.2 |
| `TryFrom` / `try_into` | 可能失败的类型转换 | 3.2 |
| 元组 | 长度固定、类型可不同的组合 | 3.2 |
| 单元类型 `()` | 零大小,表示“没有值” | 3.3 |
| `u8` / `u32` / ... | 无符号整数类型 | 3.2 |
| `usize` / `isize` | 指针宽度的整数类型 | 3.2 |
| `wrapping_*` | 溢出时回绕的方法系列 | 3.2 |
| `while` | 条件循环 | 3.5 |
| `while let` | 模式匹配时循环 | 3.5 |
| `_` | 通配符,忽略值 | 3.1、3.5 |
| `'label` | 循环或块的标签 | 3.5 |
| `..` / `..=` | 半开区间 / 闭区间 | 3.5 |

## 扩展阅读

官方:

- [The Book 第 3 章](https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html)
- [3.1 Variables and Mutability](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html)
- [3.2 Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html)
- [3.3 Functions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html)
- [3.4 Comments](https://doc.rust-lang.org/book/ch03-04-comments.html)
- [3.5 Control Flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html)
- [Rust Reference:Integer literals](https://doc.rust-lang.org/reference/expressions/literal-expr.html#integer-literals)
- [Rust Reference:Type cast expressions](https://doc.rust-lang.org/reference/expressions/operator-expr.html#type-cast-expressions)
- [`std::fmt` 格式化语法](https://doc.rust-lang.org/std/fmt/index.html)
- [Rust by Example:Formatted print](https://doc.rust-lang.org/rust-by-example/hello/print.html)
- [`std::convert::TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html)
- [Rust Reference:Constant evaluation](https://doc.rust-lang.org/reference/const_eval.html)

社区:

- [`unicode-width`](https://crates.io/crates/unicode-width)(终端显示宽度)
- [`unicode-segmentation`](https://crates.io/crates/unicode-segmentation)(按“用户眼里的字”切分)
- [Rust Reference:Let chains](https://doc.rust-lang.org/reference/expressions/if-expr.html)

本手册相关:[ch02 编写猜数字游戏](ch02-guessing-game.md)、[ch04 所有权](ch04-ownership.md)、[ch06 枚举与 match](ch06-enums-and-match.md)、[x06 错误博物馆](x06-error-museum.md)
