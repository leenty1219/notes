# 选哪个类型（Which Type?）

遇到“这里该用哪个类型”的问题时，翻这一页。每张表的第一列是你的情况，第二列是首选，第三列是理由，第四列是可以展开阅读的章节。

几条通用原则，放在所有表格之前：

1. **先借用，再考虑拥有。** 函数参数优先写 `&T` 或 `&[T]`、`&str`，这样调用方既能传拥有的值，也能传借用的值。
2. **只有在需要共享或需要运行期检查时，才引入智能指针。** 大多数代码不需要 `Rc`、`Arc` 或 `RefCell`。
3. **`clone()` 是最后的手段。** 先尝试借用，再尝试调整数据结构，实在不行才复制（见本页末尾的 clone 表）。

示例代码都是完整的文档测试，可以用 `rustdoc --edition 2024 --test docs/cheat-02-which-type.md` 检查。

## 1. String、&str、Cow、`Box<str>`

| 你的情况 | 选择 | 理由 | 见哪一节 |
| --- | --- | --- | --- |
| 拥有文本，需要修改或增长 | `String` | 拥有堆上可增长的 UTF-8 缓冲区 | [ch08 §8.2](ch08-collections.md) |
| 只读一段已有的文本，常用于函数参数 | `&str` | 同时接受字面量、`&String` 和切片 | [ch04 §4.3 字符串切片](ch04-ownership.md) |
| 结构体字段要保存文本 | `String` | 存 `&str` 需要生命周期标注，初学阶段先用 `String` | [ch05 §5.2](ch05-structs.md)、[ch10-lifetimes](ch10-lifetimes.md) |
| 编译期已知的常量文本 | `&'static str` | 字符串字面量本身就是 `&'static str` | [ch04 §4.3](ch04-ownership.md) |
| 多数时候只读，偶尔要改 | `Cow<'_, str>` | 能借用就借用，需要修改时才克隆 | [ch08 §8.2.10](ch08-collections.md) |
| 创建后不再增长，想省掉 capacity 字段 | `Box<str>` | 只有指针和长度 | [ch15 §15.1](ch15-smart-pointers.md) |
| 多处只读共享同一段文本 | `Rc<str>`（单线程）、`Arc<str>`（多线程） | 共享所有权，不复制内容 | [ch15 §15.4](ch15-smart-pointers.md) |

函数参数的写法：

```rust
use std::borrow::Cow;

fn greet(name: &str) -> String {
    format!("hi {name}")
}

fn normalize(input: &str) -> Cow<'_, str> {
    if input.contains(' ') {
        Cow::Owned(input.replace(' ', "_"))
    } else {
        Cow::Borrowed(input)
    }
}

fn main() {
    let owned = String::from("ann");
    assert_eq!(greet(&owned), "hi ann"); // &String 自动转成 &str
    assert_eq!(greet("bob"), "hi bob");  // 字面量直接传
    assert_eq!(normalize("a b"), "a_b");
    assert!(matches!(normalize("ab"), Cow::Borrowed(_)));
    let boxed: Box<str> = "fixed".into();
    assert_eq!(boxed.len(), 5);
}
```

## 2. Vec、数组、切片、`Box<[T]>`

| 你的情况 | 选择 | 理由 | 见哪一节 |
| --- | --- | --- | --- |
| 元素个数运行期才确定，会增减 | `Vec<T>` | 默认选择，连续内存 | [ch08 §8.1](ch08-collections.md) |
| 元素个数编译期固定，且较小 | `[T; N]` | 长度是类型的一部分，放在栈上 | [ch03 §3.2 数组](ch03-common-concepts.md) |
| 函数参数，只需要读一段元素 | `&[T]` | 同时接受 `Vec`、数组和切片 | [ch08 §8.1.9 切片](ch08-collections.md) |
| 函数参数，需要修改元素但不增减 | `&mut [T]` | 可以改元素，不能改长度 | [ch08 §8.1.9 切片](ch08-collections.md) |
| 创建后长度不再变，想要比 `Vec` 小的堆结构 | `Box<[T]>` | 只有指针和长度，没有 capacity | [ch15 §15.1](ch15-smart-pointers.md) |
| 两端都要高效增删（队列） | `VecDeque<T>` | 环形缓冲区，两端 O(1) | [ch08 §8.5](ch08-collections.md) |

```rust
fn total(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

fn main() {
    let v = vec![1, 2, 3];
    let a = [4, 5];
    assert_eq!(total(&v), 6); // &Vec<i32> 转成 &[i32]
    assert_eq!(total(&a), 9); // &[i32; 2] 转成 &[i32]
    let frozen: Box<[i32]> = v.into_boxed_slice();
    assert_eq!(total(&frozen), 6);
}
```

## 3. Option 与 Result

| 你的情况 | 选择 | 理由 | 见哪一节 |
| --- | --- | --- | --- |
| 失败只有一种含义：“没有” | `Option<T>` | 例如 `first()`、`pop()`、`HashMap::get` | [ch06 §6.1 Option](ch06-enums-and-match.md) |
| 失败需要说明原因 | `Result<T, E>` | 例如解析、读文件、网络 | [ch09 §9.2](ch09-error-handling.md) |
| 出错意味着程序有 bug，不应继续 | `panic!`、`expect`、`assert!` | 不要用 `Result` 掩盖 bug | [ch09 §9.1](ch09-error-handling.md)、[ch09 §9.8](ch09-error-handling.md) |
| 把 `Option` 转成 `Result` | `opt.ok_or(err)`、`ok_or_else(..)` | 给 `None` 补上错误原因 | [ch06 §6.1 组合子](ch06-enums-and-match.md) |
| 把 `Result` 转成 `Option` | `res.ok()` | 丢弃错误信息，只保留成功值 | [ch09 §9.2](ch09-error-handling.md) |
| 出错就原样返回给调用方 | `?` | 函数返回类型必须能容纳这个 `None` 或 `Err` | [ch09 §9.2.6](ch09-error-handling.md) |
| 只想在失败时给默认值 | `unwrap_or`、`unwrap_or_else` | 不产生额外分支代码 | [ch06 §6.1 组合子](ch06-enums-and-match.md) |

```rust
use std::num::ParseIntError;

fn find_even(xs: &[i32]) -> Option<i32> {
    xs.iter().copied().find(|x| x % 2 == 0)
}

fn parse_port(s: &str) -> Result<u16, ParseIntError> {
    s.parse::<u16>()
}

fn first_even_port(xs: &[i32]) -> Option<u16> {
    let n = find_even(xs)?; // 函数返回 Option，所以 ? 作用于 Option
    u16::try_from(n).ok()
}

fn main() {
    assert_eq!(find_even(&[1, 4]), Some(4));
    assert_eq!(find_even(&[1, 3]), None);
    assert!(parse_port("80").is_ok());
    assert!(parse_port("x").is_err());
    assert_eq!(parse_port("8080").unwrap_or(80), 8080);
    assert_eq!(first_even_port(&[1, 8]), Some(8));
    assert_eq!(first_even_port(&[1, 3]), None);
}
```

## 4. Box、Rc、Arc

| 你的情况 | 选择 | 理由 | 见哪一节 |
| --- | --- | --- | --- |
| 只有一个所有者，放到堆上（递归类型、`dyn Trait`、大对象） | `Box<T>` | 没有引用计数，所有权随 move 转移 | [ch15 §15.1](ch15-smart-pointers.md) |
| 多个所有者，单线程，只读 | `Rc<T>` | 引用计数不是原子操作，开销小，但 `!Send` | [ch15 §15.4](ch15-smart-pointers.md) |
| 多个所有者，要跨线程共享 | `Arc<T>` | 原子引用计数，要求 `T: Send + Sync` | [ch16 §16.4](ch16-concurrency.md) |
| 多个所有者，单线程，需要修改 | `Rc<RefCell<T>>` | 共享所有权加运行期借用检查 | [ch15 §15.5](ch15-smart-pointers.md) |
| 多个所有者，多线程，需要修改 | `Arc<Mutex<T>>` | 共享所有权加锁 | [ch16 §16.3](ch16-concurrency.md) |
| 有环，子节点需要指回父节点 | `Weak<T>`（配合 `Rc` 或 `Arc`） | 弱引用不计入强计数，避免泄漏 | [ch15 §15.6](ch15-smart-pointers.md) |
| 先想想能不能只用一个所有者 | 下标（arena）或消息通道 | 结构更简单，少一层间接 | [ch15 §15.7](ch15-smart-pointers.md)、[x01](x01-idioms-and-patterns.md) |

```rust
use std::rc::Rc;
use std::sync::Arc;
use std::thread;

enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn main() {
    let list = List::Cons(1, Box::new(List::Nil));
    if let List::Cons(v, _) = list {
        assert_eq!(v, 1);
    }

    let shared = Rc::new(String::from("one"));
    let second = Rc::clone(&shared);
    assert_eq!(Rc::strong_count(&shared), 2);
    assert_eq!(*second, "one");

    let a = Arc::new(5);
    let b = Arc::clone(&a);
    let handle = thread::spawn(move || *b + 1);
    assert_eq!(handle.join().unwrap(), 6);
    assert_eq!(*a, 5);
}
```

## 5. Cell、RefCell、Mutex、RwLock、原子类型

| 你的情况 | 选择 | 理由 | 见哪一节 |
| --- | --- | --- | --- |
| 单线程，`&self` 里修改一个小的 `Copy` 值（计数、标志） | `Cell<T>` | 只能整体 `get` / `set`，没有运行时开销 | [ch15 §15.5 Cell vs RefCell](ch15-smart-pointers.md) |
| 单线程，`&self` 里修改非 `Copy` 数据，或需要借出引用 | `RefCell<T>` | 运行期检查借用规则，违规会 panic | [ch15 §15.5](ch15-smart-pointers.md) |
| 多线程共享可变数据 | `Mutex<T>` | 持锁访问；锁中毒时 `lock()` 返回 `Err` | [ch16 §16.3](ch16-concurrency.md) |
| 多线程，读远多于写 | `RwLock<T>` | 多个读者可以同时持有读锁 | [ch16 §16.3](ch16-concurrency.md) |
| 多线程，只是一个计数器或标志 | `AtomicUsize` 等原子类型 | 只保护一个机器字，不会死锁 | [ch16 原子 vs 锁](ch16-concurrency.md) |
| 第一次使用时才初始化（单线程） | `OnceCell<T>`、`LazyCell<T>` | 初始化后只读 | [ch15 §15.5 速览](ch15-smart-pointers.md) |
| 全局的、第一次使用时才初始化（多线程） | `LazyLock<T>`；运行时才知道值用 `OnceLock<T>` | 线程安全，可以放进 `static` | [ch16 Once 与 LazyLock](ch16-concurrency.md) |

```rust
use std::cell::{Cell, RefCell};
use std::sync::Mutex;

struct Counter {
    hits: Cell<u32>,
    log: RefCell<Vec<String>>,
}

impl Counter {
    fn hit(&self, msg: &str) { // &self 也能修改内部状态
        self.hits.set(self.hits.get() + 1);
        self.log.borrow_mut().push(msg.to_string());
    }
}

fn main() {
    let c = Counter { hits: Cell::new(0), log: RefCell::new(Vec::new()) };
    c.hit("a");
    c.hit("b");
    assert_eq!(c.hits.get(), 2);
    assert_eq!(c.log.borrow().len(), 2);

    let m = Mutex::new(0);
    *m.lock().unwrap() += 5;
    assert_eq!(*m.lock().unwrap(), 5);
}
```

## 6. struct、enum、trait 对象、泛型

| 你的情况 | 选择 | 理由 | 见哪一节 |
| --- | --- | --- | --- |
| 把几个相关字段打包成一个值 | `struct` | 字段都要存在，没有“二选一” | [ch05 §5.1](ch05-structs.md) |
| 有几种互斥的形态，每种携带的数据不同 | `enum` | 变体集合固定，`match` 会检查是否穷尽 | [ch06 §6.1](ch06-enums-and-match.md) |
| 变体集合固定且已知，行为都在一处 | `enum` 加 `impl` | 比 trait 对象快，新增行为容易，新增变体要改所有 `match` | [ch18 §18.2 枚举还是 trait 对象](ch18-oop.md) |
| 类型集合开放，外部代码也能加新实现，要放进同一个 `Vec` | `Box<dyn Trait>` | 运行期分派，类型可以在别处定义 | [ch10-traits trait 对象](ch10-traits.md)、[ch18 §18.2](ch18-oop.md) |
| 每次调用只有一种具体类型，追求最快 | 泛型 `T: Trait` 或参数 `impl Trait` | 编译期单态化，没有虚表开销 | [ch10-generics 泛型 vs trait 对象](ch10-generics.md) |
| 只想隐藏返回值的具体类型（迭代器、闭包） | `-> impl Trait` | 不需要装箱，也不需要写出类型名 | [ch10-traits 返回实现了 trait 的类型](ch10-traits.md) |
| 需要“同一个对象的不同状态” | `enum` 状态机，或 typestate（类型编码状态） | 非法状态无法被表达 | [ch18 §18.3](ch18-oop.md)、[x01](x01-idioms-and-patterns.md) |

```rust
use std::fmt::Display;

enum Shape { Circle(f64), Square(f64) } // 封闭集合：enum

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => 3.0 * r * r,
            Shape::Square(s) => s * s,
        }
    }
}

trait Plugin { fn name(&self) -> String; } // 开放集合：trait 对象

struct A;
impl Plugin for A {
    fn name(&self) -> String { "a".into() }
}

fn names(ps: &[Box<dyn Plugin>]) -> Vec<String> {
    ps.iter().map(|p| p.name()).collect()
}

fn show_static<T: Display>(x: T) -> String { // 单态化：每个具体类型一份代码
    format!("{x}")
}

fn main() {
    assert_eq!(Shape::Square(2.0).area(), 4.0);
    let ps: Vec<Box<dyn Plugin>> = vec![Box::new(A)];
    assert_eq!(names(&ps), vec!["a".to_string()]);
    assert_eq!(show_static(3), "3");
}
```

## 7. HashMap、BTreeMap、Vec

| 你的情况 | 选择 | 理由 | 见哪一节 |
| --- | --- | --- | --- |
| 按键查找，不关心顺序 | `HashMap<K, V>` | 平均 O(1)；遍历顺序每次运行都可能不同 | [ch08 §8.5](ch08-collections.md) |
| 按键查找，且要有序遍历、区间查询、取最小或最大 | `BTreeMap<K, V>` | O(log n)；键需要实现 `Ord` | [ch08 §8.5](ch08-collections.md) |
| 元素很少（几十个以内），或主要按下标访问 | `Vec<(K, V)>` 或 `Vec<T>` | 线性扫描常常比哈希更快，代码也更简单 | [ch08 §8.5 小数据](ch08-collections.md) |
| 只需要判断“有没有”，不需要值 | `HashSet<T>`、`BTreeSet<T>` | 同上，分别对应无序和有序 | [ch08 §8.5](ch08-collections.md) |
| 需要保持插入顺序 | 第三方 `indexmap::IndexMap` | 标准库没有这种集合 | [ch08 §8.5](ch08-collections.md) |

```rust
use std::collections::{BTreeMap, HashMap};

fn main() {
    let mut scores: HashMap<&str, u32> = HashMap::new();
    *scores.entry("ann").or_insert(0) += 3;
    assert_eq!(scores["ann"], 3);

    let mut by_rank: BTreeMap<u32, &str> = BTreeMap::new();
    by_rank.insert(2, "b");
    by_rank.insert(1, "a");
    assert_eq!(by_rank.keys().next(), Some(&1)); // 有序：最小的键在前
    let tail: Vec<&str> = by_rank.range(2..).map(|(_, v)| *v).collect();
    assert_eq!(tail, vec!["b"]);

    let pairs: Vec<(&str, u32)> = vec![("x", 1)];
    assert_eq!(pairs[0].1, 1);
}
```

## 8. 线程还是 async

| 你的情况 | 选择 | 理由 | 见哪一节 |
| --- | --- | --- | --- |
| 后台算一个结果，之后取回 | `thread::spawn` 加 `join()` | 最简单，没有运行时依赖 | [ch16 §16.1](ch16-concurrency.md) |
| 要借用局部变量，不想用 `Arc` | `thread::scope` | 作用域结束前所有线程都保证结束 | [ch16 §16.1 作用域线程](ch16-concurrency.md) |
| CPU 密集的数据并行 | 线程，或 `rayon` 的 `par_iter` | 占满多个核心；async 不会让计算变快 | [ch16 选型指南](ch16-concurrency.md) |
| 成千上万个连接，大部分时间在等 IO | `async` 加 tokio | 少量线程跑大量任务，等待时让出 | [ch17 §17.0](ch17-async.md) |
| async 任务里要调用阻塞的同步代码 | `tokio::task::spawn_blocking` | 避免卡住运行时的工作线程 | [ch17 §17.2](ch17-async.md) |
| 在 async 函数里持有锁 | 用 `tokio::sync::Mutex`；不跨 `.await` 时用 `std::sync::Mutex` 也行 | 标准库的守卫不要跨 `.await` 持有 | [ch17 §17.2](ch17-async.md) |
| 只是一个小程序，或者只需要两三个后台任务 | 线程 | 没有额外依赖，理解成本低 | [ch16 选型指南](ch16-concurrency.md) |

```rust
use std::thread;

fn main() {
    let h = thread::spawn(|| (1..=10).sum::<u32>()); // 后台计算
    assert_eq!(h.join().unwrap(), 55);

    let data = vec![1, 2, 3, 4];
    let total: i32 = thread::scope(|s| {             // 借用 data，不需要 Arc
        let h = s.spawn(|| data.iter().sum::<i32>());
        h.join().unwrap()
    });
    assert_eq!(total, 10);
}
```

异步版本需要 tokio 依赖，所以只作为片段展示：

```rust,ignore
// Cargo.toml: tokio = { version = "1", features = ["full"] }
#[tokio::main]
async fn main() {
    let a = tokio::spawn(fetch("a")); // 任务在运行时中并发执行
    let b = tokio::spawn(fetch("b"));
    let _ = (a.await, b.await);
}

async fn fetch(name: &str) -> String {
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    name.to_string()
}
```

## 9. clone 还是借用

| 你的情况 | 选择 | 理由 | 见哪一节 |
| --- | --- | --- | --- |
| 只读访问 | `&T` | 零成本，不转移所有权 | [ch04 §4.2](ch04-ownership.md) |
| 需要修改，且没有别的地方同时在读 | `&mut T` | 同一时间只能有一个可变借用 | [ch04 §4.2](ch04-ownership.md) |
| 需要拥有这个值（存进结构体、返回、送进线程） | 按值接收（move） | 调用方失去所有权，要么 clone 要么不再使用 | [ch04 §4.1](ch04-ownership.md) |
| 两份独立的数据都要继续使用 | `.clone()` | 显式复制，堆数据会分配新内存 | [ch04 §4.1 克隆](ch04-ownership.md) |
| 类型是 `Copy`（整数、`bool`、`char`、`&T` 等） | 直接赋值 | 按位复制，不需要 `clone()` | [ch04 §4.1 Copy](ch04-ownership.md) |
| 共享所有权，只想增加引用计数 | `Rc::clone(&x)`、`Arc::clone(&x)` | 只复制指针，内容不动 | [ch15 §15.4](ch15-smart-pointers.md) |
| 函数接受借用或拥有的值 | `Cow<'_, T>`、`impl AsRef<str>`、`impl Into<String>` | 调用方决定是否分配 | [ch08 §8.2.10](ch08-collections.md)、[x01](x01-idioms-and-patterns.md) |

```rust
#[derive(Clone, Debug, PartialEq)]
struct Config { name: String }

fn show(c: &Config) -> &str { &c.name }                         // 只读借用
fn rename(c: &mut Config, n: &str) { c.name = n.to_string(); }  // 可变借用
fn consume(c: Config) -> String { c.name }                      // 取得所有权

fn main() {
    let mut cfg = Config { name: "a".into() };
    assert_eq!(show(&cfg), "a");
    rename(&mut cfg, "b");
    let copy = cfg.clone(); // 确实需要两份独立数据时才 clone
    assert_eq!(consume(cfg), "b");
    assert_eq!(copy.name, "b");
}
```
