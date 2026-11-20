# 第 13 章 闭包与迭代器（Functional Language Features: Iterators and Closures）

> 对应官方：[ch13-00 Functional Language Features](https://doc.rust-lang.org/book/ch13-00-functional-features.html) · [13.1 Closures](https://doc.rust-lang.org/book/ch13-01-closures.html) · [13.2 Iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html) · [13.3 Improving Our I/O Project](https://doc.rust-lang.org/book/ch13-03-improving-our-io-project.html) · [13.4 Comparing Performance](https://doc.rust-lang.org/book/ch13-04-performance.html)
>
> 配套演示（每个概念一个，都是 `lab` 包里的 std-only 程序）：
> - `cargo run -p lab --bin c13_closure_basics`：写法、类型推断、三种捕获、`move`
> - `cargo run -p lab --bin c13_closure_fn_traits`：`Fn` / `FnMut` / `FnOnce` 怎么分
> - `cargo run -p lab --bin c13_closure_capture_precision`：Rust 2021+ 按字段捕获
> - `cargo run -p lab --bin c13_closure_return_and_store`：返回闭包、结构体里存闭包、fn 指针
> - `cargo run -p lab --bin c13_cacher_memo`：结构体里放闭包做缓存
> - `cargo run -p lab --bin c13_callbacks`：`Vec<Box<dyn FnMut>>` 回调模式
> - `cargo run -p lab --bin c13_iterator_basics`：`Iterator`、`next`、`iter` / `iter_mut` / `into_iter`
> - `cargo run -p lab --bin c13_iterator_adaptors_tour`：适配器大巡礼
> - `cargo run -p lab --bin c13_iterator_consumers`：消费者大巡礼
> - `cargo run -p lab --bin c13_iterator_collect`：`collect` 能收集成什么
> - `cargo run -p lab --bin c13_iterator_custom`：自己实现 `Iterator` / `IntoIterator` / `DoubleEndedIterator` / `ExactSizeIterator`
> - `cargo run -p lab --bin c13_iterator_sources`：`std::iter` 的各种源头
> - `cargo run -p lab --bin c13_iterator_lazy`：惰性求值，带副作用的打印
> - `cargo run -p lab --bin c13_minigrep_iter`：用迭代器改写 minigrep 的 `Config::build` 与 `search`（测试：`cargo test -p lab --bin c13_minigrep_iter`）
> - `cargo run -p lab --bin c13_perf_loops_vs_iters`：循环与迭代器的耗时对比（请用 `--release`）
> - `cargo run -p lab --bin c13_flagship_log_analyzer`：综合例子，用迭代器和闭包分析一份内存里的日志（测试：`cargo test -p lab --bin c13_flagship_log_analyzer`）
> - `cargo run -p lab --bin p03_minigrep -- to lab/src/bin/p03_minigrep/poem.txt`：第 12–13 章的完整 minigrep（测试：`cargo test -p lab --bin p03_minigrep`）
>
> 难度：中级 · 阅读时间：约 90 分钟

Rust 的“函数式特性”主要是两样东西：**闭包**（能捕获环境的匿名函数）和**迭代器**（惰性地处理一串元素）。两者合起来，很多原本要手写的 `for` 循环和临时 `Vec` 都能变成一条可组合的链。本章先讲闭包，再讲迭代器，最后用迭代器改写 minigrep，并看一眼它的性能。

## 本章你会学到

- 闭包（closure，匿名函数）的写法、类型推断，以及它为什么会“锁定”第一次调用时的类型
- 三种捕获方式：不可变借用、可变借用、取得所有权；`move` 关键字的作用
- `Fn`、`FnMut`、`FnOnce` 三个 trait 的区别，以及它们的包含关系
- 返回闭包（`impl Fn`、`Box<dyn Fn>`），在结构体里存闭包（`F: Fn`）
- Rust 2021 起的按字段精确捕获（disjoint field capture）
- fn 指针（`fn(i32) -> i32`）与闭包的区别；函数名直接当闭包用，比如 `.map(String::from)`
- 迭代器（iterator）的 `Iterator` trait、`next`，以及适配器（adaptor）和消费者（consumer）的区别
- 常用适配器和消费者的速查，`collect` 能收集成的各种集合
- 自己实现 `Iterator`、`IntoIterator`（`T`、`&T`、`&mut T`）、`DoubleEndedIterator`、`ExactSizeIterator`
- `std::iter` 的源头：`from_fn`、`successors`、`repeat`、`once`、`empty`
- 惰性求值的顺序，浮点数排序用 `partial_cmp` 还是 `total_cmp`
- 用迭代器改写 minigrep，以及循环和迭代器的性能比较应该怎么做

## 13.1 闭包（Closures）

闭包是可以存进变量、当参数传递、从函数返回的匿名函数。它和普通函数最大的不同是：**它能读写定义它的那个作用域里的变量**，也就是“捕获”（capture）环境。

### 13.1.1 闭包的写法与类型推断

闭包用 `|参数| 表达式` 或 `|参数| { 语句块 }` 书写。参数类型和返回类型可以省略，编译器会根据用法推断。

```rust
fn main() {
    let add_one_v1 = |x: u32| -> u32 { x + 1 };
    let add_one_v2 = |x: u32| x + 1;
    let add_one_v3 = |x| x + 1;
    let add_one_v4 = |x| x + 1;

    assert_eq!(add_one_v1(1), 2);
    assert_eq!(add_one_v2(1), 2);
    assert_eq!(add_one_v3(1), 2);
    assert_eq!(add_one_v4(1), 2);
}
```

注意：闭包的参数和返回类型**第一次被使用时就被确定**，之后不能换成别的类型。下面这段不能编译：

```rust,compile_fail,E0308
fn main() {
    let example_closure = |x| x;
    let s = example_closure(String::from("hello"));
    let n = example_closure(5);
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:4:29
  |
4 |     let n = example_closure(5);
  |             --------------- ^ expected `String`, found integer
  |             |
  |             arguments to this function are incorrect
  |
note: expected because the closure was earlier called with an argument of type `String`
 --> src/main.rs:3:29
  |
3 |     let s = example_closure(String::from("hello"));
  |             --------------- ^^^^^^^^^^^^^^^^^^^^^ expected because this argument is of type `String`
  |             |
  |             in this closure call
note: closure parameter defined here
 --> src/main.rs:2:28
  |
2 |     let example_closure = |x| x;
  |                            ^
help: try using a conversion method
  |
4 |     let n = example_closure(5.to_string());
  |                              ++++++++++++
```

> 💡 小知识：函数（`fn`）的参数类型必须写全，闭包可以省略。这是因为函数是对外的“公开签名”，而闭包通常只在一个局部作用域里用，编译器能从上下文推断。

### 13.1.2 三种捕获方式

闭包捕获变量有三种途径，编译器会挑最弱（最少权限）的那一种：

1. 只读用到：不可变借用（`&T`）
2. 修改用到：可变借用（`&mut T`）
3. 闭包体里要把值移出去，或者被 `move` 强制：取得所有权

```rust
fn main() {
    // 1. 不可变借用
    let list = vec![1, 2, 3];
    let only_borrows = || println!("From closure: {list:?}");
    println!("Before calling closure: {list:?}");
    only_borrows();
    println!("After calling closure: {list:?}");

    // 2. 可变借用
    let mut list = vec![1, 2, 3];
    let mut borrows_mutably = || list.push(7);
    borrows_mutably();
    println!("After calling closure: {list:?}");
}
```

第二段要注意：`borrows_mutably` 持有 `list` 的可变借用期间，外面不能读 `list`。闭包最后一次使用之后，借用就结束了，之后再读 `list` 是合法的（这是 NLL，非词法生命周期）。

`mut borrows_mutably` 绑定里的 `mut` 不能省：调用会修改捕获状态的闭包，需要 `mut` 绑定。

> ⚠️ 坑：忘了 `mut` 会得到 E0596（`cannot borrow as mutable`）。这个错误只在调用时报，定义时不报。

### 13.1.3 `move` 关键字

`move` 让闭包无条件取得它用到的所有变量的所有权（对 `Copy` 类型则是复制一份）。最典型的场景是把闭包交给另一个线程：线程可能比当前作用域活得更久，借用会不安全。

```rust
use std::thread;

fn main() {
    let list = vec![1, 2, 3];
    let handle = thread::spawn(move || println!("From thread: {list:?}"));
    handle.join().unwrap();
}
```

`move` 之后原变量不能再用，除非它是 `Copy` 类型：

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
 --> src/main.rs:5:16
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

> 🧠 对比：Swift 的闭包默认按引用捕获（`[self]` 等捕获列表可以改），需要时写 `[x]` 复制。Rust 正好反过来：默认用最弱的借用，需要所有权时显式写 `move`，编译器会在借用不够用时直接告诉你。

### 13.1.4 `Fn`、`FnMut`、`FnOnce`

闭包自动实现下面三个 trait 中的一个或几个，由它的**闭包体怎么使用捕获的变量**决定：

| trait | 调用方式 | 闭包体的行为 | 典型例子 |
|---|---|---|---|
| `FnOnce` | 只能调用一次（消耗自身） | 会把捕获的值移出去 | `move \|\| s`（返回捕获的 `String`） |
| `FnMut` | 可以多次调用，要 `&mut self` | 会修改捕获的状态 | `\|\| count += 1` |
| `Fn` | 可以多次调用，`&self` | 只读捕获的状态 | `\|\| x + n` |

包含关系：`Fn` 是 `FnMut` 的子 trait，`FnMut` 是 `FnOnce` 的子 trait。也就是说，一个 `Fn` 闭包可以传给要求 `FnMut` 或 `FnOnce` 的地方。

```rust
fn call_fn<F: Fn() -> usize>(f: F) -> usize {
    f()
}

fn call_fnmut<F: FnMut()>(mut f: F) {
    f();
    f();
}

fn call_fnonce<F: FnOnce() -> String>(f: F) -> String {
    f()
}

fn main() {
    let len = String::from("abc");
    assert_eq!(call_fn(|| len.len()), 3);

    let mut count = 0;
    call_fnmut(|| count += 1);
    assert_eq!(count, 2);

    let s = String::from("hi");
    let fn_once = move || s; // 把 s 移出去，所以只实现 FnOnce
    assert_eq!(call_fnonce(fn_once), "hi");
}
```

标准库的 `Option::unwrap_or_else`、`Iterator::map` 都只要求 `FnOnce` 或 `FnMut`，所以三种闭包都能传进去。

> 🧠 对比：Swift 没有这种区分。Swift 里的 `@escaping` 解决的是“闭包会不会活得更久”，而 Rust 在类型层面区分的是“闭包能被调用几次、会不会消耗自己”。

### 13.1.5 返回闭包：`impl Fn` 与 `Box<dyn Fn>`

函数要返回闭包，有两种写法：

- `-> impl Fn(...)`：静态分派，编译期就知道具体类型，零额外开销。但一个函数只能返回**同一种**闭包类型。
- `-> Box<dyn Fn(...)>`：动态分派，把闭包放进堆上，运行时通过虚表调用。多个分支可以返回不同的闭包。

```rust
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn make_op(kind: &str) -> Box<dyn Fn(i32) -> i32> {
    match kind {
        "double" => Box::new(|x| x * 2),
        "square" => Box::new(|x| x * x),
        _ => Box::new(|x| x),
    }
}

fn main() {
    let add5 = make_adder(5);
    assert_eq!(add5(1), 6);

    assert_eq!(make_op("double")(4), 8);
    assert_eq!(make_op("square")(4), 16);
    assert_eq!(make_op("other")(4), 4);
}
```

返回的闭包如果借用了参数，就要用 `move`。下面这个版本缺了 `move`：

```rust,compile_fail,E0373
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    |x| x + n
}

fn main() {
    let f = make_adder(1);
    assert_eq!(f(1), 2);
}
```

```text
error[E0373]: closure may outlive the current function, but it borrows `n`, which is owned by the current function
 --> src/main.rs:2:5
  |
2 |     |x| x + n
  |     ^^^     - `n` is borrowed here
  |     |
  |     may outlive borrowed value `n`
  |
note: closure is returned here
 --> src/main.rs:2:5
  |
2 |     |x| x + n
  |     ^^^^^^^^^
help: to force the closure to take ownership of `n` (and any other referenced variables), use the `move` keyword
  |
2 |     move |x| x + n
  |     ++++
```

> ⚠️ 坑：`Box<dyn Fn(i32) -> i32>` 默认要求 `'static`。闭包如果借用了局部变量，就不能装进 `Box<dyn Fn>` 返回，除非它是 `move` 的并且捕获的都是拥有的值。

### 13.1.6 在结构体里存闭包

有两种办法：泛型 `F: Fn(...)`（静态分派，每个实例的闭包类型都不同），或者 `Box<dyn Fn(...)>`（动态分派，所有实例的字段类型相同）。泛型版本是默认选择，因为它没有堆分配。

```rust
struct Button<F: Fn(&str) -> String> {
    label: String,
    on_click: F,
}

impl<F: Fn(&str) -> String> Button<F> {
    fn click(&self) -> String {
        (self.on_click)(&self.label)
    }
}

struct DynButton {
    label: String,
    on_click: Box<dyn Fn(&str) -> String>,
}

fn main() {
    let b = Button {
        label: "ok".to_string(),
        on_click: |l| format!("clicked {l}"),
    };
    assert_eq!(b.click(), "clicked ok");

    let d = DynButton {
        label: "cancel".to_string(),
        on_click: Box::new(|l| format!("bye {l}")),
    };
    assert_eq!(d.on_click.as_ref()(&d.label), "bye cancel");
}
```

注意 `(self.on_click)(...)` 的括号：不加括号会被当成调用名为 `on_click` 的方法。

官方的 `Cacher` 例子也是这个模式：结构体保存一个闭包和它的结果，第一次调用时计算，之后直接返回缓存。完整实现见 `c13_cacher_memo`。

### 13.1.7 Rust 2021+ 按字段精确捕获

Rust 2021 起，闭包捕获的粒度是**路径**（place），而不是整个变量。闭包里只用了 `p.name`，就只借用 `p.name`，`p.age` 仍然可以被外面自由使用。这在 2018 之前会报借用冲突。

```rust
struct Person {
    name: String,
    age: u32,
}

fn main() {
    let mut p = Person {
        name: String::from("Ann"),
        age: 3,
    };

    let mut rename = || p.name.push_str("!");
    p.age += 1; // 合法：闭包只借用了 p.name
    rename();

    assert_eq!(p.name, "Ann!");
    assert_eq!(p.age, 4);
}
```

`move` 闭包也是按字段移动的：只有用到的字段被移走，其余字段留在原结构体里，之后还能单独使用。`c13_closure_capture_precision` 里用 `Drop` 打印把这一点看得很清楚。

> 💡 小知识：如果闭包里调用的是方法，比如 `p.name()`，那么借用的是整个 `p`，精度退化成整变量。所以“字段精确捕获”对直接访问字段有效，对方法调用无效。

### 13.1.8 fn 指针与闭包；函数名当闭包用

`fn(i32) -> i32` 是**函数指针**类型，是一个具体的、大小固定的类型，它不能捕获环境。**不捕获任何变量**的闭包可以自动转换成 fn 指针；捕获了变量的闭包不行。

```rust
fn add_one(x: i32) -> i32 {
    x + 1
}

fn apply(f: fn(i32) -> i32, v: i32) -> i32 {
    f(v)
}

fn main() {
    assert_eq!(apply(add_one, 1), 2);     // 函数名 -> fn 指针
    assert_eq!(apply(|x| x + 1, 1), 2);   // 不捕获的闭包 -> fn 指针

    let k = 10;
    let f = move |x| x + k;               // 捕获了 k
    // let g: fn(i32) -> i32 = f;         // 错误：捕获环境的闭包不能转成 fn 指针
    assert_eq!(f(1), 11);
}
```

函数名本身也可以直接传给需要闭包的地方，因为函数项（function item）实现了 `Fn` 系列 trait。这在迭代器里非常常见：

```rust
fn main() {
    let words: Vec<String> = vec!["a", "b"].into_iter().map(String::from).collect();
    assert_eq!(words, ["a", "b"]);

    let lens: Vec<usize> = words.iter().map(String::len).collect();
    assert_eq!(lens, [1, 1]);

    let opts: Vec<Option<i32>> = vec![1, 2].into_iter().map(Some).collect();
    assert_eq!(opts, [Some(1), Some(2)]);
}
```

`String::len` 的签名是 `fn(&String) -> usize`，而 `iter()` 产出的元素正是 `&String`，所以能直接对上。

> 🧠 对比：Swift 里 `map(String.init)` 也有类似写法。Rust 的区别在于 fn 指针是一个确定的类型，而闭包的类型是编译器生成的、每个闭包唯一的匿名类型。

## 13.2 迭代器（Iterators）

迭代器是“按需产出元素的对象”。Rust 里所有迭代器都实现同一个 trait：

```rust
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
    // 还有几十个带默认实现的方法：map、filter、sum……
}
```

只要实现 `next`，就免费得到标准库里所有的适配器和消费者。

### 13.2.1 `next`、`for` 和三种 `iter`

```rust
fn main() {
    let v = vec![1, 2, 3];
    let mut it = v.iter(); // 注意 mut：next 需要 &mut self

    assert_eq!(it.next(), Some(&1));
    assert_eq!(it.next(), Some(&2));
    assert_eq!(it.next(), Some(&3));
    assert_eq!(it.next(), None);
}
```

同一个集合有三种产出方式，产出的类型不同：

| 写法 | 产出 | 集合之后还能用吗 |
|---|---|---|
| `v.iter()` | `&T` | 能 |
| `v.iter_mut()` | `&mut T` | 能（但要求 `v` 是 `mut`） |
| `v.into_iter()` | `T`（移动） | 不能，`v` 被消耗 |

`for` 循环只是语法糖：`for x in v` 会调用 `IntoIterator::into_iter(v)`，然后反复调用 `next`。`for x in &v` 等价于 `v.iter()`，`for x in &mut v` 等价于 `v.iter_mut()`。

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    for x in &mut v {
        *x *= 10;
    }
    assert_eq!(v, [10, 20, 30]);

    let mut total = 0;
    for x in &v {
        total += x; // i32 += &i32 已经实现
    }
    assert_eq!(total, 60);
}
```

### 13.2.2 适配器（惰性）与消费者（急切）

- **适配器（adaptor）**：`map`、`filter` 之类。吃进一个迭代器，吐出另一个迭代器。**惰性**，只描述流水线，不干活。
- **消费者（consumer）**：`sum`、`collect`、`count` 之类。调用 `next` 把迭代器用掉，返回一个非迭代器的结果。

适配器返回的类型通常很长（比如 `Map<Filter<Iter<'_, i32>, {closure}>, {closure}>`），所以你一般不用写它，`impl Iterator` 就够了。

### 13.2.3 适配器速查

下面每一行都是一段可以运行的断言。适配器本身不产生结果，要接消费者才真正执行。

```rust
fn main() {
    let v: Vec<i32> = vec![1, 2, 3, 4, 5, 6];

    // 变换：map / filter / filter_map / flat_map / flatten
    assert_eq!(v.iter().map(|x| x * 10).collect::<Vec<_>>(), [10, 20, 30, 40, 50, 60]);
    assert_eq!(v.iter().filter(|&&x| x % 2 == 0).count(), 3);
    let strs = ["1", "x", "3"];
    assert_eq!(strs.iter().filter_map(|s| s.parse::<i32>().ok()).collect::<Vec<_>>(), [1, 3]);
    assert_eq!(vec!["ab", "c"].iter().flat_map(|s| s.chars()).collect::<String>(), "abc");
    assert_eq!(vec![vec![1], vec![2, 3]].into_iter().flatten().collect::<Vec<_>>(), [1, 2, 3]);

    // 截取：take / skip / take_while / skip_while / step_by
    assert_eq!(v.iter().take(2).copied().collect::<Vec<_>>(), [1, 2]);
    assert_eq!(v.iter().skip(4).copied().collect::<Vec<_>>(), [5, 6]);
    assert_eq!(v.iter().take_while(|&&x| x < 3).count(), 2);
    assert_eq!(v.iter().skip_while(|&&x| x < 5).count(), 2);
    assert_eq!(v.iter().step_by(2).copied().collect::<Vec<_>>(), [1, 3, 5]);

    // 组合：chain / zip / unzip / enumerate / rev
    assert_eq!(v.iter().take(2).chain(v.iter().skip(5)).copied().collect::<Vec<_>>(), [1, 2, 6]);
    let pairs: Vec<(i32, char)> = v.iter().copied().zip("abc".chars()).collect();
    assert_eq!(pairs, [(1, 'a'), (2, 'b'), (3, 'c')]);
    let (nums, letters): (Vec<i32>, Vec<char>) = pairs.into_iter().unzip();
    assert_eq!(nums, [1, 2, 3]);
    assert_eq!(letters, ['a', 'b', 'c']);
    let e: Vec<(usize, &i32)> = v.iter().enumerate().collect();
    assert_eq!(e[0], (0, &1));
    assert_eq!(v.iter().rev().copied().collect::<Vec<_>>(), [6, 5, 4, 3, 2, 1]);
}
```

有状态和其他几个：

```rust
fn main() {
    let v = vec![1, 2, 3, 4];

    // peekable：偷看下一个元素而不消耗
    let mut pk = v.iter().peekable();
    assert_eq!(pk.peek(), Some(&&1));
    assert_eq!(pk.next(), Some(&1));

    // scan：带一个可变状态的 map，状态返回 None 时提前结束
    let running: Vec<i32> = v.iter().scan(0, |acc, &x| {
        *acc += x;
        Some(*acc)
    }).collect();
    assert_eq!(running, [1, 3, 6, 10]);

    // inspect：在流水线中间看一眼，不改变元素
    let mut seen = Vec::new();
    let sum: i32 = v.iter().inspect(|x| seen.push(**x)).sum();
    assert_eq!(sum, 10);
    assert_eq!(seen, v);

    // cycle：无限重复；必须配合 take 等截断
    let cyc: Vec<i32> = [1, 2].iter().cycle().take(5).copied().collect();
    assert_eq!(cyc, [1, 2, 1, 2, 1]);

    // fuse：耗尽后保证之后一直返回 None（对于行为不规范的迭代器有用）
    let mut fused = v.iter().fuse();
    assert_eq!(fused.by_ref().count(), 4);
    assert_eq!(fused.next(), None);
}
```

`by_ref` 很重要：它返回 `&mut Self`，让你能“只取一部分，然后把剩下的还给原迭代器”。

```rust
fn main() {
    let v = vec![1, 2, 3, 4];
    let mut it = v.iter();
    let first_two: Vec<_> = it.by_ref().take(2).collect();
    let rest: Vec<_> = it.collect();
    assert_eq!(first_two, [&1, &2]);
    assert_eq!(rest, [&3, &4]);
}
```

`cloned` 和 `copied` 把 `&T` 变成 `T`，前者要求 `T: Clone`，后者要求 `T: Copy`（更快，没有 `clone` 调用）。

> ⚠️ 坑：`take_while` 会把第一个不满足条件的元素也**吃掉**（它已经被 `next` 取出来了）。如果你还需要它，用 `by_ref().take_while(...)` 之后自己处理，或者用 `peekable` 配合 `next_if`。

### 13.2.4 消费者速查

```rust
fn main() {
    let v = vec![3, 1, 4, 1, 5, 9, 2, 6];

    // 聚合
    assert_eq!(v.iter().sum::<i32>(), 31);
    assert_eq!(v.iter().product::<i32>(), 6480);
    assert_eq!(v.iter().count(), 8);
    assert_eq!(v.iter().min(), Some(&1));
    assert_eq!(v.iter().max(), Some(&9));
    assert_eq!(v.iter().last(), Some(&6));
    assert_eq!(v.iter().nth(2), Some(&4));

    let words = ["apple", "fig", "banana"];
    assert_eq!(words.iter().min_by_key(|w| w.len()), Some(&"fig"));
    assert_eq!(words.iter().max_by_key(|w| w.len()), Some(&"banana"));

    // 搜索：遇到答案就短路停止
    assert_eq!(v.iter().position(|&x| x == 5), Some(4));
    assert_eq!(v.iter().find(|&&x| x > 4), Some(&5));
    assert_eq!(words.iter().find_map(|w| w.strip_prefix('b')), Some("anana"));
    assert!(v.iter().any(|&x| x == 9));
    assert!(v.iter().all(|&x| x > 0));

    // 折叠
    assert_eq!(v.iter().fold(0, |acc, x| acc + x), 31);
    assert_eq!(v.iter().copied().reduce(|a, b| a.max(b)), Some(9));
    assert_eq!(v.iter().try_fold(0i32, |acc, &x| acc.checked_add(x)), Some(31));

    // 分组
    let (even, odd): (Vec<i32>, Vec<i32>) = v.iter().copied().partition(|&x| x % 2 == 0);
    assert_eq!(even, [4, 2, 6]);
    assert_eq!(odd, [3, 1, 1, 5, 9]);
}
```

几点要记住：

- 空迭代器的 `sum` 是 `0`，但 `max` 是 `None`。`sum` 有单位元，`max` 没有。
- `max` 在有多个相等的最大值时返回**最后一个**，`min` 返回**第一个**。`max_by_key` 同理。
- `reduce` 返回 `Option`，因为空迭代器没有结果。`fold` 必须给一个初值。
- `try_fold` 用 `Option` 或 `Result` 做返回值时，遇到 `None` 或 `Err` 立即停止。

### 13.2.5 `collect` 能收集成什么

`collect` 依赖 `FromIterator` trait。返回类型必须由你指定：变量类型标注、turbofish（`::<T>`），或者函数返回值推断。

```rust
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

fn main() {
    let v: Vec<i32> = (1..=3).collect();
    let dq: VecDeque<i32> = (1..=3).collect();
    let hs: HashSet<i32> = [1, 1, 2].into_iter().collect();
    assert_eq!(v, [1, 2, 3]);
    assert_eq!(dq.len(), 3);
    assert_eq!(hs.len(), 2);

    let m: HashMap<&str, i32> = [("a", 1), ("b", 2)].into_iter().collect();
    assert_eq!(m["b"], 2);
    let bm: BTreeMap<i32, char> = [(2, 'b'), (1, 'a')].into_iter().collect();
    assert_eq!(bm.keys().copied().collect::<Vec<_>>(), [1, 2]);

    let s: String = ['h', 'i'].iter().collect();
    let s2: String = ["a", "b"].iter().copied().collect();
    assert_eq!(s, "hi");
    assert_eq!(s2, "ab");

    // 收集成 Result：遇到第一个 Err 就短路
    let ok: Result<Vec<i32>, std::num::ParseIntError> = ["1", "2"].iter().map(|s| s.parse()).collect();
    assert_eq!(ok, Ok(vec![1, 2]));
    let bad: Result<Vec<i32>, _> = ["1", "x"].iter().map(|s| s.parse::<i32>()).collect();
    assert!(bad.is_err());

    // 收集成 Option：遇到第一个 None 就短路
    let opt: Option<Vec<i32>> = [Some(1), None, Some(3)].into_iter().collect();
    assert_eq!(opt, None);
}
```

`Vec<&str>` 上 `collect::<String>()` 会失败，因为 `String` 没有实现 `FromIterator<&&str>`。这时用 `.copied()`（或 `.cloned()`），或者直接 `.concat()` / `.join("")`。

下面这段不能编译。`collect` 没有目标类型，编译器无法推断：

```rust,compile_fail,E0283
fn main() {
    let v = [1, 2, 3].iter().map(|x| x * 2).collect();
    println!("{v:?}");
}
```

```text
error[E0283]: type annotations needed
    --> src/main.rs:2:9
     |
   2 |     let v = [1, 2, 3].iter().map(|x| x * 2).collect();
     |         ^                                   ------- type must be known at this point
     |
     = note: the type must implement `FromIterator<i32>`
note: required by a bound in `collect`
    --> /opt/homebrew/Cellar/rust/1.97.1_1/lib/rustlib/src/rust/library/core/src/iter/traits/iterator.rs:2077:19
     |
2077 |     fn collect<B: FromIterator<Self::Item>>(self) -> B
     |                   ^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `Iterator::collect`
help: consider giving `v` an explicit type
     |
   2 |     let v: Vec<_> = [1, 2, 3].iter().map(|x| x * 2).collect();
     |          ++++++++
```

> 💡 小知识：`String` 实现了 `FromIterator<char>`、`FromIterator<&str>`、`FromIterator<String>`、`FromIterator<Cow<str>>` 等。它不实现 `FromIterator<&String>`，所以 `.iter()` 之后直接 `collect::<String>()` 会报错，要用 `.map(String::as_str)` 或 `.cloned()`。

### 13.2.6 自己实现 `Iterator`

只需要实现 `type Item` 和 `next`。一旦实现，你就能用 `zip`、`skip`、`map`、`filter`、`sum` 等全部标准方法。

```rust
struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Counter {
        Counter { count: 0 }
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.count < 5 {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}

fn main() {
    // 官方书的例子：1..=5 与 2..=5 对位相乘，取 3 的倍数再求和
    let sum: u32 = Counter::new()
        .zip(Counter::new().skip(1))
        .map(|(a, b)| a * b)
        .filter(|x| x % 3 == 0)
        .sum();
    assert_eq!(sum, 18);
}
```

### 13.2.7 `IntoIterator`：`T`、`&T`、`&mut T`

`for` 循环接受的是 `IntoIterator`，不是 `Iterator`。给自己的集合实现 `IntoIterator` 时，通常要三个版本：

```rust
struct Stack<T> {
    items: Vec<T>,
}

impl<T> IntoIterator for Stack<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

impl<'a, T> IntoIterator for &'a Stack<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut Stack<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.iter_mut()
    }
}

fn main() {
    let mut s = Stack { items: vec![1, 2, 3] };

    for x in &mut s {
        *x *= 10;
    }

    let mut total = 0;
    for x in &s {
        total += x;
    }
    assert_eq!(total, 60);

    let v: Vec<i32> = s.into_iter().collect();
    assert_eq!(v, [10, 20, 30]);
}
```

如果只实现了 `IntoIterator for Stack<T>`，那么 `for x in &stack` 会报 E0277。

### 13.2.8 `DoubleEndedIterator` 与 `ExactSizeIterator`

- `DoubleEndedIterator`：实现 `next_back`，从另一端取元素。`rev()` 需要它。
- `ExactSizeIterator`：告诉调用者确切长度，`len()` 可用。它要求 `size_hint` 返回的下界和上界相等。

```rust
struct Span {
    lo: u32,
    hi: u32, // 左闭右开 [lo, hi)
}

impl Iterator for Span {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.lo < self.hi {
            self.lo += 1;
            Some(self.lo - 1)
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = (self.hi - self.lo) as usize;
        (n, Some(n))
    }
}

impl DoubleEndedIterator for Span {
    fn next_back(&mut self) -> Option<u32> {
        if self.lo < self.hi {
            self.hi -= 1;
            Some(self.hi)
        } else {
            None
        }
    }
}

impl ExactSizeIterator for Span {}

fn main() {
    let s = Span { lo: 0, hi: 4 };
    assert_eq!(s.len(), 4);

    let v: Vec<u32> = Span { lo: 0, hi: 4 }.rev().collect();
    assert_eq!(v, [3, 2, 1, 0]);
}
```

`size_hint` 只是提示，但 `collect` 会拿它预分配内存。如果你写了错误的上界，`len()` 会 panic（`ExactSizeIterator` 的默认实现会检查），而普通 `collect` 可能给出误导性的容量。

### 13.2.9 迭代器的源头：`std::iter`

```rust
use std::iter;

fn main() {
    // from_fn：每次调用闭包产出一个元素，返回 None 结束
    let mut n = 0;
    let counter = iter::from_fn(|| {
        n += 1;
        if n <= 3 { Some(n) } else { None }
    });
    assert_eq!(counter.collect::<Vec<_>>(), [1, 2, 3]);

    // successors：由上一个值推导下一个值，直到返回 None
    let pows: Vec<u32> = iter::successors(Some(1u32), |&x| x.checked_mul(10))
        .take(4)
        .collect();
    assert_eq!(pows, [1, 10, 100, 1000]);

    // repeat / once / empty
    assert_eq!(iter::repeat("ab").take(2).collect::<String>(), "abab");
    assert_eq!(iter::once(7).chain(iter::empty()).collect::<Vec<i32>>(), [7]);
}
```

`successors` 的闭包接收 `&T`，所以常见写法是 `|&x| ...`。`repeat` 需要元素实现 `Clone`；如果元素不能 `Clone`，用 `repeat_with`。

`Option` 和 `Result` 本身也是迭代器（0 或 1 个元素），这让 `flatten` 处理 `Vec<Option<T>>` 时很自然。

### 13.2.10 惰性：副作用的顺序

适配器不干活。只有消费者开始拉取元素时，流水线才运行，而且是**逐元素**穿过整条流水线，而不是先把所有元素 `map` 完再 `filter`。

```rust
fn main() {
    let v = vec![1, 2, 3];

    // 只构造，不消费：什么都不会打印
    let _pipeline = v.iter().map(|x| {
        println!("map {x}");
        x * 2
    });
    println!("built, nothing run yet");

    // 消费：每个元素依次穿过 map 和 filter
    let out: Vec<i32> = v
        .iter()
        .map(|x| {
            println!("map {x}");
            x * 2
        })
        .filter(|x| {
            println!("filter {x}");
            x % 4 == 0
        })
        .collect();
    assert_eq!(out, [4]);
}
```

输出的顺序是 `map 1`、`filter 2`、`map 2`、`filter 4`……，证明是逐个元素流动的。

> 💡 小知识：编译器会对没被消费的适配器给出 `unused_must_use` 警告。上面用 `let _pipeline` 绑定是为了避开它，但这只是为了演示。真实代码里不要留下没人消费的迭代器。

惰性还带来一个陷阱：闭包捕获的变量，是在**真正消费**时才读取的。如果在构造和消费之间修改了被借用的变量，会得到借用错误（E0506），而不是拿到旧值。

### 13.2.11 浮点数排序：`partial_cmp` 与 `total_cmp`

`f64` 只实现了 `PartialOrd`，因为 `NaN` 与任何数比较都是 `false`。所以 `sort()`、`max()` 这些要求 `Ord` 的方法不能用在 `f64` 上。

```rust
fn main() {
    // partial_cmp：遇到 NaN 会返回 None，需要你自己决定怎么处理
    let mut v = vec![2.5_f64, -1.0, 3.0, 0.5];
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(v, [-1.0, 0.5, 2.5, 3.0]);

    // total_cmp：给出全序（Rust 1.62 起稳定）。-0.0 < 0.0，正 NaN 排在最后
    let mut w = vec![2.5_f64, -0.0, f64::NAN, 0.0, -1.0];
    w.sort_by(f64::total_cmp);
    assert_eq!(w[0], -1.0);
    assert_eq!(w[1].to_bits(), (-0.0_f64).to_bits());
    assert_eq!(w[2].to_bits(), 0.0_f64.to_bits());
    assert_eq!(w[3], 2.5);
    assert!(w[4].is_nan());

    let m = [1.0_f64, 3.0, 2.0].into_iter().max_by(|a, b| a.total_cmp(b));
    assert_eq!(m, Some(3.0));
}
```

`partial_cmp(...).unwrap()` 在遇到 `NaN` 时会 panic。如果数据可能有 `NaN`，用 `total_cmp`，或者先用 `filter(|x| !x.is_nan())` 去掉。

> ⚠️ 坑：`total_cmp` 对 `-0.0` 和 `0.0` 给出不同的顺序（`-0.0` 在前）。如果你只关心数值大小，`partial_cmp` 会认为它们相等。选哪个取决于你的业务语义。

## 13.3 用迭代器改进 minigrep

第 12 章的 minigrep 有两处可以用迭代器改进：

1. `Config::build` 原本接收 `&[String]` 并 `clone`。改成接收 `impl Iterator<Item = String>`，String 的所有权直接从迭代器搬进 `Config`，不需要 `clone`。
2. `search` 原本是 `for` + `push`。改成 `filter` + `collect`，逻辑一目了然。

```rust
struct Config {
    query: String,
    file_path: String,
}

impl Config {
    fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next(); // 程序名

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a query string"),
        };
        let file_path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a file path"),
        };

        Ok(Config { query, file_path })
    }
}

fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

fn main() {
    let args = ["prog", "to", "poem.txt"].iter().map(|s| s.to_string());
    let config = Config::build(args).unwrap();
    assert_eq!(config.query, "to");
    assert_eq!(config.file_path, "poem.txt");

    let poem = "I'm nobody! Who are you?\nAre you nobody, too?\nHow dreary to be somebody!";
    assert_eq!(search("nobody", poem), ["I'm nobody! Who are you?", "Are you nobody, too?"]);
}
```

`search` 返回 `Vec<&'a str>`，这些切片借用自 `contents`，而不是自己的分配。这是 `'a` 生命周期的作用：告诉编译器返回值活多久。

完整的命令行版本在 `lab/src/bin/p03_minigrep/`，它实现了 `[-i] <query> <file>` 参数、`IGNORE_CASE` 环境变量，并带有单元测试。运行它：

```bash
cargo run -p lab --bin p03_minigrep -- to lab/src/bin/p03_minigrep/poem.txt
cargo run -p lab --bin p03_minigrep -- -i to lab/src/bin/p03_minigrep/poem.txt
IGNORE_CASE=1 cargo run -p lab --bin p03_minigrep -- to lab/src/bin/p03_minigrep/poem.txt
cargo test -p lab --bin p03_minigrep
```

`c13_minigrep_iter` 是另一个版本：所有输入都来自内存，方便对比 `build_v1`（切片 + clone）、`build_v2`（迭代器）以及惰性版本的 `search`。

> 💡 小知识：`filter(...).collect()` 会分配一个 `Vec`。如果调用者只要遍历一次，可以直接返回 `impl Iterator`，什么都不分配，这是惰性带来的好处。`c13_minigrep_iter` 的步骤 3 就是这么写的。

## 13.4 性能：循环与迭代器

官方的结论是：迭代器是**零成本抽象**，编译后的汇编和手写循环接近。原因是迭代器的每个适配器都是泛型，编译器会在编译期单态化，然后内联。

```rust
fn main() {
    let data: Vec<u64> = (1..=1_000).collect();

    // 手写下标循环
    let mut sum_loop = 0;
    for i in 0..data.len() {
        sum_loop += data[i] * 2;
    }

    // 迭代器链
    let sum_iter: u64 = data.iter().map(|x| x * 2).sum();

    assert_eq!(sum_loop, sum_iter);
}
```

两个版本算的是同一个结果，但**速度要自己测**。这里不给出具体的倍数，因为它取决于 CPU、编译器版本和优化级别。`c13_perf_loops_vs_iters` 的做法是：

- 用 `--release` 运行。debug 模式下迭代器没有被内联，数字没有意义，而且通常慢好几倍。
- 用 `std::time::Instant` 计时，多轮取中位数，降低噪声。
- 用 `std::hint::black_box` 阻止编译器把整个计算折叠成常数。删掉它之后，release 下耗时可能接近 0。

```bash
cargo run --release -p lab --bin c13_perf_loops_vs_iters
```

> ⚠️ 坑：“迭代器比循环快”和“迭代器比循环慢”的说法都没有普遍意义。下标循环有越界检查，迭代器通常能省掉它；但如果迭代器链没有被完美向量化，手写循环反而更快。正确做法是在你的数据和机器上量一次。
>
> 严肃的基准测试请用 `criterion`，见 [x05-debugging-and-performance](x05-debugging-and-performance.md)。

## 速查表

| 想做什么 | 写法 | 见哪一节 |
|---|---|---|
| 定义一个闭包 | `\|x\| x + 1` | 13.1.1 |
| 只读捕获 | 闭包体只读变量，自动 `&T` | 13.1.2 |
| 修改捕获的变量 | 闭包体里 `x += 1`，绑定要 `let mut f` | 13.1.2 |
| 强制取得所有权 | `move \|\| ...` | 13.1.3 |
| 闭包只能调用一次 | 参数写 `F: FnOnce()` | 13.1.4 |
| 闭包会修改状态 | 参数写 `F: FnMut()` | 13.1.4 |
| 闭包只读调用 | 参数写 `F: Fn()` | 13.1.4 |
| 返回一种闭包 | `-> impl Fn(i32) -> i32` | 13.1.5 |
| 返回多种闭包 | `-> Box<dyn Fn(i32) -> i32>` | 13.1.5 |
| 结构体持有闭包（静态） | `struct S<F: Fn()> { f: F }` | 13.1.6 |
| 结构体持有闭包（动态） | `struct S { f: Box<dyn Fn()> }` | 13.1.6 |
| 只借用字段 | 闭包里直接写 `p.name`，不要写 `p.name()` | 13.1.7 |
| 函数名当闭包用 | `.map(String::from)` | 13.1.8 |
| 非捕获闭包当 fn 指针 | `fn(i32) -> i32` 参数 | 13.1.8 |
| 取下一个元素 | `it.next()` | 13.2.1 |
| 按引用遍历 | `for x in &v` 或 `v.iter()` | 13.2.1 |
| 按可变引用遍历 | `for x in &mut v` 或 `v.iter_mut()` | 13.2.1 |
| 按值遍历 | `for x in v` 或 `v.into_iter()` | 13.2.1 |
| 变换每个元素 | `.map(...)` | 13.2.3 |
| 筛选 | `.filter(...)` | 13.2.3 |
| 变换并筛掉 None/Err | `.filter_map(...)` | 13.2.3 |
| 展开嵌套 | `.flat_map(...)` / `.flatten()` | 13.2.3 |
| 取前 n 个 | `.take(n)` | 13.2.3 |
| 跳过前 n 个 | `.skip(n)` | 13.2.3 |
| 满足条件时一直取 | `.take_while(...)` | 13.2.3 |
| 满足条件时一直跳 | `.skip_while(...)` | 13.2.3 |
| 每隔 n 个取一个 | `.step_by(n)` | 13.2.3 |
| 串联两个迭代器 | `.chain(other)` | 13.2.3 |
| 两个迭代器配对 | `.zip(other)` | 13.2.3 |
| 拆成两个集合 | `.unzip()` | 13.2.3 |
| 带下标 | `.enumerate()` | 13.2.3 |
| 反向 | `.rev()` | 13.2.3 |
| 偷看下一个 | `.peekable()` 再 `peek()` | 13.2.3 |
| 带状态的 map | `.scan(init, \|s, x\| ...)` | 13.2.3 |
| 耗尽后保证 None | `.fuse()` | 13.2.3 |
| 中间查看不改变元素 | `.inspect(\|x\| ...)` | 13.2.3 |
| 无限循环 | `.cycle()`（配合 `take`） | 13.2.3 |
| 借用迭代器只取一部分 | `it.by_ref().take(n)` | 13.2.3 |
| `&T` 变 `T` | `.cloned()` / `.copied()` | 13.2.3 |
| 求和、求积 | `.sum()` / `.product()` | 13.2.4 |
| 计数 | `.count()` | 13.2.4 |
| 最小、最大 | `.min()` / `.max()` | 13.2.4 |
| 按键取最小、最大 | `.min_by_key(...)` / `.max_by_key(...)` | 13.2.4 |
| 找位置 | `.position(...)` | 13.2.4 |
| 找元素 | `.find(...)` / `.find_map(...)` | 13.2.4 |
| 是否存在、是否全部 | `.any(...)` / `.all(...)` | 13.2.4 |
| 最后一个、第 n 个 | `.last()` / `.nth(n)` | 13.2.4 |
| 带初值折叠 | `.fold(init, \|acc, x\| ...)` | 13.2.4 |
| 无初值折叠 | `.reduce(...)`，返回 `Option` | 13.2.4 |
| 可失败的折叠 | `.try_fold(...)` | 13.2.4 |
| 按条件分两组 | `.partition(...)` | 13.2.4 |
| 收集到 Vec | `.collect::<Vec<_>>()` | 13.2.5 |
| 收集到 HashMap | `.collect::<HashMap<_, _>>()` | 13.2.5 |
| 收集到 String | `.collect::<String>()` | 13.2.5 |
| 收集到 Result | `.collect::<Result<Vec<_>, _>>()` | 13.2.5 |
| 收集到 Option | `.collect::<Option<Vec<_>>>()` | 13.2.5 |
| 自己的迭代器 | `impl Iterator for T { type Item; fn next }` | 13.2.6 |
| 自己的集合能 for | `impl IntoIterator for &T` | 13.2.7 |
| 能 `rev()` | `impl DoubleEndedIterator`（实现 `next_back`） | 13.2.8 |
| 能 `len()` | `impl ExactSizeIterator` | 13.2.8 |
| 闭包生成序列 | `iter::from_fn(...)` | 13.2.9 |
| 递推生成序列 | `iter::successors(...)` | 13.2.9 |
| 重复一个值 | `iter::repeat(x)` | 13.2.9 |
| 一个元素或空 | `iter::once(x)` / `iter::empty()` | 13.2.9 |
| 浮点排序（可能有 NaN） | `sort_by(f64::total_cmp)` | 13.2.11 |
| 浮点排序（确定无 NaN） | `sort_by(\|a, b\| a.partial_cmp(b).unwrap())` | 13.2.11 |

## 常见编译错误

| 错误码 | 含义 | 常见原因 |
|---|---|---|
| E0283 | type annotations needed | `collect()` 没有指定目标类型（旧版本常报 E0282） |
| E0308 | mismatched types | 闭包第一次调用后类型被锁定，之后传了别的类型 |
| E0373 | closure may outlive the current function | 返回或 `spawn` 的闭包借用了局部变量，缺 `move` |
| E0382 | borrow of moved value | `move` 之后或 `into_iter` 之后又用了原变量 |
| E0502 | cannot borrow as mutable because also borrowed as immutable | 遍历 `v.iter()` 时在循环里 `v.push` |
| E0506 | cannot assign to borrowed value | 闭包或迭代器还借着某个变量，中途修改它 |
| E0525 | expected a closure that implements `Fn`, but this closure only implements `FnMut` | 闭包修改了状态，却传给了要求 `Fn` 的参数 |
| E0596 | cannot borrow as mutable | 调用 `FnMut` 闭包或调用 `next` 时，绑定没有 `mut` |
| E0277 | the trait bound is not satisfied | `f64` 调用 `sort()`；`for x in &stack` 但没实现 `&Stack` 的 `IntoIterator`；`collect` 目标类型不支持该元素 |
| E0046 | not all trait items implemented | 实现 `Iterator` 时漏了 `type Item` 或 `next` |

下面的例子是 E0502：遍历时修改了同一个集合。

```rust,compile_fail,E0502
fn main() {
    let mut v = vec![1, 2, 3];
    for x in v.iter() {
        if *x == 2 {
            v.push(4);
        }
    }
}
```

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> src/main.rs:5:13
  |
3 |     for x in v.iter() {
  |              --------
  |              |
  |              immutable borrow occurs here
  |              immutable borrow later used here
4 |         if *x == 2 {
5 |             v.push(4);
  |             ^^^^^^^^^ mutable borrow occurs here
```

## 动手实验

1. 运行 `c13_closure_fn_traits`，看三个 `call_xxx` 的编译期探测。然后取消注释其中一行，用 `cargo check -p lab --bin c13_closure_fn_traits` 读报错（不要用 `cargo run`，因为它会编译失败）。
2. 运行 `c13_iterator_lazy`，比较“先 collect 再 filter”和“直接链式 filter”打印次数的差别。
3. 在 `c13_iterator_custom` 里给 `Countdown` 的 `size_hint` 写一个错误的上界，观察 `len()` 的行为。
4. 运行 `p03_minigrep`，不带参数，观察退出码 1，且不阻塞。然后加上 `-i`，对照 `IGNORE_CASE=1` 的结果。
5. 给 `p03_minigrep` 的 `search` 增加一个测试：空文件返回空结果。先写测试，再确认它能通过。

## 自测题

<details>
<summary>1. 闭包 `|x| x` 第一次用 `String` 调用，之后用 `5` 调用，会怎样？为什么？</summary>

编译错误（E0308）。闭包的参数类型在第一次使用时就被推断并固定下来，之后不能换成别的类型。这和函数不同：函数签名必须写全，闭包可以省略，但一旦省略，类型就由第一次使用决定。
</details>

<details>
<summary>2. `let f = || s;` 中 `s` 是 `String`，`f` 实现哪个 trait？为什么？</summary>

只实现 `FnOnce`。闭包体把 `s` 移出去（返回了它），所以捕获的是所有权，而且调用一次之后 `s` 就没了。如果闭包只读 `s`，则实现 `Fn`；如果修改，则实现 `FnMut`。
</details>

<details>
<summary>3. 为什么 `thread::spawn` 要求闭包是 `move`？</summary>

线程可能比创建它的作用域活得更久。如果闭包只借用局部变量，局部变量在线程还在用的时候就可能被释放，所以借用不被允许（E0373）。`move` 让闭包拥有这些值，线程结束时才释放。
</details>

<details>
<summary>4. `fn make() -> impl Fn(i32) -> i32` 和 `fn make() -> Box<dyn Fn(i32) -> i32>` 各自的优缺点？</summary>

`impl Fn` 是静态分派，没有堆分配，但一个函数只能返回一种具体闭包类型。`Box<dyn Fn>` 是动态分派，有一次堆分配和虚表调用，但可以在不同分支返回不同闭包。
</details>

<details>
<summary>5. Rust 2021 起，闭包里用 `p.name` 和用 `p.name()` 在借用范围上有什么不同？</summary>

用 `p.name` 只捕获字段 `name`，`p.age` 仍可单独使用。用 `p.name()` 是调用方法，方法的 `&self` 借用的是整个 `p`，所以外面不能再修改 `p.age`。
</details>

<details>
<summary>6. `v.iter().map(f).filter(g).collect::<Vec<_>>()` 对每个元素的执行顺序是什么？</summary>

逐个元素流动：先对第一个元素执行 `f`，再 `g`；然后第二个元素，依次类推。它不会先对所有元素做 `map` 再做 `filter`。这由迭代器的惰性和 `next` 的拉取模型决定。
</details>

<details>
<summary>7. `take_while` 与 `filter` 在遇到第一个不满足条件的元素时有什么区别？</summary>

`take_while` 遇到第一个不满足条件的元素就停止，后面所有元素都不再看。`filter` 会跳过不满足条件的元素，继续处理后面的。另外 `take_while` 会消耗掉那个让它停止的元素。
</details>

<details>
<summary>8. 为什么 `f64` 不能直接 `sort()`？`sort_by(f64::total_cmp)` 与 `partial_cmp(...).unwrap()` 有什么区别？</summary>

`f64` 只实现 `PartialOrd`，因为 `NaN` 和任何值比较都没有结果，`sort()` 要求全序 `Ord`。`partial_cmp` 对 `NaN` 返回 `None`，`unwrap` 会在遇到 `NaN` 时 panic。`total_cmp` 给出全序，`NaN` 排在最后，不会 panic，但 `-0.0` 和 `0.0` 会被区分。
</details>

<details>
<summary>9. 实现 `Iterator` 之后，为什么 `for x in &my_collection` 还需要单独实现 `IntoIterator for &T`？</summary>

`for` 调用的是 `IntoIterator::into_iter`，而不是 `Iterator::next`。只实现 `Iterator for MyCollection` 时，`for x in my_collection` 可以用（如果 `MyCollection` 本身就是迭代器）。但集合通常不是迭代器，要让 `&MyCollection` 能被遍历，就要给 `&MyCollection` 实现 `IntoIterator`。
</details>

<details>
<summary>10. `collect()` 为什么经常要写类型？`collect::<Result<Vec<_>, _>>()` 遇到错误时的行为是什么？</summary>

`collect` 的返回类型由 `FromIterator` 决定，同一个迭代器可以收集成 Vec、HashMap、String 等，编译器无法从元素类型推断，必须由你指定。`collect::<Result<Vec<_>, _>>()` 遇到第一个 `Err` 就停止收集并返回那个 `Err`，后面的元素不再处理。
</details>

## 关键词索引

- `AsRef` → 13.1.6
- `Box<dyn Fn>` → 13.1.5、13.1.6
- `by_ref` → 13.2.3
- `chain` → 13.2.3
- `cloned` / `copied` → 13.2.3
- `collect` → 13.2.5
- `count` → 13.2.4
- `cycle` → 13.2.3
- `DoubleEndedIterator` → 13.2.8
- `enumerate` → 13.2.3
- `ExactSizeIterator` → 13.2.8
- `filter` / `filter_map` → 13.2.3
- `find` / `find_map` → 13.2.4
- `flat_map` / `flatten` → 13.2.3
- `fn` 指针 → 13.1.8
- `fold` / `try_fold` / `reduce` → 13.2.4
- `from_fn` → 13.2.9
- `Fn` / `FnMut` / `FnOnce` → 13.1.4
- `fuse` → 13.2.3
- `impl Fn` → 13.1.5
- `impl Iterator` → 13.2.2
- `inspect` → 13.2.3
- `into_iter` / `iter` / `iter_mut` → 13.2.1
- `IntoIterator` → 13.2.7
- `Iterator::next` → 13.2.1
- `iter::empty` / `iter::once` → 13.2.9
- `iter::repeat` → 13.2.9
- `iter::successors` → 13.2.9
- `last` / `nth` → 13.2.4
- `map` → 13.2.3
- `max` / `min` / `max_by_key` / `min_by_key` → 13.2.4
- `move` → 13.1.3
- `partial_cmp` → 13.2.11
- `partition` → 13.2.4
- `peekable` → 13.2.3
- `position` → 13.2.4
- `product` / `sum` → 13.2.4
- `scan` → 13.2.3
- `skip` / `skip_while` → 13.2.3
- `step_by` → 13.2.3
- `take` / `take_while` → 13.2.3
- `total_cmp` → 13.2.11
- `unzip` → 13.2.3
- 按字段精确捕获（disjoint field capture）→ 13.1.7
- 惰性求值（lazy evaluation）→ 13.2.10
- 闭包（closure）→ 13.1
- 零成本抽象（zero-cost abstraction）→ 13.4

## 扩展阅读

官方：

- [The Book, ch13](https://doc.rust-lang.org/book/ch13-00-functional-features.html)
- [`std::iter::Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html)：所有适配器和消费者的完整列表，文档里每个方法都有示例。
- [`std::iter` 模块](https://doc.rust-lang.org/std/iter/index.html)：`from_fn`、`successors` 等构造函数。
- [Rust Reference: Closure types](https://doc.rust-lang.org/reference/types/closure.html)：闭包类型与 `Fn` trait 的精确规则。
- [Rust 2021 Disjoint closure captures](https://doc.rust-lang.org/edition-guide/rust-2021/disjoint-captures-in-closures.html)：按字段捕获的完整说明。

社区：

- [`itertools`](https://docs.rs/itertools)：标准库没有的适配器，比如 `join`、`group_by`、`sorted`、`tuple_windows`。
- [`criterion`](https://docs.rs/criterion)：严肃的性能基准测试，比 `Instant` 手写计时可靠。
