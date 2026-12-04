# 第 8 章 常见集合(Common Collections)

> 对应官方：[ch08-00 Common Collections](https://doc.rust-lang.org/book/ch08-00-common-collections.html) · [ch08-01 Vectors](https://doc.rust-lang.org/book/ch08-01-vectors.html) · [ch08-02 Strings](https://doc.rust-lang.org/book/ch08-02-strings.html) · [ch08-03 Hash Maps](https://doc.rust-lang.org/book/ch08-03-hash-maps.html)
>
> 配套演示：
> - `cargo run -p lab --bin c08_vec_basics`
> - `cargo run -p lab --bin c08_vec_methods`
> - `cargo run -p lab --bin c08_vec_slices`
> - `cargo run -p lab --bin c08_string_basics`
> - `cargo run -p lab --bin c08_string_utf8`
> - `cargo run -p lab --bin c08_string_methods`
> - `cargo run -p lab --bin c08_cow_str`
> - `cargo run -p lab --bin c08_hashmap_basics`
> - `cargo run -p lab --bin c08_hashmap_entry`
> - `cargo run -p lab --bin c08_hashmap_custom_key`
> - `cargo run -p lab --bin c08_other_collections`
> - 综合练习：`cargo run -p lab --bin p07_log_analyzer`（与第 9 章共用）
>
> 难度：入门到进阶 · 阅读时间：约 90 分钟（含跑 demo）

这一章是 Rust 日常写代码的"主力工具箱"。`Vec`、`String`、`HashMap` 三件套，你以后几乎每个程序都会用到。官方书只讲了它们最基础的 20%；这里把另外 80%（容量、排序、切片模式、entry 套路、UTF-8 的坑、什么时候该换别的集合）一起补上，方便你日后当查字典用。

## 本章你会学到

- `Vec<T>`：创建、读取（`[]` 与 `get` 的区别）、遍历、用枚举装多种类型、被 drop 时发生什么
- `Vec` 的"批量方法"：`drain`、`retain`、`dedup`、`splice`、`split_off`、`extract_if`，以及容量管理
- 切片 `&[T]`：`windows` / `chunks` / 模式匹配 / `sort*` / `binary_search`，二维 `Vec` 的坑
- `String` 与 `&str`：怎么创建、拼接、为什么**不能**按下标取字符、UTF-8 的字节 / 码点 / 字形簇三层概念
- 字符串方法大全、`char` 方法、字面量的各种写法、`Cow<str>`
- `HashMap<K, V>`：创建、访问、所有权、`entry` API、遍历顺序为什么是随机的、哈希函数与自定义键
- 标准库里的其他集合：`VecDeque`、`BinaryHeap`、`LinkedList`、`HashSet`、`BTreeSet`、`BTreeMap`
- 一张"该选哪个集合"的决策表（含时间复杂度）

> 🧠 对比：Swift 的 `Array` / `String` / `Dictionary` 分别对应 `Vec` / `String` / `HashMap`。最大的差别有三个：
> 1. Rust 的集合默认是**独占所有权**的，没有 Swift 的写时复制（copy-on-write）。赋值就是 move，要复制得明确写 `.clone()`。
> 2. Rust 的 `String` **不能下标取字符**（Swift 的 `String` 也不能用 `Int` 下标，思路一致，只是 Rust 连"字符下标"这个 API 都不提供）。
> 3. Rust 的 `HashMap` 遍历顺序**每次运行都不同**（Swift 的 `Dictionary` 同样是随机化的，两边一致）。
>
> ObjC 的 `NSArray` / `NSString` / `NSDictionary` 是引用类型 + 运行时动态；Rust 全部是静态类型、值语义。

## 8.0 集合总览

**集合（collection）** 是能装"多个值"的数据结构。数组和元组也能装多个值，但它们的大小在编译期就固定、数据放在栈上。本章讲的集合把数据放在**堆**上：大小可以在运行时增减，不需要编译期确定。

```text
      栈 (stack)                      堆 (heap)
  ┌──────────────────┐          ┌───┬───┬───┬───┬───┬───┐
  │ Vec<i32>         │          │ 1 │ 2 │ 3 │ 4 │   │   │
  │  ptr  ───────────┼────────▶ └───┴───┴───┴───┴───┴───┘
  │  len  = 4        │            ◀── len ──▶
  │  cap  = 6        │            ◀────── cap ───────▶
  └──────────────────┘
```

`Vec`、`String`、`HashMap` 的"本体"都是栈上一个很小的结构（指针 + 长度 + 容量等），真正的数据在堆上。当这个本体离开作用域，堆上的内存也会被释放（回顾第 4 章的所有权与 `Drop`）。

标准库 `std::collections` 里一共有 8 种常用集合（`Vec` 严格说定义在 `std::vec`，但文档把它也算在内），本章先讲书里的三个，再在 [8.4 节](#84-标准库里的其他集合) 里补齐其余的。

> 🔍 想不起名字时：动态数组 = `Vec`（vector）；双端队列 = `VecDeque`（"deque"）；优先队列 / 堆 = `BinaryHeap`；字典 / 哈希表 / map = `HashMap`；有序字典 = `BTreeMap`；集合（去重）= `HashSet` / `BTreeSet`；链表 = `LinkedList`（几乎不用）。

---

## 8.1 用 Vec<T> 存储一列值

**`Vec<T>`**（vector，向量）是一个可以增长的数组：元素类型相同，在内存里连续存放。它是 Rust 里最常用的集合，没有之一。

### 8.1.1 创建 Vec

三种最常见的方式：

```rust
fn main() {
    // 1. Vec::new() —— 空 Vec，必须能推断出元素类型
    let mut a: Vec<i32> = Vec::new();
    a.push(1);

    // 2. vec! 宏 —— 最常用，类型由初始值推断
    let b = vec![1, 2, 3];

    // 3. vec![值; 个数] —— 重复同一个值（值必须实现 Clone）
    let c = vec![0_u8; 5];

    println!("{a:?} {b:?} {c:?}");
    // 输出: [1] [1, 2, 3] [0, 0, 0, 0, 0]
}
```

其他创建方式（`c08_vec_basics` 的步骤 1 里都有）：

```rust
fn main() {
    // 4. 从迭代器 collect —— 类型标注告诉 collect 要造什么
    let squares: Vec<u32> = (1..=5).map(|n| n * n).collect();

    // 5. 从数组或切片转换
    let from_array = Vec::from([10, 20, 30]);
    let from_slice = [7, 8, 9].to_vec();

    // 6. 预留容量（见 8.1.8）
    let with_cap: Vec<String> = Vec::with_capacity(100);

    println!("{squares:?} {from_array:?} {from_slice:?} {}", with_cap.capacity() >= 100);
    // 输出: [1, 4, 9, 16, 25] [10, 20, 30] [7, 8, 9] true
}
```

`Vec::new()` 没有给初始值时，编译器不知道元素类型，需要你标注（`Vec<i32>`），或者靠后面的使用来推断。

> 💡 小知识：`Vec::new()` **不会分配堆内存**。第一次 `push` 才分配。所以创建空 `Vec` 几乎零成本，放心在结构体里用 `Vec::new()` 做默认值。
>
> `Vec<()>` 这种零大小元素的 Vec 永远不分配。

> 🧠 对比：Swift `var a = [Int]()` / `[1,2,3]` / `Array(repeating: 0, count: 5)` 分别对应 `Vec::new()` / `vec![1,2,3]` / `vec![0; 5]`。

### 8.1.2 更新 Vec

要修改，Vec 必须声明为 `mut`。用 `push` 在末尾添加：

```rust
fn main() {
    let mut v = Vec::new();
    v.push(5);
    v.push(6);
    v.push(7);
    v.push(8);
    println!("{v:?}"); // [5, 6, 7, 8]

    let last = v.pop(); // 弹出最后一个，返回 Option<T>（空 Vec 返回 None）
    println!("{last:?} {v:?}"); // Some(8) [5, 6, 7]
}
```

忘了 `mut` 的话：

```rust,compile_fail,E0596
fn main() {
    let v = Vec::new();
    v.push(1);
}
```

```text
error[E0596]: cannot borrow `v` as mutable, as it is not declared as mutable
```

### 8.1.3 读取元素：`[]` 与 `get`

有两种方式取元素，区别在于**越界时怎么办**：

```rust
fn main() {
    let v = vec![1, 2, 3, 4, 5];

    let third: &i32 = &v[2]; // 索引语法：越界会 panic
    println!("第三个元素是 {third}");

    match v.get(2) {
        // get 返回 Option<&T>：越界是 None，不会 panic
        Some(third) => println!("第三个元素是 {third}"),
        None => println!("没有第三个元素"),
    }

    println!("{:?}", v.get(100)); // None
}
```

怎么选？**"越界是 bug，应该立刻崩溃"就用 `[]`；"越界是正常情况，要处理"就用 `get`**（例如下标来自用户输入）。

越界的 `[]` 会 panic：

```rust,should_panic
fn main() {
    let v = vec![1, 2, 3, 4, 5];
    let does_not_exist = &v[100];
    println!("{does_not_exist}");
}
```

```text
thread 'main' panicked at src/main.rs:3:29:
index out of bounds: the len is 5 but the index is 100
```

（`c08_vec_basics` 里用 `catch_unwind` 接住了这个 panic，并打印位置，方便你对照。）

> ⚠️ 坑：下标必须是 `usize`。`let i: i32 = 1; v[i]` 会得到 **E0277**（`the type [{integer}] cannot be indexed by i32`）。需要时写 `v[i as usize]`，或者更好地一开始就用 `usize` 保存下标。

#### 借用规则在 Vec 上的体现

书里这个例子非常重要，请务必自己敲一遍看编译错误：

```rust,compile_fail,E0502
fn main() {
    let mut v = vec![1, 2, 3, 4, 5];

    let first = &v[0]; // 不可变借用

    v.push(6); // 可变借用 —— 冲突！

    println!("The first element is: {first}");
}
```

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> push_borrow.rs:4:5
  |
3 |     let first = &v[0];
  |                  - immutable borrow occurs here
4 |     v.push(6);
  |     ^^^^^^^^^ mutable borrow occurs here
5 |     println!("The first element is: {first}");
  |                                      ----- immutable borrow later used here
```

为什么？`push` 可能触发**扩容**：Vec 申请一块更大的内存，把所有元素搬过去，再释放旧内存。这时 `first` 指向的就是已经释放的旧内存——悬垂引用。借用检查器在编译期就把这种可能性拒绝了。

想保留第一个元素的值，可以先拷贝出来：

```rust
fn main() {
    let mut v = vec![1, 2, 3, 4, 5];
    let first = v[0]; // i32 是 Copy，这里拷贝出一个值，不再借用 v
    v.push(6);
    println!("{first} {v:?}"); // 1 [1, 2, 3, 4, 5, 6]
}
```

> 🧠 对比：C++ 里这正是"迭代器失效"（`std::vector::push_back` 之后旧迭代器 / 引用失效）。C++ 靠文档和程序员自觉，Rust 靠编译器兜底。Java 的 `ArrayList` 在遍历时修改会抛 `ConcurrentModificationException`，Rust 把它提前到编译期。

### 8.1.4 遍历 Vec

用 `for` 遍历。三种写法，对应三种所有权关系：

```rust
fn main() {
    let mut v = vec![100, 32, 57];

    for n in &v {
        // n: &i32，只读
        print!("{n} ");
    }
    println!();

    for n in &mut v {
        // n: &mut i32，要用 * 解引用才能修改
        *n += 50;
    }
    println!("{v:?}"); // [150, 82, 107]

    for n in v {
        // n: i32，按值拿走，v 被消耗（move）
        print!("{n} ");
    }
    println!();
    // 这里 v 已经不能用了
}
```

| 写法 | 等价于 | 元素类型 | 之后还能用 v 吗 |
|---|---|---|---|
| `for x in &v` | `v.iter()` | `&T` | 能 |
| `for x in &mut v` | `v.iter_mut()` | `&mut T` | 能（循环结束后） |
| `for x in v` | `v.into_iter()` | `T` | **不能**（v 被 move） |

想同时拿下标，用 `enumerate`：

```rust
fn main() {
    let v = vec!["a", "b", "c"];
    for (i, s) in v.iter().enumerate() {
        println!("v[{i}] = {s}");
    }
}
```

忘了 `*` 的话：

```rust,compile_fail,E0368
fn main() {
    let mut v = vec![1, 2, 3];
    for n in &mut v {
        n += 50; // n 是 &mut i32，不是 i32
    }
}
```

```text
error[E0368]: binary assignment operation `+=` cannot be applied to type `&mut {integer}`
```

遍历期间不能修改 Vec 的结构（借用规则保证了这一点）：

```rust,compile_fail,E0502
fn main() {
    let mut v = vec![1, 2, 3];
    for x in &v {
        if *x == 2 {
            v.push(4); // 遍历中借用了 v，不能同时修改
        }
    }
}
```

想"一边遍历一边删除/增加"，用 `retain`、`drain`、`extract_if`（见 8.1.8），或者先收集下标再改。

> ⚠️ 坑：`for n in v` 之后再用 `v` 会得到 **E0382**（borrow of moved value）。如果还要用 `v`，写 `for n in &v` 或 `for n in v.iter()`。

### 8.1.5 用枚举存储多种类型

Vec 只能装**同一种类型**，所以 `vec![1, "two"]` 编译不过（**E0308**）。但"枚举的各个变体"属于**同一个类型**，所以可以用枚举绕过去：

```rust
#[derive(Debug)]
enum SpreadsheetCell {
    Int(i32),
    Float(f64),
    Text(String),
}

fn main() {
    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];

    for cell in &row {
        // match 强制你处理所有变体 —— 比"Vec<任意类型>"安全
        match cell {
            SpreadsheetCell::Int(i) => println!("整数 {i}"),
            SpreadsheetCell::Float(f) => println!("浮点 {f}"),
            SpreadsheetCell::Text(s) => println!("文本 {s:?}"),
        }
    }
}
```

输出：

```text
整数 3
文本 "blue"
浮点 10.12
```

Rust 需要在编译期知道每个元素占多大内存，枚举的大小 = 最大变体的大小 + 判别式，所以是确定的。

如果类型的集合在**编译期不确定**（比如插件系统，用户可以扩展新类型），枚举就不够用了，要换成**trait 对象**：`Vec<Box<dyn Trait>>`，见第 18 章。

```rust
trait Shape {
    fn area(&self) -> f64;
}
struct Circle(f64);
struct Square(f64);
impl Shape for Circle {
    fn area(&self) -> f64 { 3.14 * self.0 * self.0 }
}
impl Shape for Square {
    fn area(&self) -> f64 { self.0 * self.0 }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Square(2.0))];
    let total: f64 = shapes.iter().map(|s| s.area()).sum();
    println!("总面积 {total}"); // 7.14
}
```

> 🛠️ 社区实践：能用枚举就用枚举——编译器会检查你是否处理了所有变体，而且没有堆分配和动态派发的开销。`Vec<Box<dyn Trait>>` 留给"类型真的开放"的场景。社区还有 `enum_dispatch` 之类的 crate 在两者之间折中。

### 8.1.6 Vec 被 drop 时，元素也被 drop

和任何结构体一样，`Vec` 离开作用域时会被释放，**它里面的每个元素也会被 drop**：

```rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop({})", self.0);
    }
}

fn main() {
    {
        let _v = vec![Noisy("a"), Noisy("b"), Noisy("c")];
        println!("Vec 创建完毕");
    } // <- 这里 Vec 被 drop
    println!("作用域已结束");
}
```

```text
Vec 创建完毕
drop(a)
drop(b)
drop(c)
作用域已结束
```

注意：**Vec 内部的元素按下标正序 drop**（a、b、c），而**局部变量按声明的反序 drop**（先声明的后 drop）。`c08_vec_basics` 步骤 6 把这两种顺序放在一起对比了。

借用检查器还会保证：只要还存在对 Vec 内容的引用，Vec 就不会被 drop。

### 8.1.7 小结：Vec 的"形状"

`Vec<T>` = 指针 + 长度（`len`）+ 容量（`capacity`）。`len` 是"现在有多少个元素"，`capacity` 是"在不重新分配的前提下最多能放多少个"。下面几节讲的大多数方法，都是在操作这三个量。

---

## 8.1.8 Vec 方法大全（超出官方书的部分）

> 配套演示：`cargo run -p lab --bin c08_vec_methods`

### 容量：`with_capacity` / `capacity` / `reserve` / `shrink_to_fit`

`push` 到容量满了的时候，Vec 会分配一块更大的内存（通常翻倍），把旧元素搬过去。如果你**事先知道**要放多少元素，一次分配到位可以省掉好几次搬家：

```rust
fn main() {
    let mut v: Vec<i32> = Vec::new();
    let mut last_cap = v.capacity();
    for i in 0..20 {
        v.push(i);
        if v.capacity() != last_cap {
            println!("push 第 {:>2} 个: len={} cap={}", i + 1, v.len(), v.capacity());
            last_cap = v.capacity();
        }
    }
}
```

在本机（Rust 1.97）上实测输出：

```text
push 第  1 个: len=1 cap=4
push 第  5 个: len=5 cap=8
push 第  9 个: len=9 cap=16
push 第 17 个: len=17 cap=32
```

第一次扩到 4，之后每次翻倍。但**起始值和增长策略是标准库的实现细节**（对 `u8` 这样的小元素，起始值是 8），别写死。

```rust
fn main() {
    let mut w: Vec<i32> = Vec::with_capacity(10);
    assert!(w.capacity() >= 10); // 注意：是"至少"，不保证恰好
    w.extend(0..3);

    w.reserve(100); // 保证还能再放 100 个而不重新分配
    assert!(w.capacity() >= 103);

    w.shrink_to_fit(); // 把多余容量还给分配器（只是"请求"）
    println!("len={} cap={}", w.len(), w.capacity()); // len=3 cap=3

    w.clear(); // 清空元素，但不释放容量
    println!("len={} cap={}", w.len(), w.capacity()); // len=0 cap=3
}
```

| 方法 | 作用 |
|---|---|
| `Vec::with_capacity(n)` | 创建时预留至少 n 个元素的空间，`len` 仍为 0 |
| `v.capacity()` | 当前容量 |
| `v.reserve(n)` | 保证再放 n 个不重新分配（可能多分配一些） |
| `v.reserve_exact(n)` | 尽量不多分配 |
| `v.shrink_to_fit()` | 把容量缩到接近 `len` |
| `v.shrink_to(n)` | 容量至少保留 n |
| `v.clear()` | 删除所有元素，**保留**容量 |

> 🛠️ 社区实践：循环里反复创建、填充、丢弃同样大小的 `Vec`，可以在循环外建一个，每轮 `clear()` 复用，避免反复分配。
>
> 在热点路径上，`Vec::with_capacity(n)` + `push`（或 `extend`）是最常见的优化。`collect::<Vec<_>>()` 会根据迭代器的 `size_hint` 自动预留。

### 增删：`insert` / `remove` / `swap_remove` / `pop` / `pop_if` / `truncate` / `clear` / `resize`

```rust
fn main() {
    let mut v = vec!['a', 'b', 'c', 'd', 'e'];
    v.insert(1, 'X'); // 在下标 1 插入，后面的元素全部右移：O(n)
    println!("{v:?}"); // ['a', 'X', 'b', 'c', 'd', 'e']

    let removed = v.remove(0); // 删除并返回，后面的元素全部左移：O(n)
    println!("{removed:?} {v:?}"); // 'a' ['X', 'b', 'c', 'd', 'e']

    let removed = v.swap_remove(0); // 用最后一个元素顶替空位：O(1)，但顺序被打乱
    println!("{removed:?} {v:?}"); // 'X' ['e', 'b', 'c', 'd']

    let popped = v.pop_if(|last| *last == 'd'); // 条件满足才弹出最后一个（Rust 1.86+）
    println!("{popped:?} {v:?}"); // Some('d') ['e', 'b', 'c']
}
```

```rust
fn main() {
    let mut v = vec![1, 2, 3, 4, 5, 6];
    v.truncate(4); // 只保留前 4 个；比 len 大就什么也不做
    v.resize(6, 0); // 变长就用给定值补齐，变短就截断
    println!("{v:?}"); // [1, 2, 3, 4, 0, 0]
    v.resize_with(8, Default::default);
    println!("{v:?}"); // [1, 2, 3, 4, 0, 0, 0, 0]
    v.clear();
    println!("{v:?} {}", v.is_empty()); // [] true
}
```

> ⚠️ 坑：`remove(i)` 和 `insert(i, x)` 都是 **O(n)**。在循环里反复 `remove(0)` 是经典的性能陷阱——需要队列行为请用 `VecDeque`（8.4）。如果不在乎顺序，用 `swap_remove` 是 O(1)。
>
> `remove` / `insert` 下标越界会 panic：`removal index (is 10) should be < len (is 4)`。

### 批量操作：`drain` / `split_off` / `splice` / `retain` / `dedup` / `extract_if`

```rust
fn main() {
    // drain(range)：把区间内元素"抽走"，返回迭代器
    let mut v: Vec<i32> = (1..=8).collect();
    let drained: Vec<i32> = v.drain(2..5).collect();
    println!("{drained:?} {v:?}"); // [3, 4, 5] [1, 2, 6, 7, 8]

    // split_off(at)：从 at 处一分为二，返回后半截
    let tail = v.split_off(3);
    println!("{v:?} {tail:?}"); // [1, 2, 6] [7, 8]

    // splice(range, 新元素)：替换区间，返回被换下来的旧元素
    let mut s = vec![1, 2, 3, 4, 5];
    let old: Vec<i32> = s.splice(1..3, [20, 30, 40]).collect();
    println!("{old:?} {s:?}"); // [2, 3] [1, 20, 30, 40, 4, 5]
}
```

`drain` 返回的迭代器持有对 Vec 的可变借用，必须用完或 drop 掉才能再用 Vec：

```rust,compile_fail,E0502
fn main() {
    let mut v = vec![1, 2, 3, 4];
    let d = v.drain(1..3);
    println!("{}", v.len()); // d 还活着，v 被可变借用中
    drop(d);
}
```

```rust
fn main() {
    // retain：保留满足条件的元素（原地过滤）
    let mut v = vec![1, 2, 3, 4, 5, 6, 7, 8];
    v.retain(|x| x % 3 != 0);
    println!("{v:?}"); // [1, 2, 4, 5, 7, 8]

    // dedup：只去掉"相邻"的重复！
    let mut d = vec![1, 1, 2, 2, 2, 3, 1, 1];
    d.dedup();
    println!("{d:?}"); // [1, 2, 3, 1]

    // 想真正去重：先排序再 dedup
    let mut u = vec![3, 1, 2, 3, 1, 2, 3];
    u.sort();
    u.dedup();
    println!("{u:?}"); // [1, 2, 3]

    // dedup_by_key：按键去重相邻元素
    let mut words = vec!["apple", "avocado", "banana", "blueberry", "cherry"];
    words.dedup_by_key(|w| w.chars().next());
    println!("{words:?}"); // ["apple", "banana", "cherry"]

    // extract_if（Rust 1.87+）：把满足条件的元素"摘走"成迭代器，其余留下
    let mut e: Vec<i32> = (1..=10).collect();
    let evens: Vec<i32> = e.extract_if(.., |x| *x % 2 == 0).collect();
    println!("{evens:?} {e:?}"); // [2, 4, 6, 8, 10] [1, 3, 5, 7, 9]
}
```

> ⚠️ 坑：`dedup` 只处理相邻重复。`[1, 2, 1]` 调 `dedup` 还是 `[1, 2, 1]`。要全局去重：`sort` + `dedup`（要求 `Ord`，且改变顺序），或者用 `HashSet` 记录已见过的元素（保序）：
>
> ```rust
> use std::collections::HashSet;
> fn main() {
>     let v = vec![3, 1, 3, 2, 1];
>     let mut seen = HashSet::new();
>     let uniq: Vec<_> = v.into_iter().filter(|x| seen.insert(*x)).collect();
>     println!("{uniq:?}"); // [3, 1, 2]
> }
> ```

> 🔍 想不起名字时：想"过滤并原地修改" → `retain`；"过滤并拿到被过滤掉的元素" → `extract_if`（稳定前叫 `drain_filter`）；"删掉一段" → `drain(a..b)`；"把一段换成别的" → `splice`；"切成两半" → `split_off` / `split_at`；"去重" → `dedup`。

### 合并：`extend` / `extend_from_slice` / `append` / `concat` / `join`

```rust
fn main() {
    let mut a = vec![1, 2];
    a.extend([3, 4]); // 任意 IntoIterator，元素按值移入
    a.extend_from_slice(&[5, 6]); // 切片版，元素要 Clone
    println!("{a:?}"); // [1, 2, 3, 4, 5, 6]

    let mut b = vec![7, 8];
    a.append(&mut b); // 把 b 里的元素整体搬进 a，b 变空
    println!("{a:?} {b:?}"); // [1, 2, 3, 4, 5, 6, 7, 8] []

    let nested = vec![vec![1, 2], vec![3], vec![4, 5]];
    println!("{:?}", nested.concat()); // [1, 2, 3, 4, 5]
    println!("{:?}", nested.join(&0)); // [1, 2, 0, 3, 0, 4, 5]

    let words = vec!["a", "b", "c"];
    println!("{} {}", words.join("-"), words.concat()); // a-b-c abc
}
```

### 其他常用：`first` / `last` / `contains` / `swap` / `reverse` / `rotate_left`

```rust
fn main() {
    let mut v = vec![10, 20, 30, 40];
    println!("{:?} {:?}", v.first(), v.last()); // Some(10) Some(40)
    println!("{} {}", v.contains(&30), v.contains(&99)); // true false

    v.swap(0, 3);
    println!("{v:?}"); // [40, 20, 30, 10]
    v.reverse();
    println!("{v:?}"); // [10, 30, 20, 40]

    if let Some(x) = v.first_mut() {
        *x += 1; // first_mut / last_mut 返回 Option<&mut T>
    }
    v.rotate_left(1);
    println!("{v:?}"); // [30, 20, 40, 11]
    println!("{:?}", v.iter().position(|&x| x == 30)); // Some(0)
}
```

> 💡 小知识：`Vec` 通过 `Deref` 自动拥有所有**切片方法**（`first`、`contains`、`sort`、`iter`、`windows` 等都是 `[T]` 上的方法）。所以看文档时既要看 `Vec` 页面，也要看 `slice` 页面。

---

## 8.1.9 切片、排序、查找

> 配套演示：`cargo run -p lab --bin c08_vec_slices`

### `iter()` / `iter_mut()` / `into_iter()` 的元素类型

这三个方法的区别，本质上是**元素类型**不同。用一个"类型标注"小技巧可以让编译器替你验证：

```rust
fn main() {
    let mut v = vec![String::from("a"), String::from("b")];

    for s in v.iter() {
        let _: &String = s; // 如果类型不符，这行编译不过
    }
    for s in v.iter_mut() {
        let _: &mut String = s;
        s.push('!');
    }
    for s in v.into_iter() {
        let _: String = s; // 按值，v 被消耗
    }
}
```

想从 `&T` 迭代器得到值（`T: Copy` / `Clone`）：

```rust
fn main() {
    let nums = vec![1, 2, 3];
    let doubled: Vec<i32> = nums.iter().map(|&x| x * 2).collect(); // 闭包参数用模式 &x 解引用
    let total: i32 = nums.iter().copied().sum(); // copied()：&i32 -> i32
    println!("{doubled:?} {total}"); // [2, 4, 6] 6
}
```

### 切片 `&[T]`

**切片**是"指向一段连续元素的引用"：一个指针加一个长度，不拥有数据。

```rust
fn sum(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

fn main() {
    let v = vec![10, 20, 30, 40, 50];
    let s: &[i32] = &v[1..4];
    println!("{s:?} len={}", s.len()); // [20, 30, 40] len=3

    println!("{:?} {:?} {:?}", &v[..2], &v[3..], &v[1..=2]);
    // [10, 20] [40, 50] [20, 30]

    // 函数参数优先写 &[T]，而不是 &Vec<T>：Vec、数组、切片都能传
    println!("{} {} {}", sum(&v), sum(&[1, 2, 3]), sum(&v[2..])); // 150 6 120

    let (left, right) = v.split_at(2);
    println!("{left:?} {right:?}"); // [10, 20] [30, 40, 50]
    if let Some((first, rest)) = v.split_first() {
        println!("{first} {rest:?}"); // 10 [20, 30, 40, 50]
    }
}
```

范围越界同样会 panic（`range end index 10 out of range for slice of length 5`），不想 panic 用 `v.get(3..10)`，返回 `None`。

同时拿同一个 Vec 的两段**可变**切片，用 `split_at_mut`（两段不重叠，所以安全）：

```rust
fn main() {
    let mut m = vec![1, 2, 3, 4];
    let (a, b) = m.split_at_mut(2);
    a[0] += b[0]; // 1 + 3
    b[1] += a[1]; // 4 + 2
    println!("{m:?}"); // [4, 2, 3, 6]
}
```

> 💡 小知识：`&[T]` 的内存布局是 **胖指针**（fat pointer）：16 字节（64 位机器上）= 8 字节数据指针 + 8 字节长度。`&str` 同理。

### `windows` / `chunks`

```rust
fn main() {
    let v = [1, 2, 3, 4, 5, 6, 7];

    // windows(n)：长度为 n 的滑动窗口，相邻窗口重叠
    println!("{:?}", v.windows(3).collect::<Vec<_>>());
    // [[1, 2, 3], [2, 3, 4], [3, 4, 5], [4, 5, 6], [5, 6, 7]]
    println!("{}", v.windows(2).all(|p| p[0] < p[1])); // 严格递增吗？true

    // chunks(n)：不重叠地切块，最后一块可能不足 n
    println!("{:?}", v.chunks(3).collect::<Vec<_>>()); // [[1, 2, 3], [4, 5, 6], [7]]

    // chunks_exact(n)：只给整块，余数用 remainder() 取
    println!("{:?}", v.chunks_exact(3).remainder()); // [7]

    // rchunks：从后往前切
    println!("{:?}", v.rchunks(3).collect::<Vec<_>>()); // [[5, 6, 7], [2, 3, 4], [1]]

    // split：按条件分隔
    println!("{:?}", v.split(|x| x % 3 == 0).collect::<Vec<_>>()); // [[1, 2], [4, 5], [7]]
}
```

`windows(0)` 和 `chunks(0)` 会 panic（大小必须非零）。

### 排序：`sort` / `sort_by` / `sort_by_key` / `sort_unstable*`

```rust
use std::cmp::Reverse;

fn main() {
    let mut v = vec![5, 3, 8, 1, 9, 2];
    v.sort();
    println!("{v:?}"); // [1, 2, 3, 5, 8, 9]

    v.sort_by(|a, b| b.cmp(a)); // 降序：交换 a、b
    println!("{v:?}"); // [9, 8, 5, 3, 2, 1]

    v.sort_unstable(); // 不稳定排序：不保证相等元素的相对顺序，但通常更快、不额外分配
    v.sort_by_key(|x| Reverse(*x)); // Reverse 包装 = 降序
    println!("{v:?}"); // [9, 8, 5, 3, 2, 1]
}
```

**稳定**（stable）排序的意思是"相等的元素保持原来的相对顺序"。`sort` / `sort_by` / `sort_by_key` 是稳定的，`sort_unstable*` 不是（但更快、不需要额外内存）。想按"先 A 再 B"排序，用元组做 key：

```rust
fn main() {
    #[derive(Debug)]
    struct Person {
        name: &'static str,
        age: u32,
    }
    let mut people = vec![
        Person { name: "Cathy", age: 30 },
        Person { name: "Bob", age: 25 },
        Person { name: "Alice", age: 30 },
    ];
    people.sort_by_key(|p| (p.age, p.name)); // 元组按字典序比较
    let names: Vec<_> = people.iter().map(|p| p.name).collect();
    println!("{names:?}"); // ["Bob", "Alice", "Cathy"]

    // key 计算很贵时用 sort_by_cached_key（每个元素只算一次 key）
    people.sort_by_cached_key(|p| p.name.to_lowercase());
}
```

**浮点数不能直接 `sort()`**，因为 `f64` 没有实现 `Ord`（`NaN` 与任何值都不可比较）：

```rust,compile_fail,E0277
fn main() {
    let mut v = vec![1.5, 0.2, 9.9];
    v.sort();
}
```

```text
error[E0277]: the trait bound `{float}: Ord` is not satisfied
```

用 `total_cmp`（IEEE 754 的全序，NaN 排在最后）：

```rust
fn main() {
    let mut f = vec![1.5, -0.2, 9.9, f64::NAN, 3.3];
    f.sort_by(|a, b| a.total_cmp(b));
    println!("{f:?}"); // [-0.2, 1.5, 3.3, 9.9, NaN]
}
```

如果确定没有 NaN，也常见 `v.sort_by(|a, b| a.partial_cmp(b).unwrap())`。

> 🛠️ 社区实践：`sort_by_key` 的 key 如果要借用元素本身（例如返回 `&str`），会遇到生命周期限制，此时用 `sort_by(|a, b| a.name.cmp(&b.name))`。需要"不分大小写"之类的复杂排序时，`sort_by_cached_key` 最省心。
>
> 取前 k 大/小：不要全排序，用 `select_nth_unstable`（O(n)）或 `BinaryHeap`（见 8.4）。

### 二分查找：`binary_search`

前提是**已经排好序**。返回 `Result<usize, usize>`：`Ok(下标)` 找到了；`Err(插入点)` 没找到，且插到这个位置能保持有序。

```rust
fn main() {
    let v = [1, 3, 5, 7, 9, 11];
    println!("{:?}", v.binary_search(&7)); // Ok(3)
    println!("{:?}", v.binary_search(&4)); // Err(2)
    println!("{:?}", v.binary_search(&100)); // Err(6)

    // 利用 Err 的下标做"保持有序的插入"
    let mut sorted = vec![1, 3, 5, 9];
    let pos = sorted.binary_search(&7).unwrap_or_else(|p| p);
    sorted.insert(pos, 7);
    println!("{sorted:?}"); // [1, 3, 5, 7, 9]

    // binary_search_by_key / partition_point
    let people = [("a", 10), ("b", 20), ("c", 30)];
    println!("{:?}", people.binary_search_by_key(&20, |&(_, n)| n)); // Ok(1)
    println!("{}", people.partition_point(|&(_, n)| n < 25)); // 2
}
```

> ⚠️ 坑：对没排序的数据调用 `binary_search`，结果是"未指定"的（不是 UB，但答案没意义）。有重复元素时，`Ok(i)` 不保证返回第一个。

### 切片模式匹配

切片可以出现在 `match` / `let` / `if let` 的模式里（第 19 章会系统讲模式）：

```rust
fn describe(s: &[i32]) -> String {
    match s {
        [] => "空".to_string(),
        [x] => format!("只有一个 {x}"),
        [first, .., last] if first == last => format!("首尾相同 {first}"),
        [first, rest @ ..] => format!("首 {first}，余下 {} 个", rest.len()),
    }
}

fn sum(s: &[i32]) -> i32 {
    match s {
        [] => 0,
        [h, t @ ..] => h + sum(t), // 递归求和：经典的 [head, tail @ ..]
    }
}

fn main() {
    for s in [&[][..], &[7], &[1, 2, 1], &[1, 2, 3, 4]] {
        println!("{s:?} => {}", describe(s));
    }
    println!("{}", sum(&[1, 2, 3, 4])); // 10

    let args = vec!["prog", "--name", "rust"];
    if let [_, flag, value] = args.as_slice() {
        println!("{flag} = {value}"); // --name = rust
    }
}
```

输出：

```text
[] => 空
[7] => 只有一个 7
[1, 2, 1] => 首尾相同 1
[1, 2, 3, 4] => 首 1，余下 3 个
```

> 🧠 对比：这相当于 Swift 的 `case [let first, .., let last]`（Swift 没有直接的 rest 模式）、或者 Haskell/Scala 的 `x :: xs`。

### 二维 Vec 与它的坑

```rust
fn main() {
    // vec![行; n] 把"行"克隆 n 次 —— 每行是独立的 Vec，不会共享
    let mut grid = vec![vec![0; 4]; 3];
    grid[1][2] = 7;
    println!("{grid:?}"); // [[0, 0, 0, 0], [0, 0, 7, 0], [0, 0, 0, 0]]
}
```

**坑 1：不能同时可变借用两行。**

```rust,compile_fail,E0499
fn main() {
    let mut grid = vec![vec![0; 3]; 3];
    let a = &mut grid[0];
    let b = &mut grid[1]; // 第二次可变借用整个 grid
    a[0] = 1;
    b[0] = 2;
}
```

```text
error[E0499]: cannot borrow `grid` as mutable more than once at a time
```

编译器看不出 `grid[0]` 和 `grid[1]` 是不同的元素（索引是运行期的值）。解决办法：

```rust
fn main() {
    let mut grid = vec![vec![0; 4]; 3];
    grid.swap(0, 1); // 交换整行，不需要两个借用

    let (top, bottom) = grid.split_at_mut(1); // 切成两段不重叠的可变切片
    top[0][0] = bottom[0][0] + 100;
    println!("{grid:?}");
}
```

**坑 2：每行是单独的堆分配，不是一整块连续内存。** 对大矩阵 / 图像，更常见的是**一维 Vec + 下标换算**，缓存更友好：

```rust
fn main() {
    let (rows, cols) = (3, 4);
    let mut flat = vec![0; rows * cols];
    let (row, col) = (1, 2);
    flat[row * cols + col] = 7; // 下标 = row * cols + col
    println!("{flat:?}"); // [0, 0, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0]
}
```

**坑 3：每行长度可以不同**（锯齿数组），`grid[r][c]` 前要保证 `c` 不越界，或者用 `grid.get(r).and_then(|row| row.get(c))`。

转置的写法：

```rust
fn main() {
    let m = [[1, 2, 3], [4, 5, 6]];
    let t: Vec<Vec<i32>> = (0..3).map(|c| m.iter().map(|row| row[c]).collect()).collect();
    println!("{t:?}"); // [[1, 4], [2, 5], [3, 6]]
}
```

> 🛠️ 社区实践：真正的矩阵运算用 `ndarray`、`nalgebra` 这样的 crate；图像 / 网格游戏用一维 `Vec<T>` 包一层带 `(x, y)` 索引的结构体（实现 `Index<(usize, usize)>`）。


---

## 8.2 用 String 存储 UTF-8 编码的文本

> 配套演示：`c08_string_basics`、`c08_string_utf8`、`c08_string_methods`、`c08_cow_str`

字符串是新手在 Rust 里最容易"撞墙"的地方。原因不复杂：Rust 把"文本"这件事如实地暴露了出来——文本是 UTF-8 字节序列，而"一个字符"到底是什么，取决于你问的是谁（字节？码点？用户眼里的字？）。理解了这一点，所有限制都顺理成章。

### 8.2.1 什么是字符串（Defining Strings）

Rust 的**核心语言**里只有一种字符串类型：**字符串切片 `str`**，通常以借用形式 `&str` 出现。它是对一段 UTF-8 数据的引用。字符串字面量 `"hello"` 的类型是 `&'static str`，数据硬编码在可执行文件里。

**`String`** 是标准库提供的、**拥有所有权的、可增长的、UTF-8 编码的**字符串类型，数据在堆上。

| | `&str` | `String` |
|---|---|---|
| 所有权 | 借用（视图） | 拥有 |
| 能否增长 | 否 | 是 |
| 数据位置 | 任意（静态区 / 堆 / 栈） | 堆 |
| 典型用途 | 函数参数、字面量、切片 | 需要构造、修改、返回的文本 |
| 内部表示 | 指针 + 长度 | 指针 + 长度 + 容量（本质是 `Vec<u8>`） |

两者都是 UTF-8。日常说"字符串"，两个都可能指。

> 🧠 对比：
> - Swift：`String` 拥有数据（写时复制），`Substring` / `StringProtocol` 才是视图。Rust 的 `&str` ≈ `Substring`，但它**不是**另一个类型的"子集"，而是语言一等公民。
> - ObjC：`NSString` 是引用类型，不可变；`NSMutableString` 可变。Rust 靠 `&str` / `String` 区分。
> - C++：`&str` ≈ `std::string_view`，`String` ≈ `std::string`。
> - Java/Go/Python：字符串都不可变，修改产生新对象；Go 的 `string` 也是 UTF-8 字节序列（Go 的 `for range` 迭代的是码点），和 Rust 最接近。

标准库里还有一堆名字里带 "String" 的类型：`OsString` / `OsStr`（操作系统路径、环境变量，不保证是合法 UTF-8）、`CString` / `CStr`（C 字符串，以 `\0` 结尾）、`PathBuf` / `Path`（文件路径，内部是 `OsString`）。它们是为了应对"现实世界的文本并不总是 UTF-8"。第 12 章读取环境变量与文件路径时会再见到。

> 🔍 想不起名字时：字符串切片 = `&str`；"拥有的字符串" = `String`；"字符串视图" = `&str`；"字符"= `char`（4 字节，一个 Unicode 标量值）；"字节串" = `&[u8]` / `Vec<u8>` / `b"..."`。

### 8.2.2 创建新 String（Creating a New String）

```rust
fn main() {
    let a = String::new(); // 空串
    let b = "initial contents".to_string(); // 任何实现了 Display 的类型都有 to_string
    let c = String::from("initial contents"); // 和 to_string 等价
    let d: String = "slice".into(); // Into<String>，常用于函数参数转换
    let e = 42.to_string();

    println!("{a:?} {b} {c} {d} {e}");
}
```

`to_string()` / `String::from()` / `.into()` / `to_owned()` 对 `&str` 来说都是"复制一份到堆上"，选哪个是风格问题；Rust 社区更偏爱 `String::from("..")` 或 `"..".to_string()`，函数参数转换时用 `.into()`。

因为 `String` 是 UTF-8，所以各种语言都能直接放进去：

```rust
fn main() {
    let hello = [
        "السلام عليكم", "Dobrý den", "Hello", "שלום", "नमस्ते",
        "こんにちは", "안녕하세요", "你好", "Olá", "Здравствуйте",
    ];
    for h in hello {
        println!("{h}: {} 字节", h.len());
    }
}
```

> 💡 小知识：`String` 本质就是 `Vec<u8>` 外面包了一层"必须是合法 UTF-8"的保证。所以它拥有 `len` / `capacity` / `with_capacity` / `reserve` / `shrink_to_fit` 这一整套容量方法，行为和 `Vec` 完全相同。

### 8.2.3 更新 String（Updating a String）

String 可以增长，内容也可以像 `Vec` 一样改变。

#### 用 `push_str` 和 `push` 追加

```rust
fn main() {
    let mut s = String::from("foo");
    s.push_str("bar"); // 追加 &str，不拿走参数的所有权
    s.push('!'); // 追加单个 char（注意是单引号）
    println!("{s}"); // foobar!

    let tail = String::from("-tail");
    s.push_str(&tail); // &String 会自动 deref 成 &str
    println!("{tail} 仍可用"); // -tail 仍可用

    s += "?"; // += 等价于 push_str
    println!("{s}"); // foobar!-tail?
}
```

`push_str` 的参数是 `&str` 而不是 `String`，这样调用后你还能继续用参数。

其他修改方法：

```rust
fn main() {
    let mut s = String::from("foobar!-tail?");
    s.insert(0, '>'); // 在字节位置 0 插入 char
    s.insert_str(1, "> "); // 插入 &str
    println!("{s}"); // >> foobar!-tail?

    let popped = s.pop(); // 弹出最后一个 char，返回 Option<char>
    let removed = s.remove(0); // 删除指定字节位置的 char 并返回
    s.truncate(8); // 截断到 8 字节（必须在字符边界上，否则 panic）
    println!("{popped:?} {removed:?} {s:?}"); // Some('?') '>' "> foobar"

    s.clear();
    println!("{s:?} {}", s.is_empty()); // "" true
}
```

#### 用 `+` 或 `format!` 拼接

```rust
fn main() {
    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    let s3 = s1 + &s2; // 注意：s1 被 move 走了，s2 还能用
    println!("{s3}");
}
```

`s1` 为什么不能再用？`+` 调用的是 `String` 的 `Add` trait，签名大致是：

```text
fn add(self, s: &str) -> String
```

- 左边按值传入（`self`）：`s1` 的缓冲区被**复用**，把 `s2` 的内容追加进去，再原样交回来作为结果。这样省了一次分配和拷贝。
- 右边必须是 `&str`：`&s2` 的类型是 `&String`，编译器通过 **deref 强制转换**（deref coercion）自动把它变成 `&str`。

```rust,compile_fail,E0382
fn main() {
    let s1 = String::from("a");
    let s2 = String::from("b");
    let s3 = s1 + &s2;
    println!("{s1}"); // s1 已被 move
}
```

```text
error[E0382]: borrow of moved value: `s1`
 --> moved_plus.rs:5:16
  |
2 |     let s1 = String::from("a");
  |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
3 |     let s2 = String::from("b");
4 |     let s3 = s1 + &s2;
  |              -- value moved here
5 |     println!("{s1}");
  |                ^^ value borrowed here after move
```

另外两个常见错误：

```rust,compile_fail,E0308
fn main() {
    let s1 = String::from("a");
    let s2 = String::from("b");
    let s3 = s1 + s2; // 右边需要 &str，不是 String
}
```

```text
error[E0308]: mismatched types
 --> string_plus_string.rs:4:19
  |
4 |     let s3 = s1 + s2;
  |                   ^^ expected `&str`, found `String`
help: consider borrowing here
  |
4 |     let s3 = s1 + &s2;
  |                   +
```

```rust,compile_fail,E0369
fn main() {
    let s = "hello, " + "world"; // 两个 &str 不能相加
}
```

```text
error[E0369]: cannot add `&str` to `&str`
  |
2 |     let s = "hello, " + "world";
  |             --------- ^ ------- &str
  |             |         |
  |             |         `+` cannot be used to concatenate two `&str` strings
  |
  = note: string concatenation requires an owned `String` on the left
```

多个字符串拼接时，`+` 链很难读：

```rust
fn main() {
    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");

    let s = s1 + "-" + &s2 + "-" + &s3; // s1 被 move
    println!("{s}");
}
```

更好的做法是 `format!`。它和 `println!` 用同样的格式化语法，但返回 `String`，而且**不拿走任何参数的所有权**（内部只是借用）：

```rust
fn main() {
    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");

    let s = format!("{s1}-{s2}-{s3}");
    println!("{s}（s1 仍可用：{s1}）");
}
```

#### `format!` 与 `push_str` / `write!` 的取舍

- 一次性拼几段：`format!` 最清晰。
- 在循环里不停追加：用同一个 `String` 反复 `push_str`，或者 `write!(s, ...)`，复用缓冲区，避免每轮都分配新字符串。
- 已知所有片段：`[a, b, c].concat()` / `.join(", ")` 一次分配到位。

```rust
use std::fmt::Write; // 注意：这是 fmt::Write，不是 io::Write；让 String 支持 write!/writeln!

fn main() {
    let mut out = String::new();
    for i in 1..=5 {
        write!(out, "[{i}]").unwrap(); // 写入 String 实际上不会失败，但 API 返回 Result
    }
    println!("{out}"); // [1][2][3][4][5]

    let joined = (1..=5).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
    println!("{joined}"); // 1,2,3,4,5
    println!("{}", ["a", "b", "c"].concat()); // abc
    println!("{}", ['R', 'u', 's', 't'].iter().collect::<String>()); // Rust
    println!("{}", "ab".repeat(3)); // ababab
}
```

> ⚠️ 坑：`use std::fmt::Write` 与 `use std::io::Write` 同时引入会冲突（两个 trait 都有 `write_fmt`，方法名重叠）。通常只在一个函数内部 `use` 需要的那个。

> 🛠️ 社区实践：函数参数想"接受 `&str` 也接受 `String`"时，常见写法有两种：
> - 只读：参数写 `&str`（调用者传 `&s` 即可）。
> - 需要拿走所有权：参数写 `impl Into<String>`，函数内部 `let s: String = arg.into();`，调用者传 `"abc"` 或 `String` 都行，不用 `.to_string()`。

### 8.2.4 对 String 做索引（Indexing into Strings）

在大多数语言里，`s[0]` 是取第一个字符。Rust 里这行**不能编译**：

```rust,compile_fail,E0277
fn main() {
    let s = String::from("hello");
    let c = s[0];
}
```

```text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> string_index.rs:3:15
  |
3 |     let c = s[0];
  |               ^ string indices are ranges of `usize`
  |
  = help: the trait `SliceIndex<str>` is not implemented for `{integer}`
  = note: you can use `.chars().nth()` or `.bytes().nth()`
          for more information, see chapter 8 in The Book: <https://doc.rust-lang.org/book/ch08-02-strings.html#indexing-into-strings>
```

编译器连"该怎么改"都告诉你了。为什么要这样设计？

#### 内部表示

`String` 是 `Vec<u8>` 的包装。看看 UTF-8 下几个字符各占多少字节：

```rust
fn main() {
    for s in ["Hello", "Здравствуйте", "नमस्ते", "你好"] {
        println!("{s:<14} 字节={:>2} char 数={:>2}", s.len(), s.chars().count());
    }
    for c in ['a', 'é', '你', '🦀'] {
        println!("{c} => U+{:04X}，UTF-8 占 {} 字节", c as u32, c.len_utf8());
    }
}
```

实际输出：

```text
Hello          字节= 5 char 数= 5
Здравствуйте   字节=24 char 数=12
नमस्ते         字节=18 char 数= 6
你好             字节= 6 char 数= 2
a => U+0061，UTF-8 占 1 字节
é => U+00E9，UTF-8 占 2 字节
你 => U+4F60，UTF-8 占 3 字节
🦀 => U+1F980，UTF-8 占 4 字节
```

`len()` 返回的是**字节数**，不是字符数。西里尔字母每个 2 字节，常用汉字 3 字节，emoji 4 字节。所以 `"Здравствуйте".len()` 是 24 而不是 12。

假设 `s[0]` 合法，对 `"Здравствуйте"` 它该返回什么？第一个字节 `208`？那不是 `З`，只是 `З` 的前半截，没有任何意义。为了避免这类错误，Rust 干脆不让你编译。

#### 字节、标量值、字形簇

同一个字符串，可以从**三个层次**去看。以印地语 "नमस्ते" 为例：

- **字节**（`u8`）：`[224, 164, 168, 224, 164, 174, 224, 164, 184, 224, 165, 141, 224, 164, 164, 224, 165, 135]`，共 18 个
- **Unicode 标量值**（Rust 的 `char`）：`['न', 'म', 'स', '्', 'त', 'े']`，共 6 个。其中第 4 个和第 6 个是"变音符"（组合记号），单独没有意义
- **字形簇**（grapheme cluster，接近"用户眼里的一个字"）：`["न", "म", "स्", "ते"]`，共 4 个

Rust 没有选择其中任何一个当作"默认的下标含义"，而是让你**明确说出想要哪一层**：`.bytes()` / `.chars()` / （第三方的）`graphemes`。

另一个原因是**性能保证**：索引操作按约定是 O(1)。但在 UTF-8 里要找到"第 n 个字符"，必须从头扫描，O(n)。Rust 不想在一个看起来很便宜的语法后面藏着 O(n) 的成本。

想取第 n 个字符，明确写出来，成本一目了然：

```rust
fn main() {
    let hello = String::from("Здравствуйте");
    println!("{:?}", hello.chars().next()); // Some('З')
    println!("{:?}", hello.chars().nth(3)); // Some('а')，第 4 个字符，O(n)
    println!("{:?}", hello.chars().last()); // Some('е')

    // 想要"第 n 个字符起的子串"，先算字节偏移
    let (byte_idx, ch) = hello.char_indices().nth(3).unwrap();
    println!("第 4 个字符 {ch:?} 的字节偏移 = {byte_idx}"); // 6
    println!("{}", &hello[byte_idx..]); // авствуйте
}
```

> 🧠 对比：Swift 同样不允许 `s[0]`，要用 `s[s.index(s.startIndex, offsetBy: 3)]`，而且 Swift 默认的 `Character` 是**字形簇**，所以 `"नमस्ते".count` 是 4。Rust 的 `char` 是码点，所以 `.chars().count()` 是 6。
> Python 3 的 `str` 按码点下标，`s[0]` 合法，但内部是定宽存储，空间换时间。JavaScript 的 `s[0]` 取的是 UTF-16 码元，遇到 emoji 会得到半个字符。Go 的 `s[0]` 是**字节**。

### 8.2.5 字符串切片（Slicing Strings）

字符串切片 `&s[a..b]` 的范围是**字节**范围：

```rust
fn main() {
    let hello = "Здравствуйте";
    let s = &hello[0..4];
    println!("{s}"); // Зд —— 每个西里尔字母 2 字节，0..4 恰好是 2 个字母
}
```

如果范围的边界落在某个字符**中间**，运行时 panic：

```rust,should_panic
fn main() {
    let hello = "Здравствуйте";
    let s = &hello[0..1]; // 'З' 占 0..2，切到 1 就切坏了
    println!("{s}");
}
```

```text
end byte index 1 is not a char boundary; it is inside 'З' (bytes 0..2 of string)
```

（panic 消息的具体措辞会随 Rust 版本略有调整，以上是 1.97.1 的实际输出。）

安全的做法：

```rust
fn truncate_chars(s: &str, max: usize) -> &str {
    match s.char_indices().nth(max) {
        Some((idx, _)) => &s[..idx], // idx 一定在字符边界上
        None => s,
    }
}

fn main() {
    let hello = "Здравствуйте";
    println!("{:?}", hello.get(0..1)); // None —— get 不会 panic
    println!("{:?}", hello.get(0..2)); // Some("З")
    println!("{} {}", hello.is_char_boundary(1), hello.is_char_boundary(2)); // false true
    println!("{}", truncate_chars("你好世界和平", 3)); // 你好世
}
```

> 💡 小知识：标准库的 `str::floor_char_boundary(i)`（"把 i 向下取整到最近的字符边界"，在 Rust 1.97 上可以直接使用，`c08_string_utf8` 步骤 7 里用到了）适合"最多截 N 字节，但别切坏字符"的需求。如果你要兼容更老的编译器，可以像 demo 里那样手写一个循环：`while !s.is_char_boundary(i) { i -= 1 }`。

> ⚠️ 坑：直接对用户输入、网络数据做 `&s[..n]` 是常见的"线上 panic"来源。处理中文、emoji 的代码，一定用 `get(..)`、`char_indices()` 或 `chars().take(n)`，别手写字节下标。

### 8.2.6 遍历字符串（Iterating Over Strings）

需要什么就明确调用什么方法：

```rust
fn main() {
    let namaste = "नमस्ते";

    print!("chars: ");
    for c in namaste.chars() {
        print!("{c} ");
    }
    println!(); // न म स ् त े

    print!("bytes: ");
    for b in namaste.bytes() {
        print!("{b} ");
    }
    println!(); // 224 164 168 224 164 174 ...

    print!("char_indices: ");
    for (i, c) in namaste.char_indices() {
        print!("{i}:{c} ");
    }
    println!(); // 0:न 3:म 6:स 9:् 12:त 15:े
}
```

| 方法 | 产出 | 用途 |
|---|---|---|
| `s.chars()` | `char`（Unicode 标量值） | 逐字符处理 |
| `s.bytes()` | `u8` | 按字节处理（如 ASCII 协议、哈希） |
| `s.char_indices()` | `(字节偏移, char)` | 既要字符又要位置（切片用） |
| `s.lines()` | `&str`（每行） | 逐行（自动处理 `\r\n`） |
| `s.split_whitespace()` | `&str`（每个词） | 按空白分词 |
| `s.as_bytes()` | `&[u8]` | 取字节切片 |

> 🧠 对比：`s.chars().rev()` 能反转字符串，但会把"字母 + 组合记号"拆开（反转后组合记号跑到前面）。要正确反转"用户眼里的字符"，需要字形簇迭代器。

### 8.2.7 处理字符串的复杂性（Handling the Complexities of Strings）

总结起来：**正确处理 UTF-8 是有代价的，Rust 选择让你提前面对，而不是在运行时默默出错。** 好处是，只要程序通过了编译、没有主动写字节下标，你就几乎不会遇到"处理非 ASCII 字符时的诡异 bug"。

#### 字形簇：标准库不提供

```rust
fn main() {
    // 'é' 可以是 1 个码点 U+00E9，也可以是 'e' + 组合重音符 U+0301
    let precomposed = "\u{00E9}";
    let decomposed = "e\u{0301}";
    println!("{} {}", precomposed.len(), precomposed.chars().count()); // 2 1
    println!("{} {}", decomposed.len(), decomposed.chars().count()); // 3 2
    println!("{}", precomposed == decomposed); // false —— 看起来一样，但字节不同

    // 国旗 emoji = 两个"区域指示符"码点
    let flag = "🇨🇳";
    println!("{} {}", flag.chars().count(), flag.len()); // 2 8
}
```

> 🛠️ 社区实践：
> - 按字形簇切分：**`unicode-segmentation`** crate（`s.graphemes(true)`）。
> - Unicode 规范化后再比较：**`unicode-normalization`**（NFC / NFD）。
> - 终端显示宽度（中文占 2 列）：**`unicode-width`**。
> - 本地化排序（中文拼音、笔画）：`icu` 系列 crate，标准库做不到——`sort()` 对字符串是**按字节字典序**，中文按码点排序，不是拼音序（`c08_string_methods` 步骤 9 里能看到 `["刘", "张", "李", "王"]`）。

#### 字节与字符串互转

```rust
fn main() {
    // 字节 -> String：校验 UTF-8，失败返回 Err
    let ok = String::from_utf8(vec![228, 189, 160, 229, 165, 189]);
    println!("{ok:?}"); // Ok("你好")

    let bad = vec![b'h', b'i', 0xff, b'!'];
    match String::from_utf8(bad.clone()) {
        Ok(s) => println!("意外成功 {s}"),
        Err(e) => {
            println!("{e}"); // invalid utf-8 sequence of 1 bytes from index 2
            println!("{}", e.utf8_error().valid_up_to()); // 2
            // e.into_bytes() 能拿回原来的字节
        }
    }

    // 有损转换：非法字节换成 U+FFFD（�），返回 Cow<str>
    println!("{}", String::from_utf8_lossy(&bad)); // hi�!

    // 借用版：不分配
    println!("{:?}", std::str::from_utf8(b"hello")); // Ok("hello")
}
```

`String::from_utf8_unchecked` 是 `unsafe` 的，跳过校验；除非你有 100% 把握，否则别用。

#### 字节串字面量

```rust
fn main() {
    let bs = b"rust\n"; // 类型是 &[u8; 5]
    println!("{bs:?}"); // [114, 117, 115, 116, 10]
    println!("{}", b'A'); // 65 —— u8 字面量
}
```

---

## 8.2.8 字符串方法速查（超出官方书的部分）

> 配套演示：`cargo run -p lab --bin c08_string_methods`

下面所有方法都是 `&str` 上的方法（`String` 通过 `Deref` 自动拥有），返回新值或迭代器，**不会修改原串**。（会修改的在 8.2.3 和本节末尾。）

### 查找

```rust
fn main() {
    let s = "the quick brown fox jumps over the lazy dog";
    println!("{}", s.contains("fox")); // true
    println!("{}", s.starts_with("the")); // true
    println!("{}", s.ends_with('g')); // true
    println!("{:?}", s.find("the")); // Some(0)         —— 返回字节偏移
    println!("{:?}", s.rfind("the")); // Some(31)
    println!("{:?}", s.find(char::is_whitespace)); // Some(3)
    println!("{:?}", s.find(['x', 'z'])); // Some(18)    —— 字符数组也能当模式
    println!("{}", s.matches('o').count()); // 4
    println!("{:?}", s.match_indices("the").collect::<Vec<_>>()); // [(0, "the"), (31, "the")]
}
```

这些方法的参数叫 **模式（Pattern）**，可以是：`&str`、`char`、`[char; N]` / `&[char]`、或闭包 `FnMut(char) -> bool`、或函数名（如 `char::is_whitespace`）。

### 切分

```rust
fn main() {
    let csv = "name,age,,city";
    println!("{:?}", csv.split(',').collect::<Vec<_>>()); // ["name", "age", "", "city"]
    println!("{:?}", csv.splitn(2, ',').collect::<Vec<_>>()); // ["name", "age,,city"]
    println!("{:?}", csv.rsplit(',').collect::<Vec<_>>()); // ["city", "", "age", "name"]

    // 末尾分隔符：split 会产生空串，split_terminator 不会
    println!("{:?}", "a;b;".split(';').collect::<Vec<_>>()); // ["a", "b", ""]
    println!("{:?}", "a;b;".split_terminator(';').collect::<Vec<_>>()); // ["a", "b"]

    // 一分为二：key=value 解析最常用
    println!("{:?}", "key=value=x".split_once('=')); // Some(("key", "value=x"))
    println!("{:?}", "key=value=x".rsplit_once('=')); // Some(("key=value", "x"))
    println!("{:?}", "novalue".split_once('=')); // None

    // 按空白分词：连续空白视为一个分隔，开头结尾空白忽略
    let text = "  a   b\tc\n d  ";
    println!("{:?}", text.split(' ').collect::<Vec<_>>()); // ["", "", "a", "", "", "b\tc\n", "d", "", ""]
    println!("{:?}", text.split_whitespace().collect::<Vec<_>>()); // ["a", "b", "c", "d"]

    // 按行：自动处理 \n 和 \r\n，末尾没有多余的空行
    println!("{:?}", "line1\nline2\r\nline3\n".lines().collect::<Vec<_>>());
    // ["line1", "line2", "line3"]
}
```

> ⚠️ 坑：`split(' ')` 遇到连续空格会产生空字符串；要"按任意空白分词"请用 `split_whitespace()`。

### 去空白 / 去前后缀

```rust
fn main() {
    let s = "  \t hello world \n";
    println!("{:?}", s.trim()); // "hello world"
    println!("{:?}", s.trim_start()); // "hello world \n"
    println!("{:?}", s.trim_end()); // "  \t hello world"
    println!("{:?}", "xxhixx".trim_matches('x')); // "hi"
    println!("{:?}", "007".trim_start_matches('0')); // "7"

    // strip_prefix / strip_suffix：去掉并告诉你"有没有去掉"
    println!("{:?}", "http://a.com".strip_prefix("http://")); // Some("a.com")
    println!("{:?}", "ftp://a.com".strip_prefix("http://")); // None
    println!("{:?}", "main.rs".strip_suffix(".rs")); // Some("main")
}
```

`trim_left` / `trim_right` 已弃用（"左右"在从右往左书写的文字里有歧义），用 `trim_start` / `trim_end`。

### 转换（返回新 String）

```rust
fn main() {
    let s = "Hello, Wörld";
    println!("{}", s.to_uppercase()); // HELLO, WÖRLD
    println!("{}", s.to_lowercase()); // hello, wörld
    println!("{}", "ß".to_uppercase()); // SS —— 长度变了！大小写转换不是一对一
    println!("{}", s.to_ascii_uppercase()); // HELLO, WöRLD —— 只改 ASCII
    println!("{}", s.replace('l', "L")); // HeLLo, WörLd
    println!("{}", s.replacen('l', "L", 2)); // HeLLo, Wörld
    println!("{}", "ab".repeat(3)); // ababab
    println!("{}", "Rust".eq_ignore_ascii_case("rUST")); // true
    println!("{}", "tab\there \"q\"".escape_debug()); // tab\there \"q\"
}
```

标准库**没有**"首字母大写"的方法，常见写法：

```rust
fn capitalize(s: &str) -> String {
    let mut cs = s.chars();
    match cs.next() {
        Some(f) => f.to_uppercase().chain(cs).collect(), // to_uppercase 返回迭代器（可能多个字符）
        None => String::new(),
    }
}

fn main() {
    println!("{}", capitalize("rust")); // Rust
}
```

### `parse`：字符串转其他类型

`parse::<T>()` 对任何实现了 `FromStr` 的类型都可用，返回 `Result<T, T::Err>`：

```rust
fn main() {
    let n: i32 = "42".parse().unwrap(); // 目标类型由标注决定
    let f = "3.14".parse::<f64>().unwrap(); // 或者 turbofish
    let b = "true".parse::<bool>().unwrap();
    let c = "x".parse::<char>().unwrap();
    println!("{n} {f} {b} {c}");

    println!("{:?}", "4x2".parse::<i32>()); // Err(ParseIntError { kind: InvalidDigit })
    println!("{:?}", "".parse::<i32>()); // Err(ParseIntError { kind: Empty })
    println!("{:?}", "999".parse::<u8>()); // Err(ParseIntError { kind: PosOverflow })
    println!("{:?}", "-1".parse::<u32>()); // Err(ParseIntError { kind: InvalidDigit })
    println!("{:?}", " 7".parse::<i32>()); // Err(... InvalidDigit)  —— 不会自动 trim
    println!("{:?}", " 7".trim().parse::<i32>()); // Ok(7)
    println!("{:?}", "+5".parse::<i32>()); // Ok(5)
    println!("{:?}", "1e3".parse::<f64>()); // Ok(1000.0)
    println!("{:?}", i64::from_str_radix("ff", 16)); // Ok(255)
}
```

忘了写目标类型会让编译器无法推断：

```rust,compile_fail,E0284
fn main() {
    let n = "5".parse().unwrap();
}
```

```text
error[E0284]: type annotations needed
```

### 原地修改 `String` 的方法

```rust
fn main() {
    let mut s = String::from("hello world");
    s.retain(|c| c != 'l'); // 保留满足条件的字符
    println!("{s}"); // heo word

    let drained: String = s.drain(..2).collect(); // 抽走前 2 字节
    println!("{drained:?} {s:?}"); // "he" "o word"

    s.replace_range(0..1, "O"); // 用新串替换一段字节范围
    println!("{s}"); // O word

    let tail = s.split_off(3);
    println!("{s:?} {tail:?}"); // "O w" "ord"

    s.extend(['a', 'b']);
    s.extend(["cd", "ef"]);
    println!("{s}"); // O wabcdef

    let bytes: Vec<u8> = String::from("hi").into_bytes(); // 消耗 String，不拷贝
    let boxed: Box<str> = String::from("fixed").into_boxed_str(); // 去掉容量字段，不可增长
    println!("{bytes:?} {boxed}");
}
```

### 比较与排序

字符串比较是**字节字典序**（对 UTF-8 来说，等价于按码点序），不是字母表序：

```rust
fn main() {
    println!("{}", "apple" < "banana"); // true
    println!("{}", "Zebra" < "apple"); // true —— 大写字母的码点比小写小

    let mut words = vec!["banana", "Apple", "cherry", "apple", "Zebra"];
    words.sort();
    println!("{words:?}"); // ["Apple", "Zebra", "apple", "banana", "cherry"]
    words.sort_by_key(|w| w.to_lowercase());
    println!("{words:?}"); // ["Apple", "apple", "banana", "cherry", "Zebra"]
}
```

---

## 8.2.9 `char` 与字面量

### `char` 的方法

`char` 是 4 字节的 Unicode 标量值（不是 `u8`），写成单引号 `'a'`。

```rust
fn main() {
    let c = '7';
    println!("{} {} {}", c.is_alphabetic(), c.is_numeric(), c.is_alphanumeric()); // false true true
    println!("{:?} {:?}", c.to_digit(10), 'a'.to_digit(16)); // Some(7) Some(10)
    println!("{}", ' '.is_whitespace()); // true
    println!("{} {}", 'Z'.is_uppercase(), 'z'.is_lowercase()); // true true
    println!("{}", '_'.is_ascii_punctuation()); // true

    println!("{} {}", 'a' as u32, 'a' as u8); // 97 97
    println!("{:?}", char::from_u32(0x4F60)); // Some('你')
    println!("{:?}", char::from_u32(0xD800)); // None —— 代理区，不是合法 char
    println!("{:?}", char::from_digit(7, 10)); // Some('7')
    println!("{:?}", char::from(65u8)); // 'A'
    println!("{}", 'ß'.to_uppercase()); // SS —— 返回迭代器，Display 可直接打印
    println!("{}", ('a'..='e').collect::<String>()); // abcde
    println!("{:?}", 0xE9u8 as char); // 'é' —— u8 as char 是按 Latin-1 解释，不是 UTF-8！
}
```

用 `char` 做个凯撒密码：

```rust
fn main() {
    let shifted: String = "abcxyz"
        .chars()
        .map(|c| (((c as u8 - b'a' + 3) % 26) + b'a') as char)
        .collect();
    println!("{shifted}"); // defabc
}
```

### 字符串字面量的各种写法

```rust
fn main() {
    // 1. 普通字符串：支持转义
    println!("换行\\n 制表\\t 引号\\\" 反斜杠\\\\");
    println!("\x41 \u{4F60} \u{1F980}"); // \x 只能到 \x7F；\u{...} 写任意码点

    // 2. 行尾的 \ 会吞掉换行和下一行开头的空白 —— 写长字符串很有用
    let long = "第一段 \
                第二段";
    println!("{long}"); // 第一段 第二段

    // 3. 原始字符串 r"..." / r#"..."# / r##"..."##：不处理转义
    let raw = r"C:\Users\rust\n 不转义";
    let raw2 = r#"他说："你好" ——里面可以放双引号"#;
    let raw3 = r##"里面还能放 "# 这种"##;
    println!("{raw}\n{raw2}\n{raw3}");

    // 4. 字节字符串 b"..."：类型 &[u8; N]，只能放 ASCII 和 \x 转义
    let bytes = b"GET /\r\n";
    let braw = br"raw\bytes"; // 原始字节串
    println!("{bytes:?} {braw:?}");

    // 5. C 字符串字面量 c"..."（Rust 1.77+）：以 \0 结尾的 &CStr，用于 FFI
    let c = c"hello";
    println!("{c:?} {}", c.to_bytes_with_nul().len()); // "hello" 6

    // 6. 字面量里的真实换行就是换行
    let multi = "line1
line2";
    println!("{multi:?}"); // "line1\nline2"
}
```

| 写法 | 类型 | 转义 | 典型用途 |
|---|---|---|---|
| `"..."` | `&str` | 有 | 普通文本 |
| `r"..."` / `r#"..."#` | `&str` | 无 | 正则、Windows 路径、JSON、HTML 片段 |
| `b"..."` | `&[u8; N]` | 有（仅 ASCII） | 协议字节、魔数 |
| `br"..."` | `&[u8; N]` | 无 | 原始字节 |
| `c"..."` | `&CStr` | 有 | 传给 C API |
| `'a'` | `char` | 有 | 单个字符 |
| `b'a'` | `u8` | 有 | 单个字节 |

> 🔍 想不起名字时：写正则或路径时"不想转义反斜杠" → **raw string**（`r#"..."#`）；"字符串里有很多双引号" → raw string；"字节字面量" → `b"..."`；"多行不要缩进" → 行尾 `\` 或 `concat!`；"编译期拼接字符串" → `concat!("a", "b")`；"把文件内容编译进二进制" → `include_str!("file.txt")`。

---

## 8.2.10 `Cow<str>`：能借就借，必须改才克隆

> 配套演示：`cargo run -p lab --bin c08_cow_str`

**`Cow`**（Clone-on-Write，写时克隆）是标准库的一个枚举，两种状态：

```text
enum Cow<'a, B: ?Sized + ToOwned> {
    Borrowed(&'a B),      // 借用，零成本
    Owned(<B as ToOwned>::Owned), // 拥有（对 str 来说就是 String）
}
```

典型场景：**一个函数"大多数时候不用改输入，偶尔要改"**。不用 `Cow` 的话，你要么每次都分配（浪费），要么返回类型写不出来（有时 `&str`、有时 `String`）。

```rust
use std::borrow::Cow;

/// 转义 HTML：大多数输入没有特殊字符，这时不必分配新字符串
fn escape_html(input: &str) -> Cow<'_, str> {
    if !input.contains(['<', '>', '&']) {
        return Cow::Borrowed(input); // 零拷贝快路径
    }
    let mut out = String::with_capacity(input.len() + 8);
    for c in input.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            _ => out.push(c),
        }
    }
    Cow::Owned(out) // 慢路径：确实改了，才拥有新数据
}

fn main() {
    let clean = "hello world";
    let r1 = escape_html(clean);
    let r2 = escape_html("a < b && c > d");
    println!("{r1} / {r2}");
    // 指针相同 = 同一块内存，证明没有拷贝
    println!("{}", std::ptr::eq(r1.as_ptr(), clean.as_ptr())); // true
    println!("{}", r2.len()); // 28 —— Cow 可以直接当 &str 用（Deref）
}
```

常用 API：

- `cow.to_mut()`：取得 `&mut String`；如果是 `Borrowed`，**此时才克隆**成 `Owned`
- `cow.into_owned()`：拿到 `String`（`Owned` 直接给，`Borrowed` 克隆）
- `Cow::from("lit")` / `"lit".into()`，`String::from(..).into()`

```rust
use std::borrow::Cow;

fn main() {
    let mut c: Cow<str> = Cow::Borrowed("abc");
    c.to_mut().push_str("def"); // 第一次 to_mut：克隆成 Owned，之后直接改
    println!("{c}"); // abcdef

    // 标准库里最常见的 Cow 来源
    let lossy = String::from_utf8_lossy(b"ok bytes"); // 合法 → Borrowed
    let lossy2 = String::from_utf8_lossy(&[b'o', b'k', 0xff]); // 非法 → Owned（含 �）
    println!("{lossy} {lossy2}");

    // 返回 Cow<'static, str> 是"错误消息 / 默认文案"的常见套路：静态文案不分配
    fn message(code: u32) -> Cow<'static, str> {
        match code {
            404 => Cow::Borrowed("not found"),
            other => Cow::Owned(format!("unknown code {other}")),
        }
    }
    println!("{} / {}", message(404), message(418));
}
```

`Cow` 不只用于字符串：`Cow<[T]>`、`Cow<Path>` 同理（`c08_cow_str` 步骤 6 有 `Cow<[i32]>` 的例子）。

> 🛠️ 社区实践：`Cow<'static, str>` 在错误类型、日志库、序列化库里非常常见（`serde` 的 `#[serde(borrow)]`、`tracing` 的字段名等）。**不要为了"可能优化"到处用 `Cow`**：只有在真正测到分配是瓶颈、或者 API 需要同时接受借用与拥有时才用。普通业务代码里，`String` 和 `&str` 足够了。

> 🔍 想不起名字时："有时借用有时拥有" → `Cow`（`std::borrow::Cow`）；"写的时候才复制" → copy-on-write / clone-on-write；"零拷贝解析" → `Cow` 或 `&'a str` 带生命周期。


---

## 8.3 在哈希 map 中存储键值对

> 配套演示：`c08_hashmap_basics`、`c08_hashmap_entry`、`c08_hashmap_custom_key`

**`HashMap<K, V>`**（哈希映射 / 字典 / hash table）把类型 `K` 的键映射到类型 `V` 的值。内部用**哈希函数**决定每个键值对放在内存的哪个位置。查找、插入、删除平均都是 **O(1)**。

和 `Vec` 不同，`HashMap` **不在 prelude 里**，需要 `use std::collections::HashMap;`，也没有内建的构造宏（`vec!` 那样的）。

> 🧠 对比：Swift `Dictionary<K, V>`、ObjC `NSDictionary`、Python `dict`、JS `Map` / `Object`、Java `HashMap`、Go `map`、C++ `std::unordered_map`。Rust 的 `HashMap` 内部是 **SwissTable**（`hashbrown` crate 的实现，Google 的 Abseil flat_hash_map 同款）。

### 8.3.1 创建新的 HashMap

```rust
use std::collections::HashMap;

fn main() {
    // 1. new + insert（类型由后续 insert 推断）
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    // 2. 从数组：HashMap::from([(k, v), ...])（Rust 1.56+），最简洁
    let m2 = HashMap::from([("a", 1), ("b", 2), ("c", 3)]);

    // 3. 两个 Vec zip 起来 collect —— 书里的写法
    let teams = vec![String::from("Blue"), String::from("Yellow")];
    let initial_scores = vec![10, 50];
    let m3: HashMap<_, _> = teams.into_iter().zip(initial_scores).collect();

    // 4. 任何 (K, V) 迭代器都能 collect；键重复时，后者覆盖前者
    let m4: HashMap<char, usize> = "hello".chars().enumerate().map(|(i, c)| (c, i)).collect();
    println!("{}", m4[&'l']); // 3 —— 'l' 出现两次（下标 2、3），保留最后一次

    // 5. 预留容量，避免多次 rehash
    let m5: HashMap<i32, i32> = HashMap::with_capacity(100);
    println!("{} {} {} {}", scores.len(), m2.len(), m3.len(), m5.len());
}
```

和 `Vec` 一样，所有的键必须是同一类型，所有的值也必须是同一类型（键和值的类型可以不同）。

### 8.3.2 访问 HashMap 中的值

```rust
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    // get 返回 Option<&V>。参数是 &Q：键是 String 时可以直接用 &str 查（Borrow trait）
    let team_name = String::from("Blue");
    let score = scores.get(&team_name).copied().unwrap_or(0); // copied()：Option<&i32> -> Option<i32>
    println!("{score}"); // 10

    println!("{:?}", scores.get("Red")); // None
    println!("{}", scores.contains_key("Blue")); // true
    println!("{}", scores["Blue"]); // 10 —— 索引语法，键不存在会 panic（"no entry found for key"）
    println!("{:?}", scores.get_key_value("Yellow")); // Some(("Yellow", 50))

    // get_mut：拿到可变引用，就地修改
    if let Some(v) = scores.get_mut("Blue") {
        *v += 5;
    }
    println!("{}", scores["Blue"]); // 15
}
```

遍历（顺序是**随机**的，见 8.3.5）：

```rust
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    for (key, value) in &scores {
        println!("{key}: {value}");
    }
    // 只要键 / 只要值
    let mut keys: Vec<_> = scores.keys().collect();
    keys.sort();
    println!("{keys:?}"); // ["Blue", "Yellow"]
    let total: i32 = scores.values().sum();
    println!("{total}"); // 60
}
```

> ⚠️ 坑：`map[&key]` 在键不存在时直接 panic。在不确定键是否存在的场景一律用 `get`。

### 8.3.3 HashMap 与所有权

- 对 `Copy` 类型（如 `i32`），值被**拷贝**进 map。
- 对拥有所有权的类型（如 `String`），值被 **move** 进 map，map 成了它的主人。

```rust,compile_fail,E0382
use std::collections::HashMap;

fn main() {
    let field_name = String::from("Favorite color");
    let field_value = String::from("Blue");

    let mut map = HashMap::new();
    map.insert(field_name, field_value);
    // field_name 和 field_value 在这里已经失效
    println!("{field_name}");
}
```

```text
error[E0382]: borrow of moved value: `field_name`
```

如果往里放**引用**，引用指向的数据必须比 map 活得更久。借用检查器会替你把关：

```rust,compile_fail,E0597
use std::collections::HashMap;

fn main() {
    let m4: HashMap<&str, &String>;
    {
        let short = String::from("short");
        let mut tmp = HashMap::new();
        tmp.insert("k", &short);
        m4 = tmp;
    } // short 在这里被 drop，但 m4 还借着它
    println!("{m4:?}");
}
```

```text
error[E0597]: `short` does not live long enough
  |
5 |         let short = String::from("short");
  |             ----- binding `short` declared here
7 |         tmp.insert("k", &short);
  |                         ^^^^^^ borrowed value does not live long enough
9 |     }
  |     - `short` dropped here while still borrowed
10|     println!("{m4:?}");
  |                -- borrow later used here
```

### 8.3.4 更新 HashMap

#### 覆盖一个值

对已存在的键再次 `insert`，旧值被替换，**并作为 `Some(旧值)` 返回**：

```rust
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();
    println!("{:?}", scores.insert("Blue", 10)); // None —— 之前没有
    println!("{:?}", scores.insert("Blue", 25)); // Some(10) —— 返回被覆盖的旧值
    println!("{scores:?}"); // {"Blue": 25}
}
```

#### 只在键不存在时插入：`entry` + `or_insert`

`entry(key)` 返回一个 `Entry` 枚举（`Occupied` 或 `Vacant`）。`or_insert(v)`：存在就什么也不做，不存在就插入 `v`，**两种情况下都返回对值的 `&mut V`**。

```rust
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);

    scores.entry(String::from("Yellow")).or_insert(50);
    scores.entry(String::from("Blue")).or_insert(50); // Blue 已存在，不覆盖

    let mut v: Vec<_> = scores.iter().collect();
    v.sort();
    println!("{v:?}"); // [("Blue", 10), ("Yellow", 50)]
}
```

#### 基于旧值更新

经典的"数单词"：`or_insert` 返回 `&mut V`，直接解引用修改。

```rust
use std::collections::HashMap;

fn main() {
    let text = "hello world wonderful world";

    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0); // count: &mut i32
        *count += 1; // 必须先 * 解引用
    }

    let mut v: Vec<_> = map.into_iter().collect();
    v.sort();
    println!("{v:?}"); // [("hello", 1), ("wonderful", 1), ("world", 2)]
}
```

`count` 这个可变引用在 `for` 循环体结束时离开作用域，所以下一轮循环再借用 `map` 不冲突。

### 8.3.5 哈希函数与遍历顺序（Hashing Functions）

`HashMap` 默认使用 **SipHash-1-3** 作为哈希函数，并给每个 `HashMap` 一个**随机种子**（`RandomState`）。设计目标是抵御 **HashDoS** 攻击：如果哈希函数是公开且固定的，攻击者可以构造大量哈希冲突的键（比如精心设计的 HTTP 参数名），让你的服务器的 map 退化成 O(n) 的链表，耗尽 CPU。随机种子让这件事无法预先计算。

代价：SipHash 比 FNV / FxHash 这些简单哈希慢一些；遍历顺序**每个 map 都不一样、每次运行也不一样**。

`c08_hashmap_basics` 步骤 5 构造了两个**内容完全相同**的 map：

```text
map a 的键顺序: [5, 2, 4, 1, 3]
map b 的键顺序: [1, 2, 3, 4, 5]  (与 a 可能不同;每次运行也不同)
a == b ? true(相等性与顺序无关)
```

> ⚠️ 坑：**永远不要依赖 HashMap 的遍历顺序**。需要确定顺序时：
> - 先收集再排序：`let mut v: Vec<_> = map.iter().collect(); v.sort();`
> - 或者直接用 `BTreeMap`（按键有序，见 8.4）
> - 测试里断言 map 内容时，用 `assert_eq!(map1, map2)`（`HashMap` 的 `==` 与顺序无关），而不是比较遍历结果。

换哈希函数是可能的：`HashMap<K, V, S>` 的第三个类型参数 `S: BuildHasher`。

```rust
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// FNV-1a：极简的非加密哈希，速度快但不抗 HashDoS。仅演示"可替换"
#[derive(Default)]
struct Fnv(u64);

impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        if self.0 == 0 {
            self.0 = 0xcbf29ce484222325;
        }
        for b in bytes {
            self.0 ^= u64::from(*b);
            self.0 = self.0.wrapping_mul(0x100000001b3);
        }
    }
}

type FnvMap<K, V> = HashMap<K, V, BuildHasherDefault<Fnv>>;

fn main() {
    let mut m: FnvMap<&str, i32> = FnvMap::default(); // 注意：用 default()，不能用 new()
    m.insert("one", 1);
    m.insert("two", 2);
    println!("{}", m["one"]);
}
```

（`new()` 只为默认的 `RandomState` 定义，所以自定义 hasher 要用 `default()` 或 `with_hasher(...)`。）

> 🛠️ 社区实践：
> - **`rustc-hash`**（`FxHashMap`）：rustc 编译器自己用的，极快，适合键是整数 / 短字符串且**输入可信**的场景（编译器、游戏、算法题）。
> - **`ahash`**：快且带随机种子，`hashbrown` 默认就用它；
> - **`fnv`**：对短键速度不错。
> - 凡是键来自**不可信输入**（HTTP 请求、用户上传），留在默认的 SipHash。
> - 要**有序**的 map：`BTreeMap`；要**保持插入顺序**的 map：**`indexmap`** crate（`IndexMap`，非常常用，`serde_json` 的 `preserve_order` feature 就是靠它）。

### 8.3.6 HashMap 方法大全（超出官方书的部分）

```rust
use std::collections::HashMap;

fn main() {
    let mut m: HashMap<&str, i32> = HashMap::from([("a", 1), ("b", 2), ("c", 3), ("d", 4)]);

    println!("{:?}", m.remove("a")); // Some(1)
    println!("{:?}", m.remove("zzz")); // None
    println!("{:?}", m.remove_entry("b")); // Some(("b", 2)) —— 连键一起拿回来

    m.retain(|_, v| *v > 3); // 保留满足条件的键值对；注意 v 是 &mut V
    println!("{m:?}"); // {"d": 4}

    m.extend([("x", 10), ("y", 20)]); // 批量插入
    for v in m.values_mut() {
        *v *= 2; // 就地修改所有的值
    }
    let mut pairs: Vec<_> = m.iter().collect();
    pairs.sort();
    println!("{pairs:?}"); // [("d", 8), ("x", 20), ("y", 40)]

    let drained: Vec<_> = m.drain().collect(); // 清空并交出所有键值对
    println!("{} {}", drained.len(), m.is_empty()); // 3 true
}
```

| 方法 | 作用 |
|---|---|
| `insert(k, v)` | 插入/覆盖，返回 `Option<V>`（旧值） |
| `get(&k)` / `get_mut(&k)` | 取值引用 |
| `get_or_insert_with` | **不存在于 `HashMap`**——这是 `Option` 的方法。`HashMap` 的对应物是 `entry(k).or_insert_with(\|\| ...)` |
| `contains_key(&k)` | 是否存在 |
| `remove(&k)` / `remove_entry(&k)` | 删除并返回 |
| `entry(k)` | 取得"槽位"，配合 `or_insert*` / `and_modify` |
| `retain(f)` | 原地过滤 |
| `keys()` / `values()` / `values_mut()` / `iter()` / `iter_mut()` | 遍历 |
| `into_keys()` / `into_values()` / `into_iter()` | 消耗 map |
| `drain()` | 清空并交出内容 |
| `extend(iter)` | 批量插入 |
| `len()` / `is_empty()` / `clear()` | 基本信息 |
| `reserve(n)` / `shrink_to_fit()` | 容量管理 |

---

### 8.3.7 entry API 的常用套路

> 配套演示：`cargo run -p lab --bin c08_hashmap_entry`

**为什么用 `entry`，而不是 `if !map.contains_key(..) { map.insert(..) }`？**

- 只做**一次**哈希查找（`contains_key` + `insert` 要两次，再加 `get` 就三次）；
- 绕开借用冲突（先 `get` 拿到引用，再 `insert`，会因为引用还活着而被拒绝）。

```rust
use std::collections::HashMap;

fn main() {
    let mut map: HashMap<&str, i32> = HashMap::new();

    // 不推荐：两次哈希查找
    if !map.contains_key("k") {
        map.insert("k", 1);
    }
    // 推荐：一次
    map.entry("k").or_insert(1);
    println!("{map:?}");
}
```

`Entry` 上最常用的几个方法：

| 方法 | 含义 |
|---|---|
| `or_insert(v)` | 不存在就插入 `v`；返回 `&mut V` |
| `or_insert_with(f)` | 不存在才调用 `f()` 生成值（构造成本高时用） |
| `or_default()` | 不存在就插入 `V::default()`（`0` / `""` / `vec![]` / 空 map） |
| `and_modify(f)` | **存在**时执行 `f(&mut v)`；通常后面接 `.or_insert(..)` |
| `Entry::Occupied(e)` / `Entry::Vacant(e)` | 显式 match 两种情况 |

**套路 1：计数**

```rust
use std::collections::HashMap;

fn main() {
    let mut freq: HashMap<char, usize> = HashMap::new();
    for c in "mississippi".chars() {
        *freq.entry(c).or_default() += 1; // 缺失时插入 usize::default() == 0，再 +1
    }
    let mut pairs: Vec<_> = freq.into_iter().collect();
    // 次数降序，次数相同按字符升序，让输出稳定
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    println!("{pairs:?}"); // [('i', 4), ('s', 4), ('p', 2), ('m', 1)]
}
```

**套路 2：分组（group by）**

```rust
use std::collections::{BTreeMap, HashMap};

fn main() {
    let words = ["apple", "avocado", "banana", "blueberry", "cherry", "apricot"];

    let mut groups: HashMap<char, Vec<&str>> = HashMap::new();
    for w in words {
        groups.entry(w.chars().next().unwrap()).or_default().push(w);
    }
    println!("{:?}", groups[&'a']); // ["apple", "avocado", "apricot"]

    // 想分组后有序，直接用 BTreeMap
    let mut by_len: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
    for w in words {
        by_len.entry(w.len()).or_default().push(w);
    }
    println!("{by_len:?}");
    // {5: ["apple"], 6: ["banana", "cherry"], 7: ["avocado", "apricot"], 9: ["blueberry"]}
}
```

**套路 3：嵌套 map**

```rust
use std::collections::BTreeMap;

fn main() {
    let records = [("一班", "Ann", 90), ("一班", "Bob", 80), ("二班", "Cid", 70), ("一班", "Ann", 95)];
    let mut school: BTreeMap<&str, BTreeMap<&str, i32>> = BTreeMap::new();
    for (class, name, score) in records {
        school.entry(class).or_default().insert(name, score);
    }
    println!("{school:?}"); // {"一班": {"Ann": 95, "Bob": 80}, "二班": {"Cid": 70}}

    let ann = school.get("一班").and_then(|c| c.get("Ann"));
    println!("{ann:?}"); // Some(95)
}
```

**套路 4：`and_modify` + `or_insert`**

```rust
use std::collections::HashMap;

fn main() {
    let mut hits: HashMap<&str, u32> = HashMap::new();
    for page in ["home", "about", "home", "home"] {
        hits.entry(page).and_modify(|n| *n += 1).or_insert(1);
    }
    println!("{}", hits["home"]); // 3
}
```

**套路 5：`or_insert_with` 懒构造**

```rust
use std::collections::HashMap;

fn main() {
    let mut cache: HashMap<u32, String> = HashMap::new();
    let v = cache.entry(7).or_insert_with(|| {
        println!("(闭包执行了：只有缺失时才会走到这里)");
        "seven".to_string()
    });
    v.push('!');
    cache.entry(7).or_insert_with(|| unreachable!("已存在，不会调用"));
    println!("{cache:?}"); // {7: "seven!"}
}
```

> ⚠️ 坑：`or_insert(Vec::with_capacity(1000))` 的参数**每次都会构造**，即使键已存在。构造成本高请用 `or_insert_with(|| ...)`；对 `Default` 类型直接 `or_default()`。

**套路 6：显式 match `Occupied` / `Vacant`**——存在与不存在要走不同的逻辑时：

```rust
use std::collections::hash_map::Entry;
use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<String, u32> = HashMap::new();
    stock.insert("apple".to_string(), 3);

    for (name, qty) in [("apple", 2), ("pear", 5), ("apple", 10)] {
        match stock.entry(name.to_string()) {
            Entry::Occupied(mut e) => {
                let total = *e.get() + qty;
                if total > 10 {
                    let removed = e.remove(); // 超量下架
                    println!("{name}: 总量 {total} 超过 10，下架（原有 {removed}）");
                } else {
                    *e.get_mut() = total;
                    println!("{name}: 累加后 {total}");
                }
            }
            Entry::Vacant(e) => {
                println!("{name}: 新品，key={:?}", e.key());
                e.insert(qty);
            }
        }
    }
}
```

输出：

```text
apple: 累加后 5
pear: 新品，key="pear"
apple: 总量 15 超过 10，下架（原有 5）
```

**套路 7：记忆化**。递归函数里注意借用：不能在持有 `entry` 的同时递归调用（它们都要借用 map），所以"先查、后算、再插"：

```rust
use std::collections::HashMap;

fn fib(n: u64, memo: &mut HashMap<u64, u64>) -> u64 {
    if n <= 1 {
        return n;
    }
    if let Some(&v) = memo.get(&n) {
        return v;
    }
    let r = fib(n - 1, memo) + fib(n - 2, memo);
    memo.insert(n, r);
    r
}

fn main() {
    let mut memo = HashMap::new();
    println!("{}", fib(80, &mut memo)); // 23416728348467685
}
```

**套路 8：倒排索引**（单词 → 出现的行号集合）：`BTreeMap<&str, HashSet<usize>>` + `entry().or_default().insert(..)`，见 `c08_hashmap_entry` 步骤 6。

> 🛠️ 社区实践：对"分组 / 计数"这类需求，`itertools` 提供 `counts()`、`into_group_map()`、`sorted_by_key` 等现成方法，一行搞定（见 [x03-community-crates.md](x03-community-crates.md)）。

### 8.3.8 自定义类型做键：`Hash` + `Eq` 的契约

> 配套演示：`cargo run -p lab --bin c08_hashmap_custom_key`

`HashMap` / `HashSet` 的键要实现 `Eq + Hash`。大多数时候直接派生：

```rust
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let mut visited: HashSet<Point> = HashSet::new();
    visited.insert(Point { x: 0, y: 0 });
    visited.insert(Point { x: 1, y: 0 });
    let dup = visited.insert(Point { x: 0, y: 0 }); // 已存在，返回 false
    println!("{dup} {}", visited.len()); // false 2

    // 元组也能当键（只要每个元素都 Hash + Eq）
    let mut grid: HashMap<(i32, i32), char> = HashMap::new();
    grid.insert((0, 0), '#');
    println!("{:?}", grid[&(0, 0)]); // '#'
}
```

**契约**：如果 `a == b`，那么 `hash(a) == hash(b)`。手写 `Hash` 时必须遵守——凡是 `eq` 忽略的信息，`hash` 也必须忽略。违反契约不会导致内存不安全，但 map 会"丢"数据（找不到明明存在的键）：

```rust
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

#[derive(Debug)]
struct CaseInsensitive(String);

impl PartialEq for CaseInsensitive {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}
impl Eq for CaseInsensitive {}

impl Hash for CaseInsensitive {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // Eq 忽略大小写，所以 Hash 必须先归一化
        for b in self.0.bytes() {
            state.write_u8(b.to_ascii_lowercase());
        }
    }
}

fn main() {
    let mut m: HashMap<CaseInsensitive, i32> = HashMap::new();
    m.insert(CaseInsensitive("Rust".into()), 1);
    let old = m.insert(CaseInsensitive("rUST".into()), 2); // 视为同一个键
    println!("{old:?} {}", m.len()); // Some(1) 1
}
```

demo 步骤 3 故意写了一个**违反契约**的版本（`eq` 忽略大小写，`hash` 不忽略），实测输出：

```text
map 长度 = 2(正常应为 1)
get("RUST") = None(正常应为 Some)
```

**浮点数不能做键**：`f64` 没有实现 `Eq` / `Hash`（`NaN != NaN`）。

```rust,compile_fail,E0599
use std::collections::HashMap;

fn main() {
    let mut m: HashMap<f64, i32> = HashMap::new();
    m.insert(1.0, 1);
}
```

```text
error[E0599]: the method `insert` exists for struct `HashMap<f64, i32>`, but its trait bounds were not satisfied
  = note: the following trait bounds were not satisfied:
          `f64: Eq`
          `f64: Hash`
```

派生也会连带失败：

```rust,compile_fail,E0277
use std::hash::Hash;

#[derive(Hash, PartialEq, Eq)]
struct P {
    x: f64,
}
```

```text
error[E0277]: the trait bound `f64: Hash` is not satisfied
```

解决办法：用整数表示（如把价格存成"分"）、包装类型用 `to_bits()`（demo 里的 `F64Key`）、或者社区的 **`ordered-float`**（`OrderedFloat<f64>` / `NotNan<f64>`）。

只缺 `Eq`（忘了写）：

```rust,compile_fail,E0277
use std::collections::HashSet;

#[derive(Hash, PartialEq)]
struct P {
    x: i32,
}

fn main() {
    let mut s = HashSet::new();
    s.insert(P { x: 1 });
}
```

```text
error[E0277]: the trait bound `P: Eq` is not satisfied
help: consider annotating `P` with `#[derive(Eq)]`
```

#### 借用形式查找：`Borrow<Q>`

`HashMap<String, V>::get` 的参数是 `&Q`，其中 `String: Borrow<Q>`。所以可以直接传 `&str` 去查，不必构造一个临时 `String`：

```rust
use std::collections::HashMap;

fn main() {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("key".to_string(), 1);
    println!("{:?}", m.get("key")); // Some(1) —— 没有分配临时 String

    let mut p: HashMap<Vec<u8>, i32> = HashMap::new();
    p.insert(vec![1, 2, 3], 9);
    println!("{:?}", p.get(&[1u8, 2, 3][..])); // Some(9) —— Vec<u8> 键用 &[u8] 查
}
```

同一个机制：`PathBuf` 键用 `&Path` 查，`Box<str>` 键用 `&str` 查。前提：`Q` 的 `Hash` / `Eq` 行为必须和原键一致（标准库的实现保证了这一点）。

### 8.3.9 小结

`HashMap` 要点：

1. 键值所有权被 move 进去，要保留就 `clone()`；
2. 遍历顺序是随机的，需要顺序就排序或换 `BTreeMap` / `IndexMap`；
3. 更新用 `entry` API，别用"先查再插"；
4. 自定义键派生 `Hash + Eq`，手写时守住契约；
5. 默认 SipHash 抗 HashDoS，对可信输入可换 `FxHash` / `ahash` 提速。

---

## 8.4 标准库里的其他集合

> 配套演示：`cargo run -p lab --bin c08_other_collections`

标准库 `std::collections` 里一共四类共 8 个集合（官方文档的分类）：

- **序列**：`Vec`、`VecDeque`、`LinkedList`
- **映射**：`HashMap`、`BTreeMap`
- **集合**：`HashSet`、`BTreeSet`
- **杂项**：`BinaryHeap`

前面已经讲了 `Vec` 和 `HashMap`。下面逐个讲其余的。

### 8.4.1 VecDeque：双端队列

**`VecDeque<T>`**（读作 "deck"）是用**环形缓冲区**实现的队列，两端 `push` / `pop` 都是 O(1)。当"先进先出"（FIFO）队列用时，比 `Vec::remove(0)`（O(n)）快得多。

```rust
use std::collections::VecDeque;

fn main() {
    let mut q: VecDeque<i32> = VecDeque::new();
    q.push_back(1);
    q.push_back(2);
    q.push_front(0);
    println!("{q:?}"); // [0, 1, 2]
    println!("{:?} {:?}", q.pop_front(), q.pop_back()); // Some(0) Some(2)

    // 当 FIFO 队列用 —— BFS 的标准写法：边处理边入队
    let mut queue = VecDeque::from([1, 2, 3]);
    while let Some(x) = queue.pop_front() {
        if x < 3 {
            queue.push_back(x + 10);
        }
        print!("处理 {x}  ");
    }
    println!(); // 处理 1  处理 2  处理 3  处理 11  处理 12

    // 支持下标，但内存是"两段"，所以不能直接当 &[T] 用
    let mut d: VecDeque<i32> = (1..=5).collect();
    d.rotate_left(2);
    println!("{d:?} d[0]={}", d[0]); // [3, 4, 5, 1, 2] d[0]=3
    d.make_contiguous().sort(); // 想要切片：先 make_contiguous
    println!("{d:?}"); // [1, 2, 3, 4, 5]

    // 固定大小的"最近 N 条"窗口
    let mut recent: VecDeque<&str> = VecDeque::with_capacity(3);
    for line in ["l1", "l2", "l3", "l4", "l5"] {
        if recent.len() == 3 {
            recent.pop_front();
        }
        recent.push_back(line);
    }
    println!("{recent:?}"); // ["l3", "l4", "l5"]
}
```

> 💡 小知识：`Vec` 与 `VecDeque` 可以零拷贝互转：`VecDeque::from(vec)`，`Vec::from(deque)`（后者可能需要重排）。

### 8.4.2 BinaryHeap：优先队列

**`BinaryHeap<T>`** 是**大顶堆**：`pop()` 永远给你当前最大的元素。`push` / `pop` 是 O(log n)，`peek` 是 O(1)。元素需要 `Ord`。

```rust
use std::collections::BinaryHeap;
use std::cmp::Reverse;

fn main() {
    let mut heap = BinaryHeap::from([3, 1, 4, 1, 5, 9, 2, 6]);
    println!("{:?}", heap.peek()); // Some(9)
    while let Some(x) = heap.pop() {
        print!("{x} ");
    }
    println!(); // 9 6 5 4 3 2 1 1

    // 小顶堆：用 Reverse 包一层，颠倒比较
    let mut min_heap = BinaryHeap::new();
    for x in [3, 1, 4, 1, 5] {
        min_heap.push(Reverse(x));
    }
    let Reverse(smallest) = min_heap.pop().unwrap();
    println!("{smallest}"); // 1

    // into_sorted_vec：升序的 Vec
    println!("{:?}", BinaryHeap::from([5, 2, 8, 1]).into_sorted_vec()); // [1, 2, 5, 8]

    // 元组按字典序比较：(优先级, 名字)
    let mut h2 = BinaryHeap::new();
    h2.push((2, "写文档"));
    h2.push((5, "修 bug"));
    h2.push((1, "喝水"));
    println!("{:?}", h2.pop()); // Some((5, "修 bug"))
}
```

**top-k**（只要最大的 k 个，不用全排序）：维护一个大小为 k 的**小顶堆**：

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    let data = [7, 2, 9, 4, 6, 1, 8];
    let k = 3;
    let mut top: BinaryHeap<Reverse<i32>> = BinaryHeap::new();
    for x in data {
        top.push(Reverse(x));
        if top.len() > k {
            top.pop(); // 弹出当前最小的
        }
    }
    let mut res: Vec<i32> = top.into_iter().map(|Reverse(x)| x).collect();
    res.sort_unstable_by(|a, b| b.cmp(a));
    println!("{res:?}"); // [9, 8, 7]
}
```

**自定义优先级**：给结构体实现 `Ord`（并让 `PartialOrd` 转调它）：

```rust
use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Debug, PartialEq, Eq)]
struct Task {
    priority: u32,
    name: &'static str,
}

impl Ord for Task {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority
            .cmp(&other.priority)
            .then_with(|| other.name.cmp(self.name)) // 优先级相同时，名字小的先出
    }
}
impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other)) // 约定：PartialOrd 直接转调 Ord，保持一致
    }
}

fn main() {
    let mut heap = BinaryHeap::new();
    heap.push(Task { priority: 1, name: "C 低" });
    heap.push(Task { priority: 3, name: "A 高" });
    heap.push(Task { priority: 3, name: "B 高" });
    heap.push(Task { priority: 2, name: "D 中" });
    while let Some(t) = heap.pop() {
        println!("执行 [{}] {}", t.priority, t.name);
    }
}
```

```text
执行 [3] A 高
执行 [3] B 高
执行 [2] D 中
执行 [1] C 低
```

> 🛠️ 社区实践：Dijkstra 最短路径等算法用 `BinaryHeap<Reverse<(cost, node)>>`。`f64` 做优先级时，用 `ordered-float` 包一下（`f64` 不是 `Ord`，直接 `push` 会得到 **E0277**）。

### 8.4.3 LinkedList：标准库有，但几乎不用

```rust
use std::collections::LinkedList;

fn main() {
    let mut l: LinkedList<i32> = LinkedList::new();
    l.push_back(2);
    l.push_back(3);
    l.push_front(1);
    let mut other = LinkedList::from([10, 20]);
    l.append(&mut other); // O(1) 拼接 —— 它唯一真正的优势
    println!("{l:?}"); // [1, 2, 3, 10, 20]
}
```

为什么几乎没人用？

- 每个节点单独一次堆分配，分配成本高；
- 节点散落在内存各处，**缓存极不友好**，遍历比 `Vec` 慢一个数量级；
- 不支持下标访问；稳定版里没有"在迭代中间 O(1) 插入"的 API（`Cursor` 仍不稳定）；
- 需要两端高效 → `VecDeque`；需要中间插入频繁 → 先想想能不能换数据结构（`Vec` + 批量操作、`BTreeMap`、`slotmap` 等）。

标准库文档自己的话大意：*几乎总是用 `Vec` 或 `VecDeque` 更好。*

> 🧠 对比：Rust 里写链表是出了名的难（所有权 + 双向引用），有一本专门的免费书叫 **"Learn Rust With Entirely Too Many Linked Lists"**，值得读，但读它是为了学所有权，不是为了真的用链表。

### 8.4.4 HashSet 与集合运算

**`HashSet<T>`** 是只有键没有值的 `HashMap`：存"不重复的元素"。`insert` 返回 `bool`（是新元素吗）。

```rust
use std::collections::HashSet;

fn main() {
    let a: HashSet<i32> = [1, 2, 3, 4].into_iter().collect();
    let b: HashSet<i32> = HashSet::from([3, 4, 5, 6]);

    // 方法形式返回惰性迭代器（元素是引用）
    let mut u: Vec<_> = a.union(&b).copied().collect();
    u.sort();
    println!("并集 {u:?}"); // [1, 2, 3, 4, 5, 6]

    let mut i: Vec<_> = a.intersection(&b).copied().collect();
    i.sort();
    println!("交集 {i:?}"); // [3, 4]

    let mut d: Vec<_> = a.difference(&b).copied().collect();
    d.sort();
    println!("差集 a-b {d:?}"); // [1, 2]

    let mut s: Vec<_> = a.symmetric_difference(&b).copied().collect();
    s.sort();
    println!("对称差 {s:?}"); // [1, 2, 5, 6]

    // 运算符形式（返回新 HashSet，元素会 clone）
    let u2 = &a | &b;
    let i2 = &a & &b;
    println!("{} {}", u2.len(), i2.len()); // 6 2

    println!("{}", HashSet::from([3]).is_subset(&a)); // true
    println!("{}", a.is_disjoint(&HashSet::from([9]))); // true（没有交集）

    let mut set = HashSet::new();
    println!("{} {}", set.insert("x"), set.insert("x")); // true false
    println!("{} {}", set.contains("x"), set.remove("x")); // true true
}
```

| 运算 | 方法 | 运算符 |
|---|---|---|
| 并集 A ∪ B | `a.union(&b)` | `&a \| &b` |
| 交集 A ∩ B | `a.intersection(&b)` | `&a & &b` |
| 差集 A − B | `a.difference(&b)` | `&a - &b` |
| 对称差 A △ B | `a.symmetric_difference(&b)` | `&a ^ &b` |
| 子集 / 超集 / 不相交 | `is_subset` / `is_superset` / `is_disjoint` | — |

**保序去重**（`dedup` 只管相邻，这个管全局且保持首次出现的顺序）：

```rust
use std::collections::HashSet;

fn main() {
    let dup = vec![3, 1, 3, 2, 1];
    let mut seen = HashSet::new();
    let ordered_uniq: Vec<_> = dup.iter().filter(|x| seen.insert(**x)).collect();
    println!("{ordered_uniq:?}"); // [3, 1, 2]
}
```

> 💡 小知识：`HashSet` 的 `insert` 返回 `bool` 这一点，让"判重 + 记录"可以一步完成（上面的 `filter(|x| seen.insert(..))`）；`HashMap::insert` 则返回 `Option<V>`。

### 8.4.5 BTreeSet / BTreeMap：有序集合与区间查询

**`BTreeMap` / `BTreeSet`** 基于 B 树，键始终**有序**（要求 `K: Ord`，而不是 `Hash`）。操作是 O(log n)，但遍历按键升序，并且支持**区间查询**、最小/最大值、拆分。

```rust
use std::collections::BTreeSet;

fn main() {
    let s: BTreeSet<i32> = [5, 1, 9, 3, 7].into_iter().collect();
    println!("{s:?}"); // {1, 3, 5, 7, 9} —— 自动有序
    println!("{:?} {:?}", s.first(), s.last()); // Some(1) Some(9)
    println!("{:?}", s.range(3..8).collect::<Vec<_>>()); // [3, 5, 7]
    println!("{:?}", s.range(..=5).next_back()); // Some(5) —— <=5 的最大值
    println!("{:?}", s.range(6..).next()); // Some(7) —— >=6 的最小值
}
```

```rust
use std::collections::BTreeMap;
use std::ops::Bound::{Excluded, Unbounded};

fn main() {
    let mut m = BTreeMap::new();
    for (k, v) in [(5, "e"), (1, "a"), (3, "c"), (9, "i"), (7, "g"), (11, "k")] {
        m.insert(k, v);
    }
    println!("{m:?}"); // {1: "a", 3: "c", 5: "e", 7: "g", 9: "i", 11: "k"}

    println!("{:?}", m.range(3..9).collect::<Vec<_>>()); // [(3, "c"), (5, "e"), (7, "g")]
    println!("{:?}", m.range(..=8).next_back()); // Some((7, "g")) —— 最大的 <= 8 的键
    println!("{:?}", m.range(8..).next()); // Some((9, "i")) —— 最小的 >= 8 的键
    println!("{:?}", m.first_key_value()); // Some((1, "a"))
    println!("{:?}", m.pop_last()); // Some((11, "k"))

    let upper = m.split_off(&5); // >= 5 的部分被拆出去
    println!("{m:?} {upper:?}"); // {1: "a", 3: "c"} {5: "e", 7: "g", 9: "i"}

    // range_mut：区间内就地修改
    let mut scores: BTreeMap<u32, u32> = (1..=5).map(|i| (i, i * 10)).collect();
    for (_, v) in scores.range_mut(2..=3) {
        *v += 1;
    }
    println!("{scores:?}"); // {1: 10, 2: 21, 3: 31, 4: 40, 5: 50}

    // 开闭区间用 Bound 精确表达
    let after_3 = scores.range((Excluded(3), Unbounded)).next();
    println!("{after_3:?}"); // Some((4, 40))
}
```

`range(a..b)` 里 `a > b` 会 panic：`range start is greater than range end in BTreeMap`。

典型用途：时间线 / 日志按时间戳查找、价格档位（订单簿）、"找到不小于 x 的最小键"、需要**确定遍历顺序**的 map（比如要稳定输出、要稳定序列化）。

> 🛠️ 社区实践：对需要**确定输出**的场景（快照测试、配置序列化），把 `HashMap` 换成 `BTreeMap` 是最简单的修复。`BTreeMap<K, V>` 也比 `HashMap` 更省内存（没有负载因子的空洞），数据量小时（< 几百）通常和 `HashMap` 一样快甚至更快。

---

## 8.5 该选哪个集合？

| 需求 | 选择 | 理由 |
|---|---|---|
| 一列东西，大部分时候在末尾增删，按下标访问 | **`Vec<T>`** | 默认选择，连续内存，缓存最友好 |
| 队列（先进先出）/ 两端增删 / 滑动窗口 | **`VecDeque<T>`** | 两端 O(1) |
| 每次取"当前最大/最小" | **`BinaryHeap<T>`** | `push`/`pop` O(log n) |
| 按键快速查找，不关心顺序 | **`HashMap<K, V>`** | 平均 O(1) |
| 按键查找，且要**有序遍历** / 区间 / 最小最大 | **`BTreeMap<K, V>`** | O(log n)，有序 |
| 按键查找，且要**保持插入顺序** | `indexmap::IndexMap` | 社区 crate |
| 去重 / 判断"在不在" | **`HashSet<T>`** | 平均 O(1) |
| 去重且要有序 / 区间 | **`BTreeSet<T>`** | O(log n) |
| 固定大小，编译期已知 | `[T; N]`（数组） | 栈上，零分配 |
| 常量字符串集合（编译期） | `phf` crate / `match` | 编译期完美哈希 |
| 大量小对象，需要稳定句柄 | `slotmap` / `generational-arena` | 社区 crate |
| 链表 | **几乎不选** | 见 8.4.3 |

各操作的时间复杂度（`n` = 元素个数）：

| 集合 | 查找 | 插入 | 删除 | 头部/尾部 | 有序遍历 | 备注 |
|---|---|---|---|---|---|---|
| `Vec` | O(n)；按下标 O(1) | 末尾 O(1)*；中间 O(n) | 末尾 O(1)；中间 O(n) | 尾 O(1)，头 O(n) | 不适用 | `*` 摊销 |
| `VecDeque` | O(n)；按下标 O(1) | 两端 O(1)*；中间 O(n) | 两端 O(1)；中间 O(n) | 两端 O(1) | 不适用 | 环形缓冲 |
| `LinkedList` | O(n) | 两端 O(1)；已有游标处 O(1) | 同左 | 两端 O(1) | 不适用 | 缓存不友好 |
| `HashMap` / `HashSet` | O(1)* | O(1)* | O(1)* | — | 无序（随机） | `*` 平均，哈希碰撞退化 |
| `BTreeMap` / `BTreeSet` | O(log n) | O(log n) | O(log n) | 最小/最大 O(log n) | **有序** | 支持 `range` |
| `BinaryHeap` | O(n) | O(log n)* | `pop` 最大 O(log n) | `peek` 最大 O(1) | 无序（`into_sorted_vec` O(n log n)） | `*` push 平均 O(1) |

`c08_other_collections` 步骤 8 对"1 万个整数里查 1 万次"做了粗略对比（debug 构建，数字每台机器不同）：

```text
Vec::contains(线性)      : 1.14886225s
Vec::binary_search       : 1.760667ms
HashSet::contains        : 1.778916ms
BTreeSet::contains       : 3.272417ms
```

线性查找慢了三个数量级。用 `--release` 跑差距会缩小，但量级关系不变。

> 💡 小知识：小数据量（几十个以内）时，线性扫描的 `Vec` 往往**比 `HashMap` 更快**——哈希计算和间接寻址本身有开销。别因为"理论复杂度"过度设计，先 `Vec`，测出瓶颈再换。
>
> 🧠 对比：Swift 的 `Set` / `Dictionary` 无序（同 Rust 的 Hash 系列），没有内建的有序 map（`SortedDictionary` 在 swift-collections 包里）；Java 的 `TreeMap` ≈ `BTreeMap`，`LinkedHashMap` ≈ `IndexMap`，`ArrayDeque` ≈ `VecDeque`，`PriorityQueue` ≈ `BinaryHeap`（注意 Java 默认是小顶堆，Rust 默认大顶堆）。

---

## 速查表

| 想做什么 | 写法 / 关键字 | 见哪一节 |
|---|---|---|
| 创建空 Vec / 带初值 / 重复值 | `Vec::new()` / `vec![1,2,3]` / `vec![0; n]` | 8.1.1 |
| 预留容量 | `Vec::with_capacity(n)` / `reserve(n)` | 8.1.8 |
| 追加 / 弹出末尾 | `push` / `pop` | 8.1.2 |
| 按下标取（越界 panic / 返回 Option） | `v[i]` / `v.get(i)` | 8.1.3 |
| 遍历（只读 / 可改 / 消耗） | `for x in &v` / `&mut v` / `v` | 8.1.4 |
| 一个 Vec 装多种类型 | 枚举 / `Vec<Box<dyn Trait>>` | 8.1.5 |
| 中间插入 / 删除 | `insert` / `remove` / `swap_remove` | 8.1.8 |
| 按条件过滤（原地） | `retain` / `extract_if` | 8.1.8 |
| 删一段 / 替换一段 | `drain(a..b)` / `splice(a..b, new)` | 8.1.8 |
| 去重 | `sort(); dedup()` / `HashSet` | 8.1.8、8.4.4 |
| 合并 | `extend` / `append` / `concat` / `join` | 8.1.8 |
| 排序 | `sort` / `sort_by(_key)` / `sort_unstable` | 8.1.9 |
| 浮点排序 | `sort_by(\|a, b\| a.total_cmp(b))` | 8.1.9 |
| 二分查找 | `binary_search` / `partition_point` | 8.1.9 |
| 滑动窗口 / 分块 | `windows(n)` / `chunks(n)` | 8.1.9 |
| 切片模式匹配 | `[first, .., last]` / `[h, t @ ..]` | 8.1.9 |
| 创建 String | `String::from` / `to_string()` / `.into()` | 8.2.2 |
| 追加 / 拼接 | `push_str` / `push` / `+` / `format!` | 8.2.3 |
| 字符数 vs 字节数 | `s.chars().count()` vs `s.len()` | 8.2.4 |
| 安全切片 | `s.get(a..b)` / `char_indices()` | 8.2.5 |
| 遍历 | `chars()` / `bytes()` / `char_indices()` / `lines()` | 8.2.6 |
| 分隔 / 分词 | `split` / `split_once` / `split_whitespace` / `lines` | 8.2.8 |
| 去空白 / 去前缀 | `trim` / `strip_prefix` | 8.2.8 |
| 解析成数字 | `s.parse::<i32>()` | 8.2.8 |
| 字节 ↔ 字符串 | `String::from_utf8` / `from_utf8_lossy` / `as_bytes` | 8.2.7 |
| 不转义的字符串 | `r#"..."#` | 8.2.9 |
| "能借就借，必须改才克隆" | `Cow<str>` | 8.2.10 |
| 创建 HashMap | `HashMap::new()` / `HashMap::from([...])` / `collect()` | 8.3.1 |
| 取值 | `get` / `get_mut` / `map[&k]` | 8.3.2 |
| 插入或更新 | `insert` / `entry().or_insert()` | 8.3.4 |
| 计数 / 分组 | `*entry(k).or_default() += 1` / `.or_default().push(v)` | 8.3.7 |
| 删除 | `remove` / `remove_entry` / `retain` | 8.3.6 |
| 要有序遍历 | `BTreeMap` / 先收集再排序 | 8.3.5、8.4.5 |
| 自定义类型做键 | `#[derive(Hash, PartialEq, Eq)]` | 8.3.8 |
| 队列 | `VecDeque::{push_back, pop_front}` | 8.4.1 |
| 优先队列 / 小顶堆 | `BinaryHeap` / `Reverse` | 8.4.2 |
| 集合运算 | `union` / `intersection` / `difference` | 8.4.4 |
| 区间查询 | `BTreeMap::range` | 8.4.5 |
| 该选哪个集合 | 决策表 | 8.5 |

## 常见编译错误

以下消息都是在本机（rustc 1.97.1）上实际观察到的。

| 错误码 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| **E0502** | 持有不可变引用时又可变借用 | `let first = &v[0]; v.push(6); use(first);` | 先拷贝值，或缩短引用的存活范围；遍历中不要改 Vec |
| **E0499** | 同时两次可变借用同一个 Vec | `let a = &mut grid[0]; let b = &mut grid[1];` | `split_at_mut` / `swap` / 分两步 |
| **E0596** | 没声明 `mut` 就修改 | `let v = Vec::new(); v.push(1);` | `let mut v` |
| **E0308** | 类型不匹配 | `vec![1, "two"]`；`s1 + s2`（右边应为 `&str`）；`let s: String = "x";` | 统一类型 / 用枚举；`s1 + &s2`；`.to_string()` |
| **E0382** | 值已被 move | `let s3 = s1 + &s2; println!("{s1}")`；`for x in v {}` 后再用 `v` | `clone()`、借用、改用 `format!` / `for x in &v` |
| **E0369** | `&str + &str` | `"a" + "b"` | `"a".to_string() + "b"` 或 `format!` |
| **E0277**（索引） | 字符串 / Vec 用错误类型索引 | `s[0]`（`str` cannot be indexed by `{integer}`）；`v[i]` 且 `i: i32` | `s.chars().nth(0)` / `&s[0..1]`；`v[i as usize]` |
| **E0277**（trait 约束） | 类型没实现需要的 trait | `vec![1.5].sort()`（`f64: Ord`）；`BinaryHeap<f64>`；缺 `Eq` 的 `HashSet` 元素；`#[derive(Hash)]` 含 `f64` 字段 | `sort_by(total_cmp)`；`ordered-float`；补派生 |
| **E0599** | 方法存在但约束不满足 | `HashMap<f64, i32>::insert` | 换键类型 |
| **E0597** | 借用比被借用者活得久 | 往 map 里放 `&short`，`short` 先 drop | 延长被借用者作用域，或存 `clone()` |
| **E0368** | `&mut T` 不能直接 `+=` | `for n in &mut v { n += 50 }` | `*n += 50` |
| **E0284** | 无法推断类型 | `"5".parse().unwrap()` | `let n: i32 = ...` 或 `parse::<i32>()` |
| **E0283** | 无法推断 `collect` 目标 | `.collect()` 没有类型标注 | `collect::<Vec<_>>()` |

运行时 panic（编译能过，运行出错）：

| 消息 | 触发 | 避免 |
|---|---|---|
| `index out of bounds: the len is 5 but the index is 100` | `v[100]` | `v.get(100)` |
| `range end index 10 out of range for slice of length 5` | `&v[3..10]` | `v.get(3..10)` |
| `removal index (is 10) should be < len (is 3)` | `v.remove(10)` | 先检查 `len` |
| `window size must be non-zero` | `v.windows(0)` | 确保 n > 0 |
| `end byte index 1 is not a char boundary; it is inside '你' (bytes 0..3 of string)` | `&"你好"[0..1]` | `get(..)` / `char_indices()` |
| `no entry found for key` | `map["missing"]` | `map.get("missing")` |
| `range start is greater than range end in BTreeMap` | `m.range(20..10)` | 保证 start <= end |

## 动手实验

按顺序跑下面的 demo，每个 demo 文件开头的「试着改改」有 3-4 个具体修改建议（包括"故意改坏，看编译器报什么"）。

1. `cargo run -p lab --bin c08_vec_basics`：步骤 3 里取消注释借用冲突那几行，看 **E0502**；改 `v[100]` 与 `v.get(100)` 观察差异。
2. `cargo run -p lab --bin c08_vec_methods`：把 `Vec::with_capacity(10)` 换成 `Vec::new()`，对比容量轨迹；自己写 `swap_remove` 与 `remove` 的性能对比（1 万个元素，反复删除第一个）。
3. `cargo run -p lab --bin c08_vec_slices`：给 `sort_by_key` 换不同的 key；把 `windows(3)` 改成 `windows(0)` 看 panic 消息。
4. `cargo run -p lab --bin c08_string_basics`：把 `s1 + &s2` 改成 `s1 + s2`，看 **E0308**。
5. `cargo run -p lab --bin c08_string_utf8`：把 `&hello[0..4]` 改成 `&hello[0..3]`，观察 panic 文案；加一个 emoji 家族 `"👨‍👩‍👧"` 数 `chars().count()`。
6. `cargo run -p lab --bin c08_string_methods`：对 `"ß".to_uppercase()` 和 `"İ".to_lowercase()` 的结果长度做 `len()`，看"大小写转换不是一对一"。
7. `cargo run -p lab --bin c08_cow_str`：对 `Cow` 调 `to_mut()` 前后，观察变体变化。
8. `cargo run -p lab --bin c08_hashmap_basics`（连跑 3 次）：看两个 map 的键顺序每次不同；把键换成 `f64` 看 **E0599**。
9. `cargo run -p lab --bin c08_hashmap_entry`：把按首字母分组改成按单词长度分组再排序输出。
10. `cargo run -p lab --bin c08_hashmap_custom_key`：删掉 `Hash` 里的 `to_ascii_lowercase()`，复现"相等的键找不到"。
11. `cargo run -p lab --bin c08_other_collections`：再加 `--release` 跑一遍，看 `Vec::contains` 的耗时变化。
12. 综合：`cargo run -p lab --bin p07_log_analyzer`，读它的 `stats.rs`，看 `BTreeMap` / `HashMap` / `entry` / `sort_by` 在真实任务里怎么配合。

## 自测题

1. `let first = &v[0]; v.push(6); println!("{first}");` 为什么编译不过？它在 C++ 里对应什么问题？

   <details><summary>答案</summary>

   `first` 是对 Vec 内部的不可变借用，`push` 需要可变借用，借用规则不允许同时存在。底层原因是 `push` 可能触发扩容、把元素搬到新内存，`first` 会变成悬垂引用。C++ 里叫"迭代器 / 引用失效"（iterator invalidation），Rust 在编译期杜绝了它。
   </details>

2. `v[100]` 和 `v.get(100)` 分别在越界时做什么？各自适合什么场景？

   <details><summary>答案</summary>

   `v[100]` 越界会 panic（`index out of bounds`）；`v.get(100)` 返回 `None`。越界是程序 bug、应当立刻暴露时用 `[]`；下标来自外部输入、越界属于正常情况时用 `get`。
   </details>

3. 为什么 `for x in v` 之后不能再使用 `v`？`for x in &v` 呢？

   <details><summary>答案</summary>

   `for x in v` 调用 `v.into_iter()`，按值消耗 `v`（move），之后 `v` 失效。`for x in &v` 等价于 `v.iter()`，只是借用，循环结束后 `v` 仍可用。
   </details>

4. `"你好".len()` 和 `"你好".chars().count()` 各是多少？为什么 Rust 不允许 `s[0]`？

   <details><summary>答案</summary>

   `len()` 是 6（字节数，每个汉字 3 字节），`chars().count()` 是 2。不允许 `s[0]` 的原因：一，"第一个字符"到底是字节、码点还是字形簇语义不明；二，UTF-8 里按字符下标是 O(n)，违反索引应为 O(1) 的预期；三，取到半个字符的字节没有意义。
   </details>

5. `&"你好"[0..1]` 会发生什么？怎么安全地截取前 n 个字符？

   <details><summary>答案</summary>

   运行时 panic：`byte index 1 is not a char boundary`（汉字占 0..3）。安全做法：`s.get(a..b)` 返回 `Option<&str>`；或用 `s.char_indices().nth(n)` 找到第 n 个字符的字节偏移再切；或 `s.chars().take(n).collect::<String>()`。
   </details>

6. `let s3 = s1 + &s2;` 之后，`s1` 和 `s2` 哪个还能用？为什么？

   <details><summary>答案</summary>

   `s2` 能用，`s1` 不能。`+` 调用 `String::add(self, &str)`，左边按值传入（move），其缓冲区被复用并追加 `s2` 的内容；右边只是借用（`&String` 经 deref 强制转换成 `&str`）。
   </details>

7. 同样内容的两个 `HashMap`，遍历顺序一样吗？为什么设计成这样？想要稳定顺序怎么办？

   <details><summary>答案</summary>

   不一样，每个 map 有各自随机的 `RandomState` 种子，每次运行也不同。目的是抵御 HashDoS（攻击者构造大量哈希冲突的键）。需要稳定顺序：先收集到 Vec 再排序，或用 `BTreeMap`（有序），或 `indexmap::IndexMap`（保持插入顺序）。
   </details>

8. 用 `entry` API 写出"统计每个字符出现次数"的核心一行。为什么 `entry` 比"先 `get` 再 `insert`"好？

   <details><summary>答案</summary>

   `*freq.entry(c).or_default() += 1;`（或 `or_insert(0)`）。`entry` 只做一次哈希查找；而且"先 get 持有引用、再 insert"会触发借用冲突，`entry` 没有这个问题。
   </details>

9. 想用 `f64` 做 `HashMap` 的键，会得到什么错误？有哪些解决办法？

   <details><summary>答案</summary>

   **E0599**：`insert` 方法存在，但 `f64: Eq` 与 `f64: Hash` 不满足（`NaN != NaN`，不能是 `Eq`）。办法：用整数表示（如金额存分）；包装类型并用 `to_bits()` 实现 `Eq`/`Hash`；使用 `ordered-float::OrderedFloat`。
   </details>

10. 手写 `Hash` 时必须遵守什么契约？违反了会怎样？

    <details><summary>答案</summary>

    `a == b` 必须蕴含 `hash(a) == hash(b)`（即 `eq` 忽略的信息，`hash` 也必须忽略）。违反后不会内存不安全，但 map 会出现"两个相等的键"、`get` 找不到明明存在的键。
    </details>

11. 你要实现一个"最近 100 条日志"的缓冲区，用哪个集合？要做"任务按优先级调度"呢？要"按时间戳查找最近的一条记录"呢？

    <details><summary>答案</summary>

    最近 100 条：`VecDeque`（`push_back` + 超量 `pop_front`）。按优先级调度：`BinaryHeap`（自定义 `Ord`，或用 `Reverse` 做小顶堆）。按时间戳找最近一条：`BTreeMap<Timestamp, _>`，用 `range(..=t).next_back()`。
    </details>

12. `dedup()` 能把 `[1, 2, 1]` 变成 `[1, 2]` 吗？怎么做到真正的全局去重（保序 / 不保序）？

    <details><summary>答案</summary>

    不能，`dedup` 只去掉**相邻**重复。不保序：`sort()` + `dedup()`。保序：用 `HashSet` 记录已见过的元素，`iter().filter(|x| seen.insert(**x))`。
    </details>

## 关键词索引

| 术语 / 项目 | 位置 |
|---|---|
| `&str`、`String` | 8.2.1 |
| `+`（`Add`）、`+=` | 8.2.3 |
| `and_modify` | 8.3.7 |
| `append` | 8.1.8 |
| `as_bytes` | 8.2.6 |
| `BinaryHeap`、`peek`、`into_sorted_vec` | 8.4.2 |
| `binary_search`、`partition_point` | 8.1.9 |
| `Borrow<Q>` | 8.3.8 |
| `BTreeMap`、`BTreeSet`、`range`、`range_mut` | 8.4.5 |
| `bytes()` | 8.2.6 |
| `capacity`、`with_capacity`、`reserve`、`shrink_to_fit` | 8.1.8 |
| `char`、`char_indices()`、`chars()` | 8.2.9、8.2.6 |
| `chunks`、`chunks_exact`、`windows` | 8.1.9 |
| `clear`、`truncate`、`resize` | 8.1.8 |
| `collect` | 8.1.1、8.3.1 |
| `concat`、`join` | 8.1.8 |
| `contains`、`contains_key` | 8.1.8、8.3.2 |
| `Cow`、`to_mut`、`into_owned` | 8.2.10 |
| `dedup`、`dedup_by_key` | 8.1.8 |
| `drain` | 8.1.8、8.2.8、8.3.6 |
| `entry`、`or_insert`、`or_insert_with`、`or_default` | 8.3.4、8.3.7 |
| `Entry::Occupied` / `Vacant` | 8.3.7 |
| `enumerate` | 8.1.4 |
| `extend`、`extend_from_slice` | 8.1.8 |
| `extract_if` | 8.1.8 |
| `find`、`rfind`、`matches` | 8.2.8 |
| `first`、`last` | 8.1.8 |
| `format!`、`write!` | 8.2.3 |
| `from_utf8`、`from_utf8_lossy` | 8.2.7 |
| `get`、`get_mut` | 8.1.3、8.3.2 |
| `Hash`、`Hasher`、`BuildHasher`、SipHash | 8.3.5、8.3.8 |
| `HashMap`、`HashSet` | 8.3、8.4.4 |
| `insert`、`remove`、`swap_remove` | 8.1.8、8.3.4 |
| `iter`、`iter_mut`、`into_iter` | 8.1.4、8.1.9 |
| `LinkedList` | 8.4.3 |
| `lines`、`split_whitespace`、`split_once` | 8.2.8 |
| `parse`、`FromStr` | 8.2.8 |
| 原始字符串 `r#""#`、字节串 `b""`、`c""` | 8.2.9 |
| `retain` | 8.1.8、8.3.6 |
| `Reverse` | 8.1.9、8.4.2 |
| `sort`、`sort_by`、`sort_by_key`、`sort_unstable`、`total_cmp` | 8.1.9 |
| `splice`、`split_off`、`split_at_mut` | 8.1.8、8.1.9 |
| `strip_prefix`、`trim` | 8.2.8 |
| `VecDeque` | 8.4.1 |
| `vec!` | 8.1.1 |
| 切片模式 `[first, .., last]` | 8.1.9 |
| 字形簇（grapheme） | 8.2.4、8.2.7 |

## 扩展阅读

官方：
- [The Rust Programming Language — ch08](https://doc.rust-lang.org/book/ch08-00-common-collections.html)
- [std::collections 模块文档（含"怎么选"和复杂度表）](https://doc.rust-lang.org/std/collections/index.html)
- [std::vec::Vec](https://doc.rust-lang.org/std/vec/struct.Vec.html) · [slice 方法](https://doc.rust-lang.org/std/primitive.slice.html) · [str 方法](https://doc.rust-lang.org/std/primitive.str.html) · [String](https://doc.rust-lang.org/std/string/struct.String.html) · [HashMap](https://doc.rust-lang.org/std/collections/struct.HashMap.html)
- [Rust by Example：Vector / String / HashMap](https://doc.rust-lang.org/rust-by-example/std.html)
- [The Rustonomicon：Vec 的实现](https://doc.rust-lang.org/nomicon/vec/vec.html)（想知道 `Vec` 怎么用 `unsafe` 写出来）

社区：
- [Learn Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/)——链表为什么难
- `indexmap`（保序 map）· `smallvec` / `arrayvec`（小数组优化）· `rustc-hash` / `ahash`（快哈希）· `ordered-float`（浮点键）· `itertools`（分组、去重、计数）· `unicode-segmentation` / `unicode-width` / `unicode-normalization`（文本处理）· `slotmap`（稳定句柄）· `hashbrown`（HashMap 的底层实现，可单独用）
- [Rust 的 HashMap 为什么这样快：Swiss Table 介绍（Abseil 文档）](https://abseil.io/about/design/swisstables)

下一章：[第 9 章 错误处理](ch09-error-handling.md)。
