# x06 编译错误博物馆

> 对应官方：[The Book ch04 所有权](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)、[ch10 泛型 / trait / 生命周期](https://doc.rust-lang.org/book/ch10-00-generics.html)、[Rust 错误码索引](https://doc.rust-lang.org/error_codes/error-index.html)、[rustc lint 列表](https://doc.rust-lang.org/rustc/lints/listing/index.html)、[Clippy lint 列表](https://rust-lang.github.io/rust-clippy/master/index.html)
>
> 配套演示（本章没有 `cargo run` 的程序，演示就是 `errors/` 目录里的 186 对示例文件）：
>
> - `bash tools/check_errors.sh`：逐个验证"坏版本按预期失败、修复版干净通过"，打印一张表
> - `bash tools/check_errors.sh e0382`：只检查文件名含 `e0382` 的示例
> - `rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0382_use_after_move.rs`：亲眼看一次真实报错
>
> 难度：入门 → 进阶　阅读时间：通读约 2 小时；更适合当字典，遇到报错时按错误码查

写 Rust 的头几周，你大部分时间在和编译器对话。它说的话其实很有规律：日常遇到的错误，来来去去就是那么几十种。这一章把这些错误收成一座"博物馆"：每个展品是一个**最小的会触发该错误的程序**，加上它的**修复版**，再加上本机 `rustc 1.97.1` 吐出的**真实报错**和一份人话翻译。

本章共 186 个展品：138 个带错误码的错误（覆盖 95 个不同的错误码）、13 个没有错误码的错误（语法错误、宏错误、deny 级 lint）、35 个 rustc / clippy 警告。

## 本章你会学到

- 怎么读一条 rustc 诊断：主位置、标签、`note`、`help`、`rustc --explain`
- 为什么"先修第一个错误"，以及什么时候这条规则不成立
- 借用检查器生存指南：一棵从"最便宜的办法"排到"最后手段"的决策树
- 按类别索引的 186 个展品：所有权、借用、生命周期、类型、trait、泛型、模块可见性、模式匹配、异步并发、宏与语法、unsafe、lint
- 每个展品的"常见错误直觉"：你为什么会写出这种代码，以及它在别的语言里为什么是对的


## 这座博物馆怎么用

目录结构：

```text
errors/
  e0382_use_after_move.rs      <- 坏版本，第一行 `// expect: E0382`
  fixed/
    e0382_use_after_move.rs    <- 修复版，零 error、零 warning
```

每个示例文件的第一行是 `// expect: ...`，`tools/check_errors.sh` 按它判断：

| `expect` 写法 | 含义 |
| --- | --- |
| `E0382` | 必须编译失败，且所有 error 的错误码都是 E0382 |
| `msg:<子串>` | 必须编译失败，所有 error 行都含这个子串（用于没有错误码的错误） |
| `warn:<lint>` | 必须编译成功，并且 rustc 报出这个 lint 的 warning |
| `clippy:<lint>` | 必须编译成功，并且 clippy-driver 报出这个 clippy lint |

> 💡 小知识：每个坏版本文件的末尾还有一个 `pub mod fixed { ... }`，内容和 `errors/fixed/` 下的修复版一样。这样你在同一个文件里就能上下对照，不用来回切换。

> ⚠️ 坑：稳定版的 `rustdoc --test` 对 ` ```rust,compile_fail,E0382 ` 只检查"确实编译失败"，**不核对错误码**（实测：把 E0382 的代码标成 `compile_fail,E0499` 照样通过）。所以本章每个错误码的正确性靠 `tools/check_errors.sh` 逐文件核对，而不是靠 rustdoc。

> 💡 小知识：`cargo check` 只生成元数据，不做代码生成，因此少数在代码生成阶段才触发的 deny 级 lint 它看不到。实测：`pub fn f() -> i32 { let a = [1, 2, 3]; a[5] }` 在 `cargo check` 下通过，在 `cargo build` 下报 `error: this operation will panic at runtime`。这就是为什么 `errors/` 里的检查用的是完整编译（不加 `--emit=metadata`）。

## 怎么读 rustc 的报错

### 一条诊断的解剖

下面是最经典的 E0382（本机原样输出，仅去掉了末尾的 "For more information..." 一行）：

```text
error[E0382]: borrow of moved value: `s`
  --> errors/e0382_use_after_move.rs:17:16
   |
15 |     let s = String::from("hello");
   |         - move occurs because `s` has type `String`, which does not implement the `Copy` trait
16 |     let t = s;
   |             - value moved here
17 |     println!("{s} {t}");
   |                ^ value borrowed here after move
   |
help: consider cloning the value if the performance cost is acceptable
   |
16 |     let t = s.clone();
   |              ++++++++
```

从上到下：

1. **`error[E0382]: borrow of moved value: `s``**：严重程度（`error` 或 `warning`）、错误码、一句话标题。错误码是搜索关键词：`E0382` 在错误码索引里有完整解释。
2. **`--> errors/e0382_use_after_move.rs:17:16`**：主位置（primary span）：文件:行:列。
3. **代码片段**：左侧数字是行号。`^^^` 画在**主 span** 下面，是编译器认为"出错的地方"；`---` 画在**次要 span** 下面，是"相关的地方"。每个 span 后面跟着标签（label）：`value moved here`、`value borrowed here after move`。**读这些标签的顺序，就是读事故经过**：在第 15 行声明，在第 16 行被移走，在第 17 行被借用。
4. **`help:`**：编译器给出的修改建议。带 `++++` 的行表示"在这里插入这些字符"；带 `-`/`+` 的两行是删除/替换。
5. **`note:` / `= note:`**：背景信息，比如 "move occurs because `s` has type `String`, which does not implement the `Copy` trait"。
6. 最后一行（上面被去掉的那行）提示 `rustc --explain E0382`。

### 修错的顺序：从上往下，改一个编一次

先修最上面的错误，然后重新编译。理由有两个，都是实测得到的：

**一个原因可以产生好几条报错。** 少写一个 `use`，可能同时得到类型位置和路径位置两条错误：

```rust,compile_fail,E0433
pub fn f() {
    let v: HashSet<i32> = HashSet::new();
    println!("{}", v.len());
}
fn main() {}
```

实测这段代码得到：

```text
error[E0425]: cannot find type `HashSet` in this scope
error[E0433]: cannot find type `HashSet` in this scope
error: aborting due to 2 previous errors
```

补上 `use std::collections::HashSet;`，它们一起消失。

**一个错误会遮住同一个函数里后面的错误。** 同一个函数里只要有类型错误或名字错误，这个函数的**借用检查就不会运行**。下面的代码有两个问题，编译器只告诉你第一个（E0308）：

```rust,compile_fail,E0308
pub fn a() -> i32 {
    let s = String::new();
    let t = s;
    println!("{s}{t}"); // E0382，但现在看不到
    "x"                 // E0308
}

fn main() {}
```

把 `"x"` 改成 `1` 之后，E0382 才会出现：

```rust,compile_fail,E0382
pub fn a() -> i32 {
    let s = String::new();
    let t = s;
    println!("{s}{t}");
    1
}

fn main() {}
```

反过来，**不同函数里的错误互不遮挡**：一个函数里有 E0425，另一个函数里的 E0382 照样会同时报出来（实测）。语法错误也不会阻止类型检查继续进行。所以"从上往下一个个修"是最稳的节奏，不必指望一次清零。

### `rustc --explain` 与错误码索引

```text
$ rustc --explain E0382
A variable was used after its contents have been moved elsewhere.

Erroneous code example:
...
```

`--explain` 会打印该错误码的长解释和示例，离线可用。同样的内容在线版：`https://doc.rust-lang.org/error_codes/E0382.html`（把末尾换成别的错误码即可）。注意：个别老错误码已经不再出现，比如本机 rustc 1.97.1 里"找不到类型"报的是 E0425 而不是老资料里的 E0412；以你机器上看到的为准。

### `cargo check` 循环

日常开发的循环是：改一点 → `cargo check` → 看第一条错误 → 再改。`cargo check` 不生成可执行文件，比 `cargo build` 快得多。想同时看 lint 用 `cargo clippy`。rust-analyzer（编辑器插件）在你保存时做同样的事，红色波浪线就是这些诊断，悬停可以看到完整的 `help`。

### 该不该相信 `help`

`help` 里的补丁是编译器根据**局部**信息猜的，不理解你的意图：

- **可以放心照做**：`let v` → `let mut v`（E0596）、删掉多余的分号（E0308）、给闭包加 `move`（E0373）、补 `use`（E0599/E0433）、给 `Vec::new()` 加类型。
- **要先想一想**：`consider cloning the value`（E0382/E0505）。它永远给得出 `.clone()`，但真正的问题往往是"为什么需要两个所有者"。比如下面这个 E0505，编译器的补丁是 `&s.clone()`，位置奇怪：

```text
error[E0505]: cannot move out of `s` because it is borrowed
  --> errors/e0505_move_out_while_borrowed.rs:16:13
   |
14 |     let s = String::from("hi");
   |         - binding `s` declared here
15 |     let r = &s;
   |             -- borrow of `s` occurs here
16 |     let t = s;
   |             ^ move out of `s` occurs here
17 |     println!("{r} {t}");
   |                - borrow later used here
   |
help: consider cloning the value if the performance cost is acceptable
   |
15 |     let r = &s.clone();
   |               ++++++++
```

  这里应该做的是调整顺序，让 `r` 先用完再移动 `s`，而不是照抄补丁。
- **别抄**：带占位符的建议，比如 E0282 里的 `let v: Vec<T> = ...`，`T` 是占位，得换成真实类型。


## 借用检查器生存指南

借用检查器的规则只有三条：

1. 每个值有且只有一个主人，主人离开作用域时值被销毁。
2. 借用要么是任意多个 `&T`（只读），要么是唯一的一个 `&mut T`（独占），二者不能同时存在。
3. 引用不能比它指向的值活得更久。

报错时，先问自己"我到底想要什么"，再沿着下面这棵树从上往下走，**越靠上的办法越便宜**：

```text
编译器报借用/所有权错误
│
├─ 1. 引用是不是用得比必要的久？           → 缩短借用：先用完引用再修改（NLL 会自动在最后一次使用处结束借用）
│     E0502 / E0499 / E0506 / E0505
│
├─ 2. 只是想"读"，却把值搬走了？            → 借用：参数改 &T / &str / &[T]，for 循环写 &v
│     E0382 / E0507
│
├─ 3. 数据小或拷贝很便宜？                 → Copy / clone：i32、bool、&T 直接拷；String/Vec 在不关键的路径上 clone
│     E0382 / E0505
│
├─ 4. 需要"拿走并留下点什么"？              → Option::take / mem::take / mem::replace / remove / swap_remove
│     E0507 / E0509
│
├─ 5. 同一个结构体里，一部分在读，一部分在写？→ 重构：直接访问不同字段（字段借用互不冲突）；
│     E0502（self 方法）                      split_at_mut；把一个大结构体拆成两个
│
├─ 6. 想"边遍历边改集合"？                  → 先收集再改：extend / retain / drain / 下标循环 + 不持有引用
│     E0502 / E0499
│
├─ 7. 对象之间互相引用（图、树的父指针、缓存）？ → 用下标/ID 代替引用（Vec + usize），或 arena
│     E0597 / E0106 / E0515
│
├─ 8. 确实需要多个所有者？                  → Rc<T>（单线程）/ Arc<T>（多线程）
│     E0382 / E0277(Rc not Send)
│
├─ 9. 确实需要"共享且可变"？                → Rc<RefCell<T>>（单线程，运行时借用检查）/ Arc<Mutex<T>> / Atomic*
│     E0596 / E0594 / E0277(RefCell not Sync)
│
└─ 10. 以上都不行，想用 unsafe 绕过？         → 先停一下。几乎总是你的数据结构设计需要换。
       （最后手段，且必须封装成安全 API，并写 `// SAFETY:` 注释）
```

下面把每一档的写法跑一遍（这些代码块都会被 `rustdoc --test` 编译并运行）。

**第 1 档：缩短借用。** 引用在最后一次使用之后就"死了"，之后可以修改原值：

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    println!("{first}"); // first 的最后一次使用
    v.push(4); // 借用在上一行已经结束，所以可以修改
    println!("{v:?}");
}
```

**第 3、4 档：拿走并留下点什么。**

```rust
struct Node {
    next: Option<Box<Node>>,
    val: i32,
}

fn main() {
    let mut n = Node { next: Some(Box::new(Node { next: None, val: 2 })), val: 1 };
    let taken = n.next.take(); // 把 next 搬出来，原处留下 None
    assert!(n.next.is_none());
    assert_eq!(taken.unwrap().val, 2);

    let mut name = String::from("x");
    let old = std::mem::take(&mut name); // 搬走旧值，原处留下 String::new()
    assert_eq!(old, "x");
    assert_eq!(name, "");
    assert_eq!(n.val, 1);
}
```

**第 5 档：同时借用同一个结构体的不同字段。** 直接访问字段时，借用检查器能看出它们互不重叠：

```rust
struct Bag {
    items: Vec<i32>,
    total: i32,
}

fn main() {
    let mut b = Bag { items: vec![1, 2, 3], total: 0 };
    let items = &b.items;
    let total = &mut b.total;
    for x in items {
        *total += x;
    }
    assert_eq!(b.total, 6);
}
```

**第 6 档：边遍历边删除，用 `retain`；"没有就插入"，用 `entry`。**

```rust
use std::collections::HashMap;

fn main() {
    let mut v = vec![1, 2, 3, 4];
    v.retain(|x| x % 2 == 0);
    assert_eq!(v, [2, 4]);

    let mut counts: HashMap<&str, i32> = HashMap::new();
    for w in ["a", "b", "a"] {
        *counts.entry(w).or_insert(0) += 1;
    }
    assert_eq!(counts["a"], 2);
}
```

**第 7 档：用下标代替引用。** 节点之间存"第几号"，不存指针，就没有借用关系需要维护：

```rust
struct Graph {
    nodes: Vec<String>,
    edges: Vec<(usize, usize)>,
}

fn main() {
    let mut g = Graph { nodes: vec![], edges: vec![] };
    g.nodes.push("a".to_string());
    g.nodes.push("b".to_string());
    g.edges.push((0, 1));
    for &(from, to) in &g.edges {
        println!("{} -> {}", g.nodes[from], g.nodes[to]);
    }
}
```

> 🛠️ 社区实践：图、AST、ECS 游戏引擎、编译器中间表示几乎都是"`Vec` + 下标/ID"的写法；`slotmap`、`generational-arena`、`petgraph` 等 crate 提供了现成的实现。

**第 8、9 档：共享所有权与内部可变性。** `Rc<RefCell<T>>` 把借用检查从编译期推迟到运行期，违规会 panic：

```rust
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let shared = Rc::new(RefCell::new(vec![1]));
    let other = Rc::clone(&shared);
    other.borrow_mut().push(2);
    assert_eq!(shared.borrow().len(), 2);
    assert_eq!(Rc::strong_count(&shared), 2);

    // try_borrow_mut 返回 Result，不会 panic
    let guard = shared.borrow_mut();
    assert!(shared.try_borrow_mut().is_err());
    drop(guard);
}
```

同样的违规，用 `borrow_mut()` 会在运行时 panic（编译器没拦住，但运行时拦住了）：

```rust,should_panic
use std::cell::RefCell;

fn main() {
    let c = RefCell::new(1);
    let _a = c.borrow_mut();
    let _b = c.borrow_mut(); // panic: already borrowed
}
```

多线程版本是 `Arc<Mutex<T>>`：

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || *counter.lock().unwrap() += 1)
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(*counter.lock().unwrap(), 4);
}
```

想在线程里**借用**局部变量，不必 `Arc`：用 `thread::scope`，它保证所有线程在作用域结束前 join：

```rust
fn main() {
    let v = vec![1, 2, 3];
    std::thread::scope(|s| {
        s.spawn(|| println!("{v:?}"));
    });
    println!("{}", v.len());
}
```

> 🧠 对比：`Rc<RefCell<T>>` 很像 Swift/ObjC 里"强引用 + 可变对象"的日常状态，也像 Python/Java 的默认语义；Rust 要你**主动选择**它，并为它付出运行时借用检查的代价。

> ⚠️ 坑："报错就 clone"和"报错就 `Rc<RefCell<>>`"都能让编译通过，但常常只是把设计问题藏了起来。先走完前几档，再走后几档。


## 总表：按错误码排序

没有错误码的（deny 级 lint、语法错误、宏错误）和 lint 警告排在最后。点击代码可跳到对应小节。

| 代码 | 一句话 | 常见触发 | 修法 | 示例文件 |
| --- | --- | --- | --- | --- |
| [`E0004`](#e0004-match-没有覆盖所有变体) | match 必须穷尽所有可能 | 4 个变体只写了 3 个分支 | 补分支，或加 `_ => ..` 兜底 | [`e0004_non_exhaustive_enum.rs`](../errors/e0004_non_exhaustive_enum.rs) |
| [`E0004`](#e0004-对整数-match-却没有兜底) | 整数的取值太多，必须有 `_` 或变量绑定来兜底 | `match n { 0..=9 => .., 10..=99 => .. }`（n 是 u8） | 加 `_ => ..` | [`e0004_non_exhaustive_integer.rs`](../errors/e0004_non_exhaustive_integer.rs) |
| [`E0005`](#e0005-let-里用了可能匹配失败的模式) | 普通 `let` 只接受一定会成功的模式 | `let Some(x) = opt;` | 用 `let ... else`、`if let` 或 `match` | [`e0005_refutable_pattern_in_let.rs`](../errors/e0005_refutable_pattern_in_let.rs) |
| [`E0015`](#e0015-在常量里调用了非-const-函数) | `const`/`static` 的初始值在编译期求值，只能调用 `const fn` | `const NAME: String = String::from("x");` | 用 `&'static str`，或 `LazyLock`/`OnceLock` 延迟初始化 | [`e0015_non_const_fn_in_const.rs`](../errors/e0015_non_const_fn_in_const.rs) |
| [`E0023`](#e0023-元组变体的模式字段数量不对) | 模式里的字段个数必须与定义一致 | `Shape::Rect(w)`，Rect 有两个字段 | 写全两个字段，不需要的用 `_` 或 `..` | [`e0023_wrong_field_count_in_pattern.rs`](../errors/e0023_wrong_field_count_in_pattern.rs) |
| [`E0026`](#e0026-模式里引用了不存在的字段) | 结构体模式里的字段名必须真实存在 | `let P { z, .. } = p;` | 改成存在的字段名 | [`e0026_no_such_field_in_pattern.rs`](../errors/e0026_no_such_field_in_pattern.rs) |
| [`E0027`](#e0027-结构体模式没有写全字段) | 解构结构体要么写全，要么加 `..` | `let P { x } = p;`，P 有 x 和 y | 加 `..` 或补上 y | [`e0027_missing_fields_in_pattern.rs`](../errors/e0027_missing_fields_in_pattern.rs) |
| [`E0038`](#e0038-trait-不能做成-trait-objectdyn-不兼容) | 方法返回 Self 或带泛型，虚表无法表示 | `trait Cl { fn dup(&self) -> Self; }` 然后 `&dyn Cl` | 给这种方法加 `where Self: Sized`，或改用泛型 | [`e0038_not_dyn_compatible.rs`](../errors/e0038_not_dyn_compatible.rs) |
| [`E0040`](#e0040-手动调用了-drop-方法) | 不能显式调用 `Drop::drop` | `r.drop();` | 用 `std::mem::drop(r)`（即直接写 `drop(r)`） | [`e0040_explicit_drop_call.rs`](../errors/e0040_explicit_drop_call.rs) |
| [`E0046`](#e0046-impl-漏掉了-trait-的必需方法) | 实现 trait 必须提供所有没有默认实现的项 | `impl Shape for Sq` 只写了 `area`，漏了 `name` | 补上缺的方法（或在 trait 里给默认实现） | [`e0046_missing_trait_items.rs`](../errors/e0046_missing_trait_items.rs) |
| [`E0053`](#e0053-impl-里方法签名和-trait-声明不一致) | 参数/返回类型、&self/&mut self 必须与 trait 完全一致 | trait 里是 `x: i32`，impl 里写成 `x: u32` | 改成与 trait 相同的签名 | [`e0053_incompatible_signature.rs`](../errors/e0053_incompatible_signature.rs) |
| [`E0061`](#e0061-函数调用的参数个数不对) | 实参数量与签名不一致 | `add(1)`，而 add 需要两个参数 | 补齐参数 | [`e0061_wrong_arg_count.rs`](../errors/e0061_wrong_arg_count.rs) |
| [`E0063`](#e0063-构造结构体时漏了字段) | 结构体字面量必须初始化每一个字段 | `P { x: 1 }`，而 P 有 x 和 y | 补全字段，或 `..Default::default()` | [`e0063_missing_struct_field.rs`](../errors/e0063_missing_struct_field.rs) |
| [`E0080`](#e0080-常量求值失败) | 编译期计算发生了溢出、越界或除零 | `const X: u8 = 255 + 1;` | 改成不会溢出的值或类型 | [`e0080_const_eval_failed.rs`](../errors/e0080_const_eval_failed.rs) |
| [`E0106`](#e0106-返回引用却没有说明借自哪个参数) | 编译器无法推断返回的引用与哪个入参绑定 | `fn longest(a: &str, b: &str) -> &str` | 加生命周期参数 `<'a>` 并标在参数和返回值上 | [`e0106_missing_lifetime.rs`](../errors/e0106_missing_lifetime.rs) |
| [`E0106`](#e0106-结构体里的引用字段没有生命周期) | 结构体字段是引用时，必须声明它借用的寿命 | `struct Parser { input: &str }` | `struct Parser<'a> { input: &'a str }`，或改持有 `String` | [`e0106_struct_ref_field.rs`](../errors/e0106_struct_ref_field.rs) |
| [`E0107`](#e0107-泛型参数个数不对) | 给类型提供了多余/缺少的泛型参数 | `Option<i32, i32>` | 对照定义给出正确个数 | [`e0107_wrong_generic_count.rs`](../errors/e0107_wrong_generic_count.rs) |
| [`E0116`](#e0116-不能给外部类型写固有-impl) | `impl Vec<i32> { .. }` 只能写在定义 Vec 的 crate 里 | `impl Vec<i32> { pub fn total(&self) -> i32 {..} }` | 定义扩展 trait，再为 Vec<i32> 实现 | [`e0116_inherent_impl_on_foreign_type.rs`](../errors/e0116_inherent_impl_on_foreign_type.rs) |
| [`E0117`](#e0117-孤儿规则不能给外部类型实现外部-trait) | trait 和类型至少有一个定义在当前 crate | `impl Display for Vec<i32>` | 用 newtype 包一层 | [`e0117_orphan_rule.rs`](../errors/e0117_orphan_rule.rs) |
| [`E0119`](#e0119-两个-impl-重叠) | 同一个类型可能同时匹配两个 impl | `impl<T> Hello for T {}` 加 `impl Hello for i32 {}` | 去掉重叠，只保留具体实现或带约束的泛型实现 | [`e0119_conflicting_impls.rs`](../errors/e0119_conflicting_impls.rs) |
| [`E0133`](#e0133-在安全代码里调用-unsafe-函数) | 调用 `unsafe fn` 必须包在 `unsafe { }` 里 | `dangerous()` | 写 `unsafe { dangerous() }`，并用 `// SAFETY:` 说明为什么安全 | [`e0133_call_unsafe_fn.rs`](../errors/e0133_call_unsafe_fn.rs) |
| [`E0133`](#e0133-解引用裸指针) | 创建裸指针是安全的，解引用必须 unsafe | `*p`，p 是 `*const i32` | `unsafe { *p }`，或根本不用裸指针 | [`e0133_deref_raw_pointer.rs`](../errors/e0133_deref_raw_pointer.rs) |
| [`E0133`](#e0133-访问-static-mut) | 可变全局变量的每次读写都是 unsafe | `COUNTER += 1;` | 用 `AtomicU32` 或 `Mutex`，避开 static mut | [`e0133_static_mut.rs`](../errors/e0133_static_mut.rs) |
| [`E0170`](#e0170-模式里的名字和枚举变体同名却被当成了变量绑定) | 忘了写 `Dir::`，`North` 变成了一个"匹配一切"的新变量 | `match d { North => .., South => .. }`，没有 `use Dir::*` | 写全 `Dir::North`，或 `use Dir::*` | [`e0170_binding_named_like_variant.rs`](../errors/e0170_binding_named_like_variant.rs) |
| [`E0191`](#e0191-dyn-trait-缺少关联类型) | `dyn Iterator` 必须说明 Item 是什么 | `Box<dyn Iterator>` | `Box<dyn Iterator<Item = i32>>` | [`e0191_missing_assoc_type.rs`](../errors/e0191_missing_assoc_type.rs) |
| [`E0199`](#e0199-对安全-trait-写了-unsafe-impl) | 普通 trait 不需要也不允许 `unsafe impl` | `unsafe impl Foo for S {}`，Foo 是普通 trait | 去掉 `unsafe` | [`e0199_unsafe_impl_of_safe_trait.rs`](../errors/e0199_unsafe_impl_of_safe_trait.rs) |
| [`E0200`](#e0200-unsafe-trait-必须用-unsafe-impl-实现) | 声明为 `unsafe trait` 的契约，实现者必须亲自担保 | `impl Zeroable for S {}` | `unsafe impl Zeroable for S {}` | [`e0200_unsafe_trait_needs_unsafe_impl.rs`](../errors/e0200_unsafe_trait_needs_unsafe_impl.rs) |
| [`E0201`](#e0201-trait-impl-里重复定义了同一个方法) | 一个 impl 块里同名项只能出现一次 | `impl T for S { fn f(&self){} fn f(&self){} }` | 删掉多余的 | [`e0201_duplicate_in_trait_impl.rs`](../errors/e0201_duplicate_in_trait_impl.rs) |
| [`E0204`](#e0204-含非-copy-字段的类型不能-derive-copy) | Copy 要求每个字段本身都是 Copy | `#[derive(Clone, Copy)]` 的结构体里有 String/Vec | 去掉 `Copy`，只保留 `Clone` | [`e0204_copy_non_copy_field.rs`](../errors/e0204_copy_non_copy_field.rs) |
| [`E0207`](#e0207-impl-的泛型参数没有被用到) | impl 上声明的 `T` 必须出现在类型或 trait 里 | `impl<T: Default> S { .. }` | 删掉多余的 T，或把 T 放到类型/方法上 | [`e0207_unconstrained_type_param.rs`](../errors/e0207_unconstrained_type_param.rs) |
| [`E0225`](#e0225-dyn-里不能同时放两个普通-trait) | trait object 最多一个"主 trait"，其余只能是 Send/Sync 等 auto trait | `Box<dyn Display + Debug>` | 定义一个合并两者的新 trait | [`e0225_multiple_non_auto_traits.rs`](../errors/e0225_multiple_non_auto_traits.rs) |
| [`E0252`](#e0252-两个-use-引入了同一个名字) | 同名项不能同时导入 | `use std::fmt::Result; use std::io::Result;` | `use ... as` 起别名，或写全路径 | [`e0252_double_import.rs`](../errors/e0252_double_import.rs) |
| [`E0255`](#e0255-导入的名字与本地定义冲突) | `use` 进来的名字和本模块里定义的同名项撞了 | `use std::collections::HashMap; struct HashMap;` | 给导入起别名，或改本地名字 | [`e0255_import_conflicts_local.rs`](../errors/e0255_import_conflicts_local.rs) |
| [`E0261`](#e0261-使用了没有声明的生命周期) | `'a` 必须先在 `<...>` 里声明才能使用 | `fn first(x: &'a str) -> &'a str` | `fn first<'a>(x: &'a str) -> &'a str` | [`e0261_undeclared_lifetime.rs`](../errors/e0261_undeclared_lifetime.rs) |
| [`E0262`](#e0262-生命周期参数起了保留名字) | `'static`（以及 `'_`）不能当作你自己声明的参数名 | `fn f<'static>(..)` | 换个名字，如 `'a` | [`e0262_invalid_lifetime_name.rs`](../errors/e0262_invalid_lifetime_name.rs) |
| [`E0277`](#e0277-整数和浮点数不能直接相加) | `i32 + f64` 没有对应的 `Add` 实现 | `a + b`，a 是 i32，b 是 f64 | 显式转换 `a as f64 + b` | [`e0277_add_int_float.rs`](../errors/e0277_add_int_float.rs) |
| [`E0277`](#e0277-collect-的目标集合与元素类型对不上) | `Vec<i32>` 不能由产生 String 的迭代器构造 | `let v: Vec<i32> = (0..3).map(\|x\| x.to_string()).collect();` | 改目标类型 `Vec<String>`，或改 map 的结果 | [`e0277_collect_wrong_item.rs`](../errors/e0277_collect_wrong_item.rs) |
| [`E0277`](#e0277-没有-derivedebug-就用--打印) | `{:?}` 需要 `Debug` | `println!("{:?}", p)` | `#[derive(Debug)]` | [`e0277_debug_missing.rs`](../errors/e0277_debug_missing.rs) |
| [`E0277`](#e0277-derive-的前提每个字段也要实现该-trait) | `#[derive(Clone)]` 要求所有字段都是 Clone | 外层结构体 derive Clone，内层没有 | 给内层类型也 derive | [`e0277_derive_field_missing_trait.rs`](../errors/e0277_derive_field_missing_trait.rs) |
| [`E0277`](#e0277-结构体没有实现-display-就用--打印) | `{}` 需要 `Display`，自定义类型不会自动拥有 | `println!("{}", p)` | 实现 `fmt::Display`，或改用 `{:?}` 并 `#[derive(Debug)]` | [`e0277_display_missing.rs`](../errors/e0277_display_missing.rs) |
| [`E0277`](#e0277-用-i32-做下标) | 切片/Vec 的下标必须是 usize | `fn at(v: &[i32], i: i32) -> i32 { v[i] }` | 参数直接用 `usize`，或 `i as usize` | [`e0277_index_with_i32.rs`](../errors/e0277_index_with_i32.rs) |
| [`E0277`](#e0277-泛型函数缺少-trait-约束) | 函数体用到了 T 没有声明过的能力 | `fn show<T>(x: T) { println!("{x}"); }` | `T: std::fmt::Display` | [`e0277_missing_trait_bound.rs`](../errors/e0277_missing_trait_bound.rs) |
| [`E0277`](#e0277-for-循环里放了一个不是迭代器的东西) | `for x in expr` 要求 expr 实现 `IntoIterator` | `for i in 5 { }` | 用区间 `0..5`，或遍历集合 | [`e0277_not_iterator.rs`](../errors/e0277_not_iterator.rs) |
| [`E0277`](#e0277-在返回--的函数里使用-) | `?` 要把错误向上返回，所在函数的返回类型必须能装下这个错误 | 在 `fn main()` 或 `fn demo()` 里 `let n: i32 = s.parse()?;` | 把函数返回类型改成 `Result<(), E>`，或改用 `match`/`unwrap` | [`e0277_question_in_unit_fn.rs`](../errors/e0277_question_in_unit_fn.rs) |
| [`E0277`](#e0277-在返回-result-的函数里对-option-使用-) | `?` 不会自动把 None 变成某个 Err | `fn f(v: &[i32]) -> Result<i32, String> { let x = v.first()?; .. }` | `.ok_or("...")?`，让 Option 先变成 Result | [`e0277_question_option_in_result.rs`](../errors/e0277_question_option_in_result.rs) |
| [`E0277`](#e0277-rc-不能跨线程发送) | `thread::spawn` 要求闭包是 `Send`，而 `Rc` 的引用计数不是原子的 | `let rc = Rc::new(1); thread::spawn(move \|\| println!("{rc}"));` | 把 `Rc` 换成 `Arc` | [`e0277_rc_not_send.rs`](../errors/e0277_rc_not_send.rs) |
| [`E0277`](#e0277-refcell-不能被多线程共享) | `Arc<T>` 要求 `T: Sync` 才能 Send，而 RefCell 不是 Sync | `Arc<RefCell<i32>>` 被 `thread::spawn` 捕获 | `Arc<Mutex<i32>>` | [`e0277_refcell_not_sync.rs`](../errors/e0277_refcell_not_sync.rs) |
| [`E0277`](#e0277-把大小未知的类型放在栈上) | 参数/局部变量的类型必须在编译期知道大小（Sized） | `fn f(s: str)`、`let a: [i32] = ..` | 用引用 `&str`、`&[T]`，或装箱 `Box<str>` | [`e0277_sized_str.rs`](../errors/e0277_sized_str.rs) |
| [`E0277`](#e0277-对-f64-调用-sort) | f64 只有 `PartialOrd`（因为 NaN），没有全序 `Ord` | `let mut v = vec![2.0, 1.0]; v.sort();` | `v.sort_by(\|a, b\| a.total_cmp(b))` | [`e0277_sort_floats.rs`](../errors/e0277_sort_floats.rs) |
| [`E0277`](#e0277-用整数下标取字符串里的字符) | String/&str 不支持 `s[0]` | `s[0]` | `s.chars().nth(0)`、`s.as_bytes()[0]` 或切片 `&s[0..1]` | [`e0277_str_index.rs`](../errors/e0277_str_index.rs) |
| [`E0282`](#e0282-编译器无法推断类型) | 光有 `Vec::new()`，不知道里面装什么 | `let v = Vec::new();` 之后没有任何线索 | 标注类型 `Vec<i32>`，或 `Vec::<i32>::new()` | [`e0282_vec_new_unknown_type.rs`](../errors/e0282_vec_new_unknown_type.rs) |
| [`E0283`](#e0283-collect-不知道要收集成什么) | `collect`/`sum`/`parse` 是"返回类型多态"的方法，需要目标类型 | `let v = (0..3).collect();` | `let v: Vec<_> = ...` 或 `collect::<Vec<_>>()` | [`e0283_collect_needs_type.rs`](../errors/e0283_collect_needs_type.rs) |
| [`E0284`](#e0284-parse-不知道要解析成什么) | `"5".parse()` 的目标类型没有出现在任何地方 | `let n = "5".parse().unwrap();` | `let n: i32 = ...` 或 `parse::<i32>()` | [`e0284_parse_needs_type.rs`](../errors/e0284_parse_needs_type.rs) |
| [`E0308`](#e0308-泛型函数里返回了具体类型) | `T` 是调用者决定的类型，函数体不能擅自返回 i32 | `fn zero<T>() -> T { 0 }` | 加 `T: Default` 并返回 `T::default()` | [`e0308_generic_return.rs`](../errors/e0308_generic_return.rs) |
| [`E0308`](#e0308-if--else-两个分支类型不一致) | if 是表达式，两个分支必须产生同一种类型 | `if c { 1 } else { "no" }` | 统一类型，或用 enum/Option 表达"两种可能" | [`e0308_if_else_arms.rs`](../errors/e0308_if_else_arms.rs) |
| [`E0308`](#e0308-不同整数类型之间不会隐式转换) | i32 和 i64（以及 usize）是不同的类型 | `let b: i64 = a;`（a 是 i32） | `i64::from(a)`（无损）或 `a as i64` | [`e0308_integer_widths.rs`](../errors/e0308_integer_widths.rs) |
| [`E0308`](#e0308-把-optiont-当成-t-用) | 可能不存在的值被 `Option` 包住，必须先处理 None | `fn first(v: &[i32]) -> i32 { v.first() }` | `unwrap_or`、`?`、`match`、`if let` | [`e0308_option_vs_value.rs`](../errors/e0308_option_vs_value.rs) |
| [`E0308`](#e0308-末尾多了一个分号函数返回了-) | 带分号的是语句，值是 `()` | `fn add(a: i32, b: i32) -> i32 { a + b; }` | 去掉最后一个表达式后面的分号 | [`e0308_semicolon_returns_unit.rs`](../errors/e0308_semicolon_returns_unit.rs) |
| [`E0308`](#e0308-需要-string-却给了-str) | `&str`（借用的字符串切片）和 `String`（拥有的字符串）是两种类型 | `greet("bob")`，而参数是 `String` | `.to_string()` / `String::from` / `.into()`，或把参数改成 `&str` | [`e0308_string_vs_str.rs`](../errors/e0308_string_vs_str.rs) |
| [`E0310`](#e0310-泛型参数-t-可能活得不够久) | 要装进 `Box<dyn Trait>`（默认 'static）的泛型必须保证 `T: 'static` | `fn boxed<T: Debug>(x: T) -> Box<dyn Debug>` | 加上 `T: 'static`，或让 trait object 带生命周期 | [`e0310_param_may_not_live_long_enough.rs`](../errors/e0310_param_may_not_live_long_enough.rs) |
| [`E0369`](#e0369-自定义类型不能直接用--等运算符) | 运算符是 trait 的语法糖，类型没有实现对应 trait | `a == b`，其中类型没有 `PartialEq` | `#[derive(PartialEq)]`；`+` 则实现 `std::ops::Add` | [`e0369_binary_op_missing.rs`](../errors/e0369_binary_op_missing.rs) |
| [`E0369`](#e0369-泛型-t-不能直接相加) | 没有约束的 T 没有任何运算能力 | `fn add<T>(a: T, b: T) -> T { a + b }` | 加约束 `T: std::ops::Add<Output = T>` | [`e0369_generic_add.rs`](../errors/e0369_generic_add.rs) |
| [`E0373`](#e0373-闭包可能比它借用的变量活得更久) | 线程闭包默认借用环境，但线程可能比当前函数活得久 | `thread::spawn(\|\| println!("{v:?}"))`，v 是局部变量 | 闭包前加 `move` | [`e0373_closure_may_outlive.rs`](../errors/e0373_closure_may_outlive.rs) |
| [`E0381`](#e0381-使用了可能未初始化的变量) | 某条路径上变量还没赋值就被读取 | `let x: i32; if c { x = 1; } use(x)` | 保证每条分支都赋值，或给初始值 | [`e0381_uninitialized.rs`](../errors/e0381_uninitialized.rs) |
| [`E0382`](#e0382-for-循环吃掉了集合) | `for x in v` 会按值消耗 v | `for x in v { .. }` 之后再用 `v` | 遍历 `&v`（或 `v.iter()`） | [`e0382_for_consumes_vec.rs`](../errors/e0382_for_consumes_vec.rs) |
| [`E0382`](#e0382-match-把内部的值移走了) | 模式里的绑定按值取走了字段，整体变成"部分移动" | `match opt { Some(s) => .. }` 之后再用 `opt` | 匹配 `&opt`，或用 `opt.as_ref()` | [`e0382_match_moves_binding.rs`](../errors/e0382_match_moves_binding.rs) |
| [`E0382`](#e0382-在循环里把值移走) | 循环第一轮就把值移走了，第二轮没东西可用 | 在 `for`/`while` 里把 String、Vec 按值传给函数 | 函数参数改成 `&str`/`&[T]`，调用时传引用 | [`e0382_moved_in_loop.rs`](../errors/e0382_moved_in_loop.rs) |
| [`E0382`](#e0382-移进线程闭包后又在原线程使用) | `move` 闭包拿走了变量，外面就不能再用 | `thread::spawn(move \|\| ..v..); v.len()` | 先 clone 一份给线程，或用 `Arc` | [`e0382_thread_move.rs`](../errors/e0382_thread_move.rs) |
| [`E0382`](#e0382-值被移动后再使用) | 值已经被移走（move），原变量不能再用 | `let t = s;` 之后继续用 `s` | `.clone()`，或改成借用 `&s` | [`e0382_use_after_move.rs`](../errors/e0382_use_after_move.rs) |
| [`E0384`](#e0384-给不可变变量重复赋值) | 变量默认不可变，只能绑定一次 | `let x = 1; x = 2;` | 声明时加 `mut`，或用 shadowing（再写一次 `let`） | [`e0384_assign_twice.rs`](../errors/e0384_assign_twice.rs) |
| [`E0392`](#e0392-类型参数没有被使用) | 结构体声明了 `T` 却没有任何字段用到它 | `struct Wrapper<T> { n: i32 }` | 删掉 T，或用 `PhantomData<T>` 声明"逻辑上拥有 T" | [`e0392_unused_type_param.rs`](../errors/e0392_unused_type_param.rs) |
| [`E0403`](#e0403-泛型参数重名) | 同一个 `<...>` 里 T 出现了两次 | `fn f<T, T>(..)` | 换个名字 | [`e0403_duplicate_generic_param.rs`](../errors/e0403_duplicate_generic_param.rs) |
| [`E0404`](#e0404-impl--for-后面的名字不是-trait) | `impl X for Y` 里 X 必须是 trait | `impl Foo for Bar`，Foo 是结构体 | 把 Foo 声明成 trait | [`e0404_not_a_trait.rs`](../errors/e0404_not_a_trait.rs) |
| [`E0405`](#e0405-找不到这个-trait) | trait 名拼错或没有导入 | `T: Displey` | 改正拼写并 `use` | [`e0405_unknown_trait.rs`](../errors/e0405_unknown_trait.rs) |
| [`E0407`](#e0407-impl-里写了-trait-里没有的方法) | trait impl 块只能包含该 trait 声明过的项 | `impl A for S { fn b(&self) {} }`，而 A 没有 b | 把额外方法挪到 `impl S { .. }` | [`e0407_method_not_in_trait.rs`](../errors/e0407_method_not_in_trait.rs) |
| [`E0408`](#e0408--连接的模式里绑定的变量不一致) | or-pattern 的每个分支必须绑定相同的名字 | `E::A(x) \| E::B(y) => x` | 两边都叫 x | [`e0408_variable_not_bound_in_all_patterns.rs`](../errors/e0408_variable_not_bound_in_all_patterns.rs) |
| [`E0416`](#e0416-同一个模式里同一个名字绑定了两次) | 一个模式里每个绑定名必须唯一 | `let (a, a) = pair;` | 用不同的名字 | [`e0416_identifier_bound_twice.rs`](../errors/e0416_identifier_bound_twice.rs) |
| [`E0423`](#e0423-把有名字段的结构体当函数或值使用) | 具名字段结构体必须用 `P { x: 1 }` 构造 | `P(1)`，而 P 是 `struct P { x: i32 }` | `P { x: 1 }`，或改成元组结构体 | [`e0423_struct_called_as_function.rs`](../errors/e0423_struct_called_as_function.rs) |
| [`E0424`](#e0424-关联函数里使用了-self) | 参数列表里没有 self，函数体却用了 self | `fn get() -> i32 { self.n }` | 加上 `&self` 参数 | [`e0424_self_without_receiver.rs`](../errors/e0424_self_without_receiver.rs) |
| [`E0425`](#e0425-内联格式参数引用了不存在的变量) | `{name}` 会在当前作用域里找变量 name | `println!("{nme}")` | 改正变量名 | [`e0425_format_inline_unknown_ident.rs`](../errors/e0425_format_inline_unknown_ident.rs) |
| [`E0425`](#e0425-找不到这个类型名) | 类型名拼错、没导入或没定义 | `fn f(x: Strng)` | 修正拼写或 use | [`e0425_unknown_type.rs`](../errors/e0425_unknown_type.rs) |
| [`E0425`](#e0425-找不到这个变量或函数) | 名字拼错、作用域已结束，或根本没定义 | `cout + 1`，其实想写 `count` | 修正拼写/作用域 | [`e0425_unresolved_name.rs`](../errors/e0425_unresolved_name.rs) |
| [`E0426`](#e0426-breakcontinue-的标签不存在) | `break 'outer` 需要一个叫 'outer 的循环标签 | `loop { break 'outer; }` | 给外层循环加标签 `'outer: loop` | [`e0426_undeclared_label.rs`](../errors/e0426_undeclared_label.rs) |
| [`E0428`](#e0428-同一个作用域里重复定义同名项) | 类型/函数/trait 在同一命名空间里不能重名 | 两个 `struct A;` | 改名，或放进不同模块 | [`e0428_duplicate_definition.rs`](../errors/e0428_duplicate_definition.rs) |
| [`E0432`](#e0432-use-的路径不存在) | 导入的项不存在，或路径写错 | `use std::collections::HashMapp;` | 纠正路径/拼写 | [`e0432_unresolved_import.rs`](../errors/e0432_unresolved_import.rs) |
| [`E0433`](#e0433-路径的第一段无法解析) | 使用了没有导入的类型或模块名 | 没写 `use std::collections::HashMap` 就 `HashMap::new()` | 补上 use，或写全路径 | [`e0433_undeclared_type_or_module.rs`](../errors/e0433_undeclared_type_or_module.rs) |
| [`E0434`](#e0434-内部-fn-不能捕获外层变量) | 嵌套定义的 `fn` 不是闭包，看不到外层局部变量 | `let x = 1; fn inner() -> i32 { x }` | 改成闭包 `let inner = \|\| x;`，或把 x 作为参数传入 | [`e0434_fn_cannot_capture.rs`](../errors/e0434_fn_cannot_capture.rs) |
| [`E0435`](#e0435-数组长度必须是编译期常量) | `[0; n]` 里的 n 是运行期变量 | `let a = [0; n];` | 改用 `vec![0; n]` | [`e0435_non_constant_in_const.rs`](../errors/e0435_non_constant_in_const.rs) |
| [`E0437`](#e0437-impl-里多写了关联类型) | trait 没有声明这个关联类型 | `impl A for S { type X = i32; }` | 删掉，或先在 trait 里声明 | [`e0437_type_not_member_of_trait.rs`](../errors/e0437_type_not_member_of_trait.rs) |
| [`E0438`](#e0438-impl-里多写了关联常量) | trait 没有声明这个关联常量 | `impl A for S { const X: i32 = 1; }` | 删掉，或先在 trait 里声明 | [`e0438_const_not_member_of_trait.rs`](../errors/e0438_const_not_member_of_trait.rs) |
| [`E0449`](#e0449-trait-impl-里的方法不能写-pub) | trait 项的可见性由 trait 决定，impl 里不能再写 | `impl T for S { pub fn a(&self) {} }` | 删掉 `pub` | [`e0449_visibility_on_trait_impl.rs`](../errors/e0449_visibility_on_trait_impl.rs) |
| [`E0451`](#e0451-构造结构体时用到了私有字段) | 模块外不能用字面量初始化含私有字段的结构体 | `m::S { a: 1, b: 2 }`，b 是私有字段 | 提供公开的构造函数 `new` | [`e0451_private_field_in_literal.rs`](../errors/e0451_private_field_in_literal.rs) |
| [`E0499`](#e0499-同时存在两个可变借用) | 同一份数据同一时间只能有一个 `&mut` | `let r1 = &mut s; let r2 = &mut s;` 且 r1 之后还要用 | 缩短借用范围，让 r1 用完再借 r2 | [`e0499_two_mut_borrows.rs`](../errors/e0499_two_mut_borrows.rs) |
| [`E0499`](#e0499-同时可变借用-vec-的两个元素) | 编译器分不清 `v[0]` 和 `v[1]` 是不是同一块内存 | `let a = &mut v[0]; let b = &mut v[1];` | `split_at_mut`、`v.swap(i, j)`、`chunks_mut` | [`e0499_two_slice_elements.rs`](../errors/e0499_two_slice_elements.rs) |
| [`E0502`](#e0502-持有-hashmap-里的引用时又插入) | `get` 返回的引用借用了整张表，不能同时 insert | `let a = m.get("a").unwrap(); m.insert(..); use(a)` | 拷贝出值（`copied()`/`cloned()`），或用 entry API | [`e0502_hashmap_ref_then_insert.rs`](../errors/e0502_hashmap_ref_then_insert.rs) |
| [`E0502`](#e0502-持有引用时修改了集合) | 不可变借用还在用，却发起了可变借用 | `let first = &v[0]; v.push(4); use(first)` | 先拷贝出值，或让引用在 push 之前用完 | [`e0502_push_while_borrowed.rs`](../errors/e0502_push_while_borrowed.rs) |
| [`E0502`](#e0502-遍历时修改同一个集合) | for 循环持有不可变借用，循环体里却想可变借用 | `for x in &v { v.push(..) }` | 先收集要改的内容，循环后统一修改；或 `retain`/`drain` | [`e0502_push_while_iterating.rs`](../errors/e0502_push_while_iterating.rs) |
| [`E0502`](#e0502-遍历-self-的字段时调用-mut-self-方法) | 方法调用借用了整个 self，字段借用没有放过它 | `for x in self.items.iter() { self.add(*x); }` | 直接操作字段（不同字段可以同时借用），或先 clone/收集 | [`e0502_self_method_while_iterating.rs`](../errors/e0502_self_method_while_iterating.rs) |
| [`E0505`](#e0505-借用还活着时移走了值) | 有引用还要用，但被借用的值已经被移走 | `let r = &s; let t = s; println!("{r}");` | 先用完引用再移动，或改成 clone | [`e0505_move_out_while_borrowed.rs`](../errors/e0505_move_out_while_borrowed.rs) |
| [`E0506`](#e0506-给正被借用的变量赋值) | 变量被借用期间不能被覆盖 | `let r = &x; x = 6; use(r)` | 让引用先用完，再赋值 | [`e0506_assign_to_borrowed.rs`](../errors/e0506_assign_to_borrowed.rs) |
| [`E0507`](#e0507-不能从引用里把值搬出来) | 通过 `&self`/`&T` 拿到的数据只能借，不能搬走 | `fn name(&self) -> String { self.name }` | 返回 `&str`，或 `.clone()` | [`e0507_move_out_of_borrow.rs`](../errors/e0507_move_out_of_borrow.rs) |
| [`E0507`](#e0507-不能从-vec-下标里搬走元素) | `v[0]` 是借用出来的位置，非 Copy 类型不能直接取值 | `let first = v[0];` 元素是 String | `&v[0]`、`v[0].clone()` 或 `v.remove(0)` | [`e0507_move_out_of_vec_index.rs`](../errors/e0507_move_out_of_vec_index.rs) |
| [`E0509`](#e0509-不能从实现了-drop-的值里搬出字段) | 有析构函数的类型不允许被"拆开" | 给结构体写了 `impl Drop` 后，`g.name` 按值取出字段 | `std::mem::take(&mut g.name)` 或 `clone` | [`e0509_move_out_of_drop_type.rs`](../errors/e0509_move_out_of_drop_type.rs) |
| [`E0515`](#e0515-返回了指向局部变量的引用) | 函数结束时局部变量被销毁，返回的引用会悬空 | `fn f(s: &str) -> &str { let owned = s.to_uppercase(); &owned[..1] }` | 返回拥有所有权的值（`String`） | [`e0515_return_ref_to_local.rs`](../errors/e0515_return_ref_to_local.rs) |
| [`E0521`](#e0521-借来的数据逃出了函数) | 把函数参数里的引用送进了可能活得更久的线程 | `fn f(data: &[i32]) { thread::spawn(move \|\| use(data)); }` | 先拥有数据（`to_vec()`/`clone()`），或使用 `thread::scope` | [`e0521_borrowed_data_escapes.rs`](../errors/e0521_borrowed_data_escapes.rs) |
| [`E0525`](#e0525-闭包只能调用一次却被要求可以多次调用) | 闭包把捕获的值移走了（FnOnce），而函数要求 `Fn` | 把 `move \|\| drop(s)` 先存进变量 c，再 `call_twice(c)`，其中 `call_twice<F: Fn()>` | 放宽函数约束为 `FnOnce`，或让闭包不消耗捕获的值 | [`e0525_closure_fnonce_not_fn.rs`](../errors/e0525_closure_fnonce_not_fn.rs) |
| [`E0583`](#e0583-mod-声明找不到对应文件) | `mod foo;` 会去找 foo.rs 或 foo/mod.rs | `mod missing_module_file;` 但没有这个文件 | 创建文件，或把模块内容写成 `mod foo { .. }` | [`e0583_module_file_not_found.rs`](../errors/e0583_module_file_not_found.rs) |
| [`E0586`](#e0586-闭区间--缺少右端点) | `..=` 必须有结束值 | `&v[1..=]` | 写成 `1..` | [`e0586_inclusive_range_no_end.rs`](../errors/e0586_inclusive_range_no_end.rs) |
| [`E0592`](#e0592-固有方法重复定义) | 同一个类型上两个同名固有方法 | 两个 `impl S` 块里各有一个 `fn f` | 改名或合并 | [`e0592_duplicate_inherent_method.rs`](../errors/e0592_duplicate_inherent_method.rs) |
| [`E0593`](#e0593-闭包参数个数与调用方期望的不一致) | `map` 期望一个参数的闭包，给了两个 | `v.iter().map(\|a, b\| a + b)` | 参数个数对齐 | [`e0593_closure_arg_count.rs`](../errors/e0593_closure_arg_count.rs) |
| [`E0594`](#e0594-不能通过-arc-修改内部数据) | `Arc<T>` 只给共享引用，不给可变访问 | `let a = Arc::new(0); *a += 1;` | `Arc<Mutex<T>>` 或原子类型 | [`e0594_assign_through_arc.rs`](../errors/e0594_assign_through_arc.rs) |
| [`E0594`](#e0594-通过--引用给字段赋值) | 不能通过只读引用写字段 | `fn reset(p: &Point) { p.x = 0; }` | 参数改成 `&mut Point` | [`e0594_assign_through_shared_ref.rs`](../errors/e0594_assign_through_shared_ref.rs) |
| [`E0594`](#e0594-闭包里修改了没有-mut-的变量) | 闭包要改捕获的变量，变量本身也得是 `mut` | `let count = 0; let mut inc = \|\| count += 1;` | `let mut count` | [`e0594_closure_captures_immutable.rs`](../errors/e0594_closure_captures_immutable.rs) |
| [`E0596`](#e0596-对不可变变量调用了需要-mut-的方法) | 变量没写 `mut`，却要修改它 | `let v = Vec::new(); v.push(1);` | 声明处加 `mut` | [`e0596_borrow_immutable_as_mut.rs`](../errors/e0596_borrow_immutable_as_mut.rs) |
| [`E0596`](#e0596-通过--引用参数修改数据) | 参数是 `&T`（只读），不能当 `&mut T` 用 | `fn add(v: &Vec<i32>) { v.push(1); }` | 参数类型改成 `&mut Vec<i32>`，调用处写 `&mut v` | [`e0596_ref_param.rs`](../errors/e0596_ref_param.rs) |
| [`E0596`](#e0596-在-self-方法里修改字段) | `&self` 方法里不能改字段 | `fn push(&self, x: i32) { self.items.push(x); }` | 改成 `&mut self`（或把字段包进 `RefCell`/`Mutex`） | [`e0596_self_not_mut.rs`](../errors/e0596_self_not_mut.rs) |
| [`E0597`](#e0597-被借用的值在内层作用域里就销毁了) | 引用比它指向的变量活得更久 | `let r; { let x = 5; r = &x; } println!("{r}");` | 把被借用的变量声明放到外层 | [`e0597_inner_scope.rs`](../errors/e0597_inner_scope.rs) |
| [`E0599`](#e0599-泛型-t-上没有这个方法) | T 没有声明"能 to_string"，不能调用 to_string | `fn show<T>(x: T) -> String { x.to_string() }` | `T: Display`（或 `T: ToString`） | [`e0599_generic_method.rs`](../errors/e0599_generic_method.rs) |
| [`E0599`](#e0599-类型上没有这个方法) | 方法名拼错，或者这个类型根本没有该方法 | `v.length()` | 查文档：`v.len()` | [`e0599_method_not_found.rs`](../errors/e0599_method_not_found.rs) |
| [`E0599`](#e0599-枚举里没有这个变体) | `Color::Blue` 不存在 | 变体名拼错或忘了定义 | 改名或补上变体 | [`e0599_no_variant.rs`](../errors/e0599_no_variant.rs) |
| [`E0599`](#e0599-方法存在但泛型参数不满足它的约束) | `Vec<T>` 的 clone 要求 `T: Clone` | 对 `Vec<NoClone>` 调 `.clone()` | 给元素类型 derive Clone | [`e0599_trait_bounds_not_satisfied.rs`](../errors/e0599_trait_bounds_not_satisfied.rs) |
| [`E0599`](#e0599-方法来自一个没有引入作用域的-trait) | 要调用 trait 的方法，必须先把 trait `use` 进来 | 对 `Vec<u8>` 调 `write_all`，却没有 `use std::io::Write` | `use std::io::Write;` | [`e0599_trait_not_in_scope.rs`](../errors/e0599_trait_not_in_scope.rs) |
| [`E0603`](#e0603-访问了私有的函数类型) | 模块里的项默认私有 | `m::secret()`，而 secret 没有 pub | 在定义处加 `pub`（或 `pub(crate)`） | [`e0603_private_item.rs`](../errors/e0603_private_item.rs) |
| [`E0604`](#e0604-只有-u8-可以用-as-转成-char) | u32 → char 不一定是合法的 Unicode 标量值 | `x as char`，x 是 u32 | `char::from_u32(x)` 返回 `Option<char>` | [`e0604_cast_to_char.rs`](../errors/e0604_cast_to_char.rs) |
| [`E0605`](#e0605-非法的-as-转换) | `as` 只能在基础数值类型、指针等少数类型之间转换 | `s as i32`，s 是 String | 用 `parse`、`From`/`Into`、`TryFrom` | [`e0605_invalid_cast.rs`](../errors/e0605_invalid_cast.rs) |
| [`E0609`](#e0609-结构体没有这个字段) | 字段名拼错或不存在 | `p.y` | 改成存在的字段 | [`e0609_no_field.rs`](../errors/e0609_no_field.rs) |
| [`E0614`](#e0614-对不是指针的值解引用) | `*x` 只能用于引用、智能指针 | `fn f(x: u32) -> u32 { *x }` | 去掉 `*` | [`e0614_deref_non_pointer.rs`](../errors/e0614_deref_non_pointer.rs) |
| [`E0616`](#e0616-读取了私有字段) | 结构体字段默认私有，在模块外读不到 | `s.x`，x 没有 pub | 加 getter 方法，或把字段设为 pub | [`e0616_private_field_access.rs`](../errors/e0616_private_field_access.rs) |
| [`E0618`](#e0618-把不是函数的东西当函数调用) | 值后面写了 `()`，但它不是函数/闭包 | `let x = 1; x();` | 删掉括号，或确认变量是函数 | [`e0618_call_non_function.rs`](../errors/e0618_call_non_function.rs) |
| [`E0621`](#e0621-参数需要显式生命周期) | 返回值声明借自 'a，却返回了没有标 'a 的参数 | `fn pick<'a>(x: &'a i32, y: &i32) -> &'a i32`，某个分支返回 y | 给 y 也标上 `'a` | [`e0621_explicit_lifetime_required.rs`](../errors/e0621_explicit_lifetime_required.rs) |
| [`E0624`](#e0624-调用了私有方法) | impl 里的方法默认私有 | `s.hidden()`，方法没有 pub | 方法前加 `pub` | [`e0624_private_method.rs`](../errors/e0624_private_method.rs) |
| [`E0658`](#e0658-使用了尚未稳定的特性) | 该语法/API 只在 nightly 编译器中可用 | `type T = !;`（never 类型作为通用类型） | 换成稳定替代，如 `std::convert::Infallible` | [`e0658_unstable_feature.rs`](../errors/e0658_unstable_feature.rs) |
| [`E0689`](#e0689-对类型未定的数字字面量调用方法) | `2.0` 可能是 f32 也可能是 f64，编译器不替你决定 | `2.0.powi(2)` | 加后缀 `2.0_f64`，或标注变量类型 | [`e0689_ambiguous_numeric.rs`](../errors/e0689_ambiguous_numeric.rs) |
| [`E0716`](#e0716-临时值在语句结束时就被丢弃了) | 借用了一个只活到分号为止的临时值 | `let s = String::from("hi").as_str();` | 先把临时值绑定到变量 | [`e0716_temporary_dropped.rs`](../errors/e0716_temporary_dropped.rs) |
| [`E0728`](#e0728-在非-async-函数里使用-await) | `.await` 只能出现在 `async fn` 或 `async` 块里 | `fn run() -> i32 { fetch().await }` | 把外层函数也改成 `async fn` | [`e0728_await_outside_async.rs`](../errors/e0728_await_outside_async.rs) |
| [`E0733`](#e0733-async-函数递归需要装箱) | 递归的 async fn 生成的 Future 大小会无限膨胀 | `async fn fact(n) { n * fact(n - 1).await }` | 递归调用处用 `Box::pin(fact(n - 1)).await` | [`e0733_async_recursion.rs`](../errors/e0733_async_recursion.rs) |
| [`E0746`](#e0746-函数不能直接返回-dyn-trait) | 返回类型必须有确定大小；`dyn Trait` 没有 | `fn make() -> dyn Animal` | `Box<dyn Animal>` 或 `impl Animal` | [`e0746_return_dyn_trait.rs`](../errors/e0746_return_dyn_trait.rs) |
| [`E0782`](#e0782-trait-当类型用时必须写-dyn) | 2021 版起，`Box<Trait>` 必须写成 `Box<dyn Trait>` | `Box<Animal>` | 加 `dyn` | [`e0782_missing_dyn.rs`](../errors/e0782_missing_dyn.rs) |
| [`clippy::clone_on_copy`](#clippyclone_on_copy-对-copy-类型调用-clone) | Copy 类型直接用值即可 | `x.clone()`，x 是 i32 | 直接用 `x` | [`lint_clippy_clone_on_copy.rs`](../errors/lint_clippy_clone_on_copy.rs) |
| [`clippy::comparison_to_empty`](#clippycomparison_to_empty-与空字符串比较) | `s == ""` 应该写 `s.is_empty()` | `s == ""` | `s.is_empty()` | [`lint_clippy_comparison_to_empty.rs`](../errors/lint_clippy_comparison_to_empty.rs) |
| [`clippy::len_zero`](#clippylen_zero-用-len--0-判断空) | 请用 `is_empty()` | `v.len() == 0` | `v.is_empty()` | [`lint_clippy_len_zero.rs`](../errors/lint_clippy_len_zero.rs) |
| [`clippy::let_and_return`](#clippylet_and_return-先-let-再立刻返回) | `let x = expr; x` 可以直接写 `expr` | `let r = a + 1; r` | 直接返回表达式 | [`lint_clippy_let_and_return.rs`](../errors/lint_clippy_let_and_return.rs) |
| [`clippy::manual_map`](#clippymanual_map-手写了-optionmap) | `match o { Some(x) => Some(f(x)), None => None }` 就是 `o.map(f)` | 上面那个 match | `o.map(\|x\| x + 1)` | [`lint_clippy_manual_map.rs`](../errors/lint_clippy_manual_map.rs) |
| [`clippy::manual_range_contains`](#clippymanual_range_contains-手写区间判断) | `x >= 1 && x <= 10` 可以写成 `(1..=10).contains(&x)` | 上面那个条件 | `(1..=10).contains(&x)` | [`lint_clippy_manual_range_contains.rs`](../errors/lint_clippy_manual_range_contains.rs) |
| [`clippy::map_clone`](#clippymap_clone-用-map-手写了-cloned) | `.map(\|x\| x.clone())` 等价于 `.cloned()` | `v.iter().map(\|s\| s.clone())` | `.cloned()`（Copy 类型用 `.copied()`） | [`lint_clippy_map_clone.rs`](../errors/lint_clippy_map_clone.rs) |
| [`clippy::needless_bool`](#clippyneedless_bool-if-条件返回-truefalse) | `if c { true } else { false }` 就是 `c` | 上面那个 if | 直接返回条件 | [`lint_clippy_needless_bool.rs`](../errors/lint_clippy_needless_bool.rs) |
| [`clippy::needless_borrow`](#clippyneedless_borrow-多余的借用) | 本身已经是引用，再加一个 `&` 会被编译器自动解引用回去 | `g(&s)`，s 已经是 `&str` | `g(s)` | [`lint_clippy_needless_borrow.rs`](../errors/lint_clippy_needless_borrow.rs) |
| [`clippy::needless_lifetimes`](#clippyneedless_lifetimes-可以省略的生命周期标注) | 能被省略规则推断出来的生命周期不需要手写 | `fn f<'a>(x: &'a str) -> &'a str` | `fn f(x: &str) -> &str` | [`lint_clippy_needless_lifetimes.rs`](../errors/lint_clippy_needless_lifetimes.rs) |
| [`clippy::needless_range_loop`](#clippyneedless_range_loop-用下标遍历其实直接遍历元素即可) | `for i in 0..v.len()` 只用来取 `v[i]` | `for i in 0..v.len() { s += v[i]; }` | `for x in v` / `v.iter()` | [`lint_clippy_needless_range_loop.rs`](../errors/lint_clippy_needless_range_loop.rs) |
| [`clippy::needless_return`](#clippyneedless_return-函数末尾多余的-return) | Rust 函数最后一个表达式就是返回值 | `fn f() -> i32 { return 1; }` | 去掉 `return` 和分号 | [`lint_clippy_needless_return.rs`](../errors/lint_clippy_needless_return.rs) |
| [`clippy::new_without_default`](#clippynew_without_default-有无参-new-却没有-default) | 标准库约定：无参构造应同时实现 `Default` | `impl S { pub fn new() -> S }` | `#[derive(Default)]` 或手写 `impl Default` | [`lint_clippy_new_without_default.rs`](../errors/lint_clippy_new_without_default.rs) |
| [`clippy::ptr_arg`](#clippyptr_arg-参数用了-vect--string) | 函数只读时，参数应该是 `&[T]` / `&str` | `fn len(v: &Vec<i32>)` | `&[i32]`、`&str`、`&Path` | [`lint_clippy_ptr_arg.rs`](../errors/lint_clippy_ptr_arg.rs) |
| [`clippy::redundant_clone`](#clippyredundant_clone-多余的-clone) | 克隆后原值再也没有被使用，直接移动即可 | `let t = s.clone();`，s 之后不再使用 | 去掉 `.clone()` | [`lint_clippy_redundant_clone.rs`](../errors/lint_clippy_redundant_clone.rs) |
| [`clippy::redundant_closure`](#clippyredundant_closure-多余的闭包) | `\|x\| f(x)` 就是 `f` | `.map(\|x\| double(x))` | `.map(double)` | [`lint_clippy_redundant_closure.rs`](../errors/lint_clippy_redundant_closure.rs) |
| [`clippy::redundant_field_names`](#clippyredundant_field_names-字段名与变量名相同却写了两遍) | `P { x: x }` 可以简写成 `P { x }` | 上面那个初始化 | 字段初始化简写 | [`lint_clippy_redundant_field_names.rs`](../errors/lint_clippy_redundant_field_names.rs) |
| [`clippy::single_match`](#clippysingle_match-只关心一个分支的-match) | 只匹配一种情况，其余什么都不做，用 `if let` 更简洁 | `match o { Some(x) => .., _ => () }` | `if let Some(x) = o { .. }` | [`lint_clippy_single_match.rs`](../errors/lint_clippy_single_match.rs) |
| [`clippy::unwrap_or_default`](#clippyunwrap_or_default-用-unwrap_or_elsetnew-代替-unwrap_or_default) | 默认值就是 `Default::default()` | `o.unwrap_or_else(String::new)` | `o.unwrap_or_default()` | [`lint_clippy_unwrap_or_default.rs`](../errors/lint_clippy_unwrap_or_default.rs) |
| [`clippy::useless_vec`](#clippyuseless_vec-用-vec-创建了其实可以是数组的东西) | 大小固定且不需要增长时，数组 `[..]` 就够，不用堆分配 | `let v = vec![1, 2, 3]; v.iter().sum()` | `let v = [1, 2, 3];` | [`lint_clippy_useless_vec.rs`](../errors/lint_clippy_useless_vec.rs) |
| [`dead_code`](#dead_code-函数字段从未被使用) | 私有项没有任何地方用到它 | `fn helper() {}` 没有人调用 | 删掉，或用起来，或标成 `pub`（库） | [`lint_dead_code.rs`](../errors/lint_dead_code.rs) |
| [`dropping_copy_types`](#dropping_copy_types-对-copy-类型调用-drop) | Copy 类型的 drop 只是销毁一份拷贝，什么也不会发生 | `drop(n)`，n 是 i32 | 删掉这行 | [`lint_dropping_copy_types.rs`](../errors/lint_dropping_copy_types.rs) |
| [`mismatched_lifetime_syntaxes`](#mismatched_lifetime_syntaxes-生命周期写法前后不一致) | 参数里用了省略的引用，返回类型里隐藏了生命周期，读者看不出关联 | `fn f(s: &str) -> std::str::Chars` | 写成 `Chars<'_>` | [`lint_mismatched_lifetime_syntaxes.rs`](../errors/lint_mismatched_lifetime_syntaxes.rs) |
| [`non_camel_case_types`](#non_camel_case_types-类型名不是-uppercamelcase) | 结构体、枚举、trait 的名字应当 UpperCamelCase | `struct my_type;` | 改成 `MyType` | [`lint_non_camel_case_types.rs`](../errors/lint_non_camel_case_types.rs) |
| [`non_snake_case`](#non_snake_case-函数变量名不是-snake_case) | Rust 的约定：函数、变量、模块用 snake_case | `fn MyFunc()` | 改成 `my_func` | [`lint_non_snake_case.rs`](../errors/lint_non_snake_case.rs) |
| [`无错误码`](#无错误码-字面量超出类型范围) | deny 级 lint：`256` 装不进 u8 | `fn f() -> u8 { 256 }` | 用更大的类型，或改值 | [`lint_overflowing_literals.rs`](../errors/lint_overflowing_literals.rs) |
| [`无错误码`](#无错误码-编译期就能确定会越界) | deny 级 lint：对定长数组用常量下标越界 | `let a = [1, 2, 3]; a[5]` | 改下标，或用 `get(5)` 返回 Option | [`lint_unconditional_panic.rs`](../errors/lint_unconditional_panic.rs) |
| [`unreachable_code`](#unreachable_code-永远执行不到的代码) | `return`/`panic!`/`break` 之后的语句不会执行 | `return 1; println!("never");` | 删掉 return 之后的代码 | [`lint_unreachable_code.rs`](../errors/lint_unreachable_code.rs) |
| [`unsafe_op_in_unsafe_fn`](#unsafe_op_in_unsafe_fn-unsafe-fn-的函数体不再自动是-unsafe-块) | 2024 版起，`unsafe fn` 里的 unsafe 操作也要显式写 `unsafe { }` | `pub unsafe fn f(p: *const i32) -> i32 { *p }` | 函数体里用 `unsafe { }` 包住真正危险的那一行 | [`lint_unsafe_op_in_unsafe_fn.rs`](../errors/lint_unsafe_op_in_unsafe_fn.rs) |
| [`unused_assignments`](#unused_assignments-赋的值从未被读取) | 变量被赋值后，在被读取之前又被覆盖 | `let mut x = 1; x = 2; x` | 删掉无用的赋值 | [`lint_unused_assignments.rs`](../errors/lint_unused_assignments.rs) |
| [`unused_imports`](#unused_imports-导入了但没有使用) | `use` 的名字没有被用到 | `use std::collections::HashMap;` 但没用 | 删掉这行 | [`lint_unused_imports.rs`](../errors/lint_unused_imports.rs) |
| [`unused_must_use`](#unused_must_use-忽略了必须处理的返回值result) | `Result` 被标记为 `#[must_use]`，丢掉它会收到警告 | `"5".parse::<i32>();` | `?`、`unwrap`、`match`，或有意忽略时写 `let _ = ..` | [`lint_unused_must_use.rs`](../errors/lint_unused_must_use.rs) |
| [`unused_must_use`](#unused_must_use-调用了-async-函数却没有-await) | Future 是惰性的，不 await 就不会运行 | `async fn b() { a(); }` | `a().await` | [`lint_unused_must_use_future.rs`](../errors/lint_unused_must_use_future.rs) |
| [`unused_mut`](#unused_mut-声明了-mut-却没有修改) | 变量标成了可变，但从未被修改 | `let mut x = 5;` 之后只读 | 删掉 `mut` | [`lint_unused_mut.rs`](../errors/lint_unused_mut.rs) |
| [`unused_parens`](#unused_parens-多余的括号) | `if (cond)` 的括号在 Rust 里是多余的 | `if (x > 1) { }` | 去掉括号 | [`lint_unused_parens.rs`](../errors/lint_unused_parens.rs) |
| [`unused_variables`](#unused_variables-变量从未被使用) | 声明了变量但没有读取过 | `let doubled = a * 2; a` | 用上它，或改名 `_doubled`，或删掉 | [`lint_unused_variables.rs`](../errors/lint_unused_variables.rs) |
| [`while_true`](#while_true-用-while-true-代替-loop) | 无限循环请写 `loop` | `while true { .. }` | 改成 `loop { .. }` | [`lint_while_true.rs`](../errors/lint_while_true.rs) |
| [`无错误码`](#无错误码-缺少分号) | 语句之间需要分号 | `let a = 1 let b = 2;` | 补上 `;` | [`msg_expected_semicolon.rs`](../errors/msg_expected_semicolon.rs) |
| [`无错误码`](#无错误码-格式化字符串的占位符比参数多) | `{}` 的个数必须与参数个数一致 | `println!("{} {}", 1)` | 补上参数，或删掉多余的 `{}` | [`msg_format_missing_arg.rs`](../errors/msg_format_missing_arg.rs) |
| [`无错误码`](#无错误码-println-的第一个参数必须是字符串字面量) | 格式字符串要在编译期检查，不能是变量 | `println!(s)` | `println!("{s}")` | [`msg_format_not_literal.rs`](../errors/msg_format_not_literal.rs) |
| [`无错误码`](#无错误码-把关键字当变量名) | `type`、`match`、`fn` 等是保留字 | `let type = 1;` | 换名字，或用原始标识符 `r#type` | [`msg_keyword_as_identifier.rs`](../errors/msg_keyword_as_identifier.rs) |
| [`无错误码`](#无错误码-lifetime-may-not-live-long-enough) | 两个生命周期之间缺少"谁比谁长"的约束 | `fn pick<'a, 'b>(x: &'a str, y: &'b str) -> &'a str` 返回 y | 加约束 `'b: 'a`，或统一用同一个生命周期 | [`msg_lifetime_may_not_live_long_enough.rs`](../errors/msg_lifetime_may_not_live_long_enough.rs) |
| [`无错误码`](#无错误码-宏调用与所有规则都不匹配) | `macro_rules!` 的每一条规则都像一个 match 分支，传入的 token 不匹配就报错 | `add!(1)`，规则要求两个参数 | 按宏规则传参，或给宏加一条规则 | [`msg_macro_no_rules_matched.rs`](../errors/msg_macro_no_rules_matched.rs) |
| [`无错误码`](#无错误码-找不到这个宏) | 宏名拼错、没导入，或 `macro_rules!` 写在使用之后 | 用了 `my_macro!()` 却没有定义 | 把 `macro_rules!` 定义放到使用位置之前 | [`msg_macro_not_found.rs`](../errors/msg_macro_not_found.rs) |
| [`无错误码`](#无错误码-2024-版对-static-mut-创建引用是硬错误) | 对 `static mut` 调用方法会隐式创建 `&mut`，2024 版起这条 lint 默认 deny | `unsafe { V.push(1); }`，V 是 static mut Vec | `static V: Mutex<Vec<i32>>` | [`msg_static_mut_refs.rs`](../errors/msg_static_mut_refs.rs) |
| [`无错误码`](#无错误码-括号没有闭合) | `{`、`(`、`[` 数量不匹配 | 函数少写一个 `}` | 补齐括号 | [`msg_unclosed_delimiter.rs`](../errors/msg_unclosed_delimiter.rs) |
| [`无错误码`](#无错误码-2024-版-no_mangle-属性必须写成-unsafe) | `#[no_mangle]` 可能造成符号冲突，被标成 unsafe 属性 | `#[no_mangle] pub extern "C" fn f() {}` | `#[unsafe(no_mangle)]` | [`msg_unsafe_attribute.rs`](../errors/msg_unsafe_attribute.rs) |
| [`无错误码`](#无错误码-2024-版-extern-块必须写-unsafe) | `extern "C" { }` 改为 `unsafe extern "C" { }` | `extern "C" { pub fn abs(x: i32) -> i32; }` | `unsafe extern "C" { pub safe fn abs(..); }` | [`msg_unsafe_extern_block.rs`](../errors/msg_unsafe_extern_block.rs) |

## 分类：所有权（move / Copy / Drop）

所有权错误的共同点：**同一个值同时有两个主人，或者主人已经把值交出去了**。看到 E0382/E0505/E0507，先问：这个值现在归谁？

### E0040 手动调用了 drop 方法

**一句话**：不能显式调用 `Drop::drop`。 **常见触发**：`r.drop();`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0040]: explicit use of destructor method
  --> errors/e0040_explicit_drop_call.rs:21:7
   |
21 |     r.drop();
   |       ^^^^ explicit destructor calls not allowed
   |
help: consider using `drop` function
   |
21 -     r.drop();
21 +     drop(r);
   |
```

**编译器在说什么**："explicit use of destructor method"，label: "explicit destructor calls not allowed"，help: "consider using `drop` function"，并直接给出替换成 `drop(r)` 的补丁。

**常见的错误直觉**：想"提前释放"资源，把 C++ 的析构调用习惯带了过来。

**地道修法**：`drop(r)` 本质上就是一个按值接收参数的空函数：值被移进去，函数结束时被销毁。

出错的代码：

```rust,compile_fail,E0040
pub struct Res;

impl Drop for Res {
    fn drop(&mut self) {}
}

pub fn demo() {
    let r = Res;
    r.drop();
}

fn main() {}
```

修好之后：

```rust
pub struct Res;

impl Drop for Res {
    fn drop(&mut self) {}
}

pub fn demo() {
    let r = Res;
    drop(r);
}

fn main() {}
```

示例文件：[`errors/e0040_explicit_drop_call.rs`](../errors/e0040_explicit_drop_call.rs) ｜ 修复版：[`errors/fixed/e0040_explicit_drop_call.rs`](../errors/fixed/e0040_explicit_drop_call.rs)

### E0204 含非 Copy 字段的类型不能 derive Copy

**一句话**：Copy 要求每个字段本身都是 Copy。 **常见触发**：`#[derive(Clone, Copy)]` 的结构体里有 String/Vec。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0204]: the trait `Copy` cannot be implemented for this type
  --> errors/e0204_copy_non_copy_field.rs:14:12
   |
13 | #[derive(Clone, Copy)]
   |                 ---- in this derive macro expansion
14 | pub struct Person {
   |            ^^^^^^
15 |     pub name: String,
   |     ---------------- this field does not implement `Copy`
```

**编译器在说什么**："the trait `Copy` cannot be implemented for this type"，label 指向字段 `name: String`："this field does not implement `Copy`"。

**常见的错误直觉**：想用 Copy 来省掉 clone 的书写。

**地道修法**：保留 `Clone`，需要拷贝时显式 `.clone()`；若数据很小且全是数字，可以把字段换成 `Copy` 类型（如 `&'static str`）。

出错的代码：

```rust,compile_fail,E0204
#[derive(Clone, Copy)]
pub struct Person {
    pub name: String,
    pub age: u32,
}

fn main() {}
```

修好之后：

```rust
#[derive(Clone)]
pub struct Person {
    pub name: String,
    pub age: u32,
}

fn main() {}
```

示例文件：[`errors/e0204_copy_non_copy_field.rs`](../errors/e0204_copy_non_copy_field.rs) ｜ 修复版：[`errors/fixed/e0204_copy_non_copy_field.rs`](../errors/fixed/e0204_copy_non_copy_field.rs)

### E0381 使用了可能未初始化的变量

**一句话**：某条路径上变量还没赋值就被读取。 **常见触发**：`let x: i32; if c { x = 1; } use(x)`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0381]: used binding `x` is possibly-uninitialized
  --> errors/e0381_uninitialized.rs:18:5
   |
14 |     let x: i32;
   |         - binding declared here but left uninitialized
15 |     if flag {
   |        ---- if this `if` condition is `false`, `x` is not initialized
16 |         x = 1;
17 |     }
   |      - an `else` arm might be missing here, initializing `x`
18 |     x
   |     ^ `x` used here but it is possibly-uninitialized
```

**编译器在说什么**：`x` 在 `if` 不成立的路径上从未赋值，却在最后被使用。

**常见的错误直觉**：以为未初始化的变量会是 0 或 null（C 里是垃圾值，Go 里是零值）。

**地道修法**：补上 `else`，或者把整个 if 写成表达式 `let x = if c { 1 } else { 0 };`。

出错的代码：

```rust,compile_fail,E0381
pub fn demo(flag: bool) -> i32 {
    let x: i32;
    if flag {
        x = 1;
    }
    x
}

fn main() {}
```

修好之后：

```rust
pub fn demo(flag: bool) -> i32 {
    let x = if flag { 1 } else { 0 };
    x
}

fn main() {}
```

示例文件：[`errors/e0381_uninitialized.rs`](../errors/e0381_uninitialized.rs) ｜ 修复版：[`errors/fixed/e0381_uninitialized.rs`](../errors/fixed/e0381_uninitialized.rs)

### E0382 for 循环吃掉了集合

**一句话**：`for x in v` 会按值消耗 v。 **常见触发**：`for x in v { .. }` 之后再用 `v`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0382]: borrow of moved value: `v`
   --> errors/e0382_for_consumes_vec.rs:18:5
    |
 14 |     let v = vec![1, 2, 3];
    |         - move occurs because `v` has type `Vec<i32>`, which does not implement the `Copy` trait
 15 |     for x in v {
    |              - `v` moved due to this implicit call to `.into_iter()`
...
 18 |     v.len()
    |     ^ value borrowed here after move
    |
   = (后面还有一段指向标准库源码的 help/note，这里省略)
```

**编译器在说什么**：`v` 被 `into_iter` 移动了，help 里甚至明确写了 "`v` moved due to this implicit call to `.into_iter()`"。

**常见的错误直觉**：以为 for 只是"看一遍"。

**地道修法**：只读遍历写 `for x in &v`；要改元素写 `for x in &mut v`。

出错的代码：

```rust,compile_fail,E0382
pub fn demo() -> usize {
    let v = vec![1, 2, 3];
    for x in v {
        println!("{x}");
    }
    v.len()
}

fn main() {}
```

修好之后：

```rust
pub fn demo() -> usize {
    let v = vec![1, 2, 3];
    for x in &v {
        println!("{x}");
    }
    v.len()
}

fn main() {}
```

> 🧠 对比：Python 的 for 不会消耗列表；Rust 的 `for x in v` 更像 C++ 里对 v 做了 `std::move`。

示例文件：[`errors/e0382_for_consumes_vec.rs`](../errors/e0382_for_consumes_vec.rs) ｜ 修复版：[`errors/fixed/e0382_for_consumes_vec.rs`](../errors/fixed/e0382_for_consumes_vec.rs)

### E0382 match 把内部的值移走了

**一句话**：模式里的绑定按值取走了字段，整体变成"部分移动"。 **常见触发**：`match opt { Some(s) => .. }` 之后再用 `opt`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0382]: borrow of partially moved value: `opt`
  --> errors/e0382_match_moves_binding.rs:19:16
   |
16 |         Some(s) => println!("{s}"),
   |              - value partially moved here
...
19 |     println!("{opt:?}");
   |                ^^^ value borrowed here after partial move
   |
   = note: partial move occurs because value has type `String`, which does not implement the `Copy` trait
help: borrow this binding in the pattern to avoid moving the value
   |
16 |         Some(ref s) => println!("{s}"),
   |              +++
```

**编译器在说什么**：错误写着 `opt` 的一部分（`Some` 里的 String）已经在 match 里被移动，所以后面不能再借用整个 `opt`。

**常见的错误直觉**：以为 match 只是"看一眼"。

**地道修法**：`match &opt`（现代 Rust 的默认绑定模式会让 s 变成 `&String`）；或 `if let Some(s) = opt.as_ref()`。

出错的代码：

```rust,compile_fail,E0382
pub fn demo() {
    let opt = Some(String::from("hi"));
    match opt {
        Some(s) => println!("{s}"),
        None => {}
    }
    println!("{opt:?}");
}

fn main() {}
```

修好之后：

```rust
pub fn demo() {
    let opt = Some(String::from("hi"));
    match &opt {
        Some(s) => println!("{s}"),
        None => {}
    }
    println!("{opt:?}");
}

fn main() {}
```

示例文件：[`errors/e0382_match_moves_binding.rs`](../errors/e0382_match_moves_binding.rs) ｜ 修复版：[`errors/fixed/e0382_match_moves_binding.rs`](../errors/fixed/e0382_match_moves_binding.rs)

### E0382 在循环里把值移走

**一句话**：循环第一轮就把值移走了，第二轮没东西可用。 **常见触发**：在 `for`/`while` 里把 String、Vec 按值传给函数。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0382]: use of moved value: `name`
  --> errors/e0382_moved_in_loop.rs:21:26
   |
18 |     let name = String::from("rust");
   |         ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
19 |     let mut total = 0;
20 |     for _ in 0..3 {
   |     ------------- inside of this loop
21 |         total += consume(name);
   |                          ^^^^ value moved here, in previous iteration of loop
   |
note: consider changing this parameter type in function `consume` to borrow instead if owning the value isn't necessary
  --> errors/e0382_moved_in_loop.rs:13:15
   |
13 | fn consume(s: String) -> usize {
   |    -------    ^^^^^^ this parameter takes ownership of the value
   |    |
   |    in this function
help: consider cloning the value if the performance cost is acceptable
   |
21 |         total += consume(name.clone());
   |                              ++++++++
```

**编译器在说什么**：`value moved here, in previous iteration of loop`：第 N 轮把 name 移进了 consume，第 N+1 轮又要用它。

**常见的错误直觉**：以为函数调用会自动"借一下"。

**地道修法**：函数只是读数据，就收 `&str`；确实要每轮一份新数据才 clone。

出错的代码：

```rust,compile_fail,E0382
fn consume(s: String) -> usize {
    s.len()
}

pub fn demo() -> usize {
    let name = String::from("rust");
    let mut total = 0;
    for _ in 0..3 {
        total += consume(name);
    }
    total
}

fn main() {}
```

修好之后：

```rust
fn consume(s: &str) -> usize {
    s.len()
}

pub fn demo() -> usize {
    let name = String::from("rust");
    let mut total = 0;
    for _ in 0..3 {
        total += consume(&name);
    }
    total
}

fn main() {}
```

示例文件：[`errors/e0382_moved_in_loop.rs`](../errors/e0382_moved_in_loop.rs) ｜ 修复版：[`errors/fixed/e0382_moved_in_loop.rs`](../errors/fixed/e0382_moved_in_loop.rs)

### E0382 值被移动后再使用

**一句话**：值已经被移走（move），原变量不能再用。 **常见触发**：`let t = s;` 之后继续用 `s`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0382]: borrow of moved value: `s`
  --> errors/e0382_use_after_move.rs:17:16
   |
15 |     let s = String::from("hello");
   |         - move occurs because `s` has type `String`, which does not implement the `Copy` trait
16 |     let t = s;
   |             - value moved here
17 |     println!("{s} {t}");
   |                ^ value borrowed here after move
   |
help: consider cloning the value if the performance cost is acceptable
   |
16 |     let t = s.clone();
   |              ++++++++
```

**编译器在说什么**：报错指向 `println!` 里的 `s`，说明 `s` 的值已经被移动进了 `t`。

**常见的错误直觉**：以为 `let t = s;` 像 Java/Python 那样只是多了一个名字指向同一个对象。

**地道修法**：真的需要两份数据就 `.clone()`；只是想读就借用 `let t = &s;`；之后不再用 s 就别管它。

出错的代码：

```rust,compile_fail,E0382
pub fn demo() {
    let s = String::from("hello");
    let t = s;
    println!("{s} {t}");
}

fn main() {}
```

修好之后：

```rust
pub fn demo() {
    let s = String::from("hello");
    let t = s.clone();
    println!("{s} {t}");
}

fn main() {}
```

> 🧠 对比：Swift 的 String 是值类型，赋值会（逻辑上）拷贝；Python/Java 赋值只是复制引用。Rust 是"移动"：搬过去，原处作废。

示例文件：[`errors/e0382_use_after_move.rs`](../errors/e0382_use_after_move.rs) ｜ 修复版：[`errors/fixed/e0382_use_after_move.rs`](../errors/fixed/e0382_use_after_move.rs)

### E0384 给不可变变量重复赋值

**一句话**：变量默认不可变，只能绑定一次。 **常见触发**：`let x = 1; x = 2;`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0384]: cannot assign twice to immutable variable `x`
  --> errors/e0384_assign_twice.rs:15:5
   |
14 |     let x = 1;
   |         - first assignment to `x`
15 |     x = 2;
   |     ^^^^^ cannot assign twice to immutable variable
   |
help: consider making this binding mutable
   |
14 |     let mut x = 1;
   |         +++
```

**编译器在说什么**："cannot assign twice to immutable variable `x`"，help 建议把声明改成 `let mut x`。

**常见的错误直觉**：从 JS 的 `let`/Java 的非 final 局部变量带来的习惯。

**地道修法**：真的要变就 `let mut x`；只是换个值/类型就 shadowing：`let x = 2;`。

出错的代码：

```rust,compile_fail,E0384
pub fn demo() -> i32 {
    let x = 1;
    x = 2;
    x
}

fn main() {}
```

修好之后：

```rust
pub fn demo() -> i32 {
    let mut x = 1;
    x += 1;
    x
}

fn main() {}
```

> 🧠 对比：Swift 的 `let`/`var` 完全对应 Rust 的 `let`/`let mut`；Rust 额外允许用同名 `let` 重新绑定（shadowing）。

示例文件：[`errors/e0384_assign_twice.rs`](../errors/e0384_assign_twice.rs) ｜ 修复版：[`errors/fixed/e0384_assign_twice.rs`](../errors/fixed/e0384_assign_twice.rs)

### E0505 借用还活着时移走了值

**一句话**：有引用还要用，但被借用的值已经被移走。 **常见触发**：`let r = &s; let t = s; println!("{r}");`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0505]: cannot move out of `s` because it is borrowed
  --> errors/e0505_move_out_while_borrowed.rs:16:13
   |
14 |     let s = String::from("hi");
   |         - binding `s` declared here
15 |     let r = &s;
   |             -- borrow of `s` occurs here
16 |     let t = s;
   |             ^ move out of `s` occurs here
17 |     println!("{r} {t}");
   |                - borrow later used here
   |
help: consider cloning the value if the performance cost is acceptable
   |
15 |     let r = &s.clone();
   |               ++++++++
```

**编译器在说什么**：移动 `s` 的那一行和之后仍在使用借用 `r` 的那一行重叠了，编译器把两处都标了出来。

**常见的错误直觉**：以为"移动"只是改个名字，原来的地址还在。

**地道修法**：调整顺序，让 r 的最后一次使用早于移动；或者让 r 持有克隆出来的数据。

出错的代码：

```rust,compile_fail,E0505
pub fn demo() {
    let s = String::from("hi");
    let r = &s;
    let t = s;
    println!("{r} {t}");
}

fn main() {}
```

修好之后：

```rust
pub fn demo() {
    let s = String::from("hi");
    let r = &s;
    println!("{r}");
    let t = s;
    println!("{t}");
}

fn main() {}
```

示例文件：[`errors/e0505_move_out_while_borrowed.rs`](../errors/e0505_move_out_while_borrowed.rs) ｜ 修复版：[`errors/fixed/e0505_move_out_while_borrowed.rs`](../errors/fixed/e0505_move_out_while_borrowed.rs)

### E0507 不能从引用里把值搬出来

**一句话**：通过 `&self`/`&T` 拿到的数据只能借，不能搬走。 **常见触发**：`fn name(&self) -> String { self.name }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0507]: cannot move out of `self.name` which is behind a shared reference
  --> errors/e0507_move_out_of_borrow.rs:19:9
   |
19 |         self.name
   |         ^^^^^^^^^ move occurs because `self.name` has type `String`, which does not implement the `Copy` trait
   |
help: consider cloning the value if the performance cost is acceptable
   |
19 |         self.name.clone()
   |                  ++++++++
```

**编译器在说什么**："cannot move out of `self.name` which is behind a shared reference"：self 是共享引用，里面的 String 不是 Copy，不能按值取出。

**常见的错误直觉**：在 GC 语言里读字段永远是读引用，没有"搬走"这回事。

**地道修法**：能借就返回引用 `&str`；调用者需要独立所有权就 `.clone()`；需要"拿走并留下空值"用 `std::mem::take`。

出错的代码：

```rust,compile_fail,E0507
pub struct User {
    pub name: String,
}

impl User {
    pub fn name(&self) -> String {
        self.name
    }
}

fn main() {}
```

修好之后：

```rust
pub struct User {
    pub name: String,
}

impl User {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn name_owned(&self) -> String {
        self.name.clone()
    }
}

fn main() {}
```

示例文件：[`errors/e0507_move_out_of_borrow.rs`](../errors/e0507_move_out_of_borrow.rs) ｜ 修复版：[`errors/fixed/e0507_move_out_of_borrow.rs`](../errors/fixed/e0507_move_out_of_borrow.rs)

### E0507 不能从 Vec 下标里搬走元素

**一句话**：`v[0]` 是借用出来的位置，非 Copy 类型不能直接取值。 **常见触发**：`let first = v[0];` 元素是 String。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0507]: cannot move out of index of `Vec<String>`
  --> errors/e0507_move_out_of_vec_index.rs:15:17
   |
15 |     let first = v[0];
   |                 ^^^^ move occurs because value has type `String`, which does not implement the `Copy` trait
   |
help: consider borrowing here
   |
15 |     let first = &v[0];
   |                 +
help: consider cloning the value if the performance cost is acceptable
   |
15 |     let first = v[0].clone();
   |                     ++++++++
```

**编译器在说什么**："cannot move out of index of `Vec<String>`"，help 建议 borrow 或 clone。

**常见的错误直觉**：以为下标取值总能得到一份拷贝（对 i32 确实如此）。

**地道修法**：只读用 `&v[0]`；要一份拷贝用 `.clone()`；要真的取走用 `v.remove(0)`、`swap_remove`、`std::mem::take(&mut v[0])`。

出错的代码：

```rust,compile_fail,E0507
pub fn demo() {
    let v = vec![String::from("a"), String::from("b")];
    let first = v[0];
    println!("{first}");
}

fn main() {}
```

修好之后：

```rust
pub fn demo() {
    let v = vec![String::from("a"), String::from("b")];
    let first = &v[0];
    println!("{first}");
}

fn main() {}
```

示例文件：[`errors/e0507_move_out_of_vec_index.rs`](../errors/e0507_move_out_of_vec_index.rs) ｜ 修复版：[`errors/fixed/e0507_move_out_of_vec_index.rs`](../errors/fixed/e0507_move_out_of_vec_index.rs)

### E0509 不能从实现了 Drop 的值里搬出字段

**一句话**：有析构函数的类型不允许被"拆开"。 **常见触发**：给结构体写了 `impl Drop` 后，`g.name` 按值取出字段。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0509]: cannot move out of type `Guard`, which implements the `Drop` trait
  --> errors/e0509_move_out_of_drop_type.rs:22:5
   |
22 |     g.name
   |     ^^^^^^
   |     |
   |     cannot move out of here
   |     move occurs because `g.name` has type `String`, which does not implement the `Copy` trait
   |
help: consider cloning the value if the performance cost is acceptable
   |
22 |     g.name.clone()
   |           ++++++++
```

**编译器在说什么**："cannot move out of type `Guard`, which implements the `Drop` trait"。

**常见的错误直觉**：以为解构结构体永远可以（没有 Drop 时确实可以）。

**地道修法**：用 `mem::take`/`mem::replace`/`Option::take` 把字段换成一个默认值再拿走。

出错的代码：

```rust,compile_fail,E0509
pub struct Guard {
    pub name: String,
}

impl Drop for Guard {
    fn drop(&mut self) {}
}

pub fn into_name(g: Guard) -> String {
    g.name
}

fn main() {}
```

修好之后：

```rust
pub struct Guard {
    pub name: String,
}

impl Drop for Guard {
    fn drop(&mut self) {}
}

pub fn into_name(mut g: Guard) -> String {
    std::mem::take(&mut g.name)
}

fn main() {}
```

示例文件：[`errors/e0509_move_out_of_drop_type.rs`](../errors/e0509_move_out_of_drop_type.rs) ｜ 修复版：[`errors/fixed/e0509_move_out_of_drop_type.rs`](../errors/fixed/e0509_move_out_of_drop_type.rs)

## 分类：借用（&、&mut、可变性）

借用错误的共同点：**读的时候有人写，或者写的时候有人读**。读错误里的三个标签：第一次借用在哪、冲突的使用在哪、第一次借用之后又在哪被用到。

### E0499 同时存在两个可变借用

**一句话**：同一份数据同一时间只能有一个 `&mut`。 **常见触发**：`let r1 = &mut s; let r2 = &mut s;` 且 r1 之后还要用。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0499]: cannot borrow `s` as mutable more than once at a time
  --> errors/e0499_two_mut_borrows.rs:16:14
   |
15 |     let r1 = &mut s;
   |              ------ first mutable borrow occurs here
16 |     let r2 = &mut s;
   |              ^^^^^^ second mutable borrow occurs here
17 |     r1.push('x');
   |     -- first borrow later used here
```

**编译器在说什么**：第二次可变借用发生时，第一次的借用 `r1` 仍然活着（后面还有使用它的代码）。

**常见的错误直觉**：以为引用就像 C 指针，想要几个拿几个。

**地道修法**：重新排序，让每个 `&mut` 的最后一次使用早于下一个借用；或者把数据拆成互不重叠的几块（字段、`split_at_mut`）。

出错的代码：

```rust,compile_fail,E0499
pub fn demo() {
    let mut s = String::from("a");
    let r1 = &mut s;
    let r2 = &mut s;
    r1.push('x');
    r2.push('y');
}

fn main() {}
```

修好之后：

```rust
pub fn demo() {
    let mut s = String::from("a");
    let r1 = &mut s;
    r1.push('x');
    let r2 = &mut s;
    r2.push('y');
}

fn main() {}
```

> 🧠 对比：C++ 的两个 `T&` 可以随便别名，Rust 的 `&mut` 等价于带 `restrict` 保证的独占引用。

示例文件：[`errors/e0499_two_mut_borrows.rs`](../errors/e0499_two_mut_borrows.rs) ｜ 修复版：[`errors/fixed/e0499_two_mut_borrows.rs`](../errors/fixed/e0499_two_mut_borrows.rs)

### E0499 同时可变借用 Vec 的两个元素

**一句话**：编译器分不清 `v[0]` 和 `v[1]` 是不是同一块内存。 **常见触发**：`let a = &mut v[0]; let b = &mut v[1];`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0499]: cannot borrow `*v` as mutable more than once at a time
  --> errors/e0499_two_slice_elements.rs:15:18
   |
14 |     let a = &mut v[0];
   |                  - first mutable borrow occurs here
15 |     let b = &mut v[1];
   |                  ^ second mutable borrow occurs here
16 |     std::mem::swap(a, b);
   |                    - first borrow later used here
   |
   = help: use `.split_at_mut(position)` to obtain two mutable non-overlapping sub-slices
```

**编译器在说什么**：第一个 `&mut v[0]` 借用了整个 `v`，所以第二个 `&mut v[1]` 被判定为第二次可变借用。

**常见的错误直觉**：觉得下标不同就肯定不冲突（对数组字面量/结构体字段才成立）。

**地道修法**：用 `split_at_mut` 把切片拆成两段不相交的可变视图；交换用 `v.swap(0, 1)`。

出错的代码：

```rust,compile_fail,E0499
pub fn demo(v: &mut Vec<i32>) {
    let a = &mut v[0];
    let b = &mut v[1];
    std::mem::swap(a, b);
}

fn main() {}
```

修好之后：

```rust
pub fn demo(v: &mut [i32]) {
    let (left, right) = v.split_at_mut(1);
    std::mem::swap(&mut left[0], &mut right[0]);
}

fn main() {}
```

示例文件：[`errors/e0499_two_slice_elements.rs`](../errors/e0499_two_slice_elements.rs) ｜ 修复版：[`errors/fixed/e0499_two_slice_elements.rs`](../errors/fixed/e0499_two_slice_elements.rs)

### E0502 持有 HashMap 里的引用时又插入

**一句话**：`get` 返回的引用借用了整张表，不能同时 insert。 **常见触发**：`let a = m.get("a").unwrap(); m.insert(..); use(a)`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0502]: cannot borrow `m` as mutable because it is also borrowed as immutable
  --> errors/e0502_hashmap_ref_then_insert.rs:19:5
   |
18 |     let a = m.get("a").unwrap();
   |             - immutable borrow occurs here
19 |     m.insert("b".into(), 2);
   |     ^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
20 |     println!("{a}");
   |                - immutable borrow later used here
```

**编译器在说什么**：`m.get(..)` 的结果借用了 `m`，`m.insert` 要可变借用，而引用 `a` 在后面还被打印。

**常见的错误直觉**：以为引用只绑定在那个键值对上。

**地道修法**：对 Copy 值 `let a = *m.get("a").unwrap();`；对其他类型 `.cloned()`；"没有就插入"请用 `m.entry(k).or_insert(v)`。

出错的代码：

```rust,compile_fail,E0502
use std::collections::HashMap;

pub fn demo() {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("a".into(), 1);
    let a = m.get("a").unwrap();
    m.insert("b".into(), 2);
    println!("{a}");
}

fn main() {}
```

修好之后：

```rust
use std::collections::HashMap;

pub fn demo() {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("a".into(), 1);
    let a = *m.get("a").unwrap();
    m.insert("b".into(), 2);
    println!("{a}");
}

fn main() {}
```

示例文件：[`errors/e0502_hashmap_ref_then_insert.rs`](../errors/e0502_hashmap_ref_then_insert.rs) ｜ 修复版：[`errors/fixed/e0502_hashmap_ref_then_insert.rs`](../errors/fixed/e0502_hashmap_ref_then_insert.rs)

### E0502 持有引用时修改了集合

**一句话**：不可变借用还在用，却发起了可变借用。 **常见触发**：`let first = &v[0]; v.push(4); use(first)`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
  --> errors/e0502_push_while_borrowed.rs:16:5
   |
15 |     let first = &v[0];
   |                  - immutable borrow occurs here
16 |     v.push(4);
   |     ^^^^^^^^^ mutable borrow occurs here
17 |     println!("{first}");
   |                ----- immutable borrow later used here
```

**编译器在说什么**："cannot borrow `v` as mutable because it is also borrowed as immutable"：`&v[0]` 是不可变借用，`v.push` 是可变借用，而 `first` 在 push 之后还要使用。

**常见的错误直觉**：以为 `first` 是一个独立的值。

**地道修法**：i32 这类 Copy 类型直接 `let first = v[0];`；否则先用完引用再 push。

出错的代码：

```rust,compile_fail,E0502
pub fn demo() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}

fn main() {}
```

修好之后：

```rust
pub fn demo() {
    let mut v = vec![1, 2, 3];
    let first = v[0];
    v.push(4);
    println!("{first}");
}

fn main() {}
```

示例文件：[`errors/e0502_push_while_borrowed.rs`](../errors/e0502_push_while_borrowed.rs) ｜ 修复版：[`errors/fixed/e0502_push_while_borrowed.rs`](../errors/fixed/e0502_push_while_borrowed.rs)

### E0502 遍历时修改同一个集合

**一句话**：for 循环持有不可变借用，循环体里却想可变借用。 **常见触发**：`for x in &v { v.push(..) }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
  --> errors/e0502_push_while_iterating.rs:17:13
   |
15 |     for x in &v {
   |              --
   |              |
   |              immutable borrow occurs here
   |              immutable borrow later used here
16 |         if *x == 2 {
17 |             v.push(4);
   |             ^^^^^^^^^ mutable borrow occurs here
```

**编译器在说什么**：`for x in &v` 让 v 在整个循环期间处于不可变借用状态，循环体内 `v.push` 是可变借用。

**常见的错误直觉**：想"边遍历边追加/删除"。

**地道修法**：收集到临时 Vec 再 `extend`；删除用 `v.retain(|x| ..)`；需要按下标改写用 `for i in 0..v.len()`（注意不要同时持有引用）。

出错的代码：

```rust,compile_fail,E0502
pub fn demo() {
    let mut v = vec![1, 2, 3];
    for x in &v {
        if *x == 2 {
            v.push(4);
        }
    }
}

fn main() {}
```

修好之后：

```rust
pub fn demo() {
    let mut v = vec![1, 2, 3];
    let mut extra = Vec::new();
    for x in &v {
        if *x == 2 {
            extra.push(4);
        }
    }
    v.extend(extra);
}

fn main() {}
```

示例文件：[`errors/e0502_push_while_iterating.rs`](../errors/e0502_push_while_iterating.rs) ｜ 修复版：[`errors/fixed/e0502_push_while_iterating.rs`](../errors/fixed/e0502_push_while_iterating.rs)

### E0502 遍历 self 的字段时调用 &mut self 方法

**一句话**：方法调用借用了整个 self，字段借用没有放过它。 **常见触发**：`for x in self.items.iter() { self.add(*x); }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0502]: cannot borrow `*self` as mutable because it is also borrowed as immutable
  --> errors/e0502_self_method_while_iterating.rs:25:13
   |
24 |         for x in self.items.iter() {
   |                  -----------------
   |                  |
   |                  immutable borrow occurs here
   |                  immutable borrow later used here
25 |             self.add(*x);
   |             ^^^^^^^^^^^^ mutable borrow occurs here
```

**编译器在说什么**：`self.items` 正被迭代器不可变借用，`self.add` 需要把整个 `*self` 可变借用。

**常见的错误直觉**：把逻辑拆成小方法是好习惯，却撞上了借用规则。

**地道修法**：内联成对字段的直接访问 `self.total += *x`；或把要处理的数据先收集出来；更大范围重构时把"数据"和"操作"拆成两个结构体。

出错的代码：

```rust,compile_fail,E0502
pub struct Bag {
    pub items: Vec<i32>,
    pub total: i32,
}

impl Bag {
    fn add(&mut self, x: i32) {
        self.total += x;
    }

    pub fn sum(&mut self) {
        for x in self.items.iter() {
            self.add(*x);
        }
    }
}

fn main() {}
```

修好之后：

```rust
pub struct Bag {
    pub items: Vec<i32>,
    pub total: i32,
}

impl Bag {
    pub fn sum(&mut self) {
        for x in self.items.iter() {
            self.total += *x;
        }
    }
}

fn main() {}
```

示例文件：[`errors/e0502_self_method_while_iterating.rs`](../errors/e0502_self_method_while_iterating.rs) ｜ 修复版：[`errors/fixed/e0502_self_method_while_iterating.rs`](../errors/fixed/e0502_self_method_while_iterating.rs)

### E0506 给正被借用的变量赋值

**一句话**：变量被借用期间不能被覆盖。 **常见触发**：`let r = &x; x = 6; use(r)`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0506]: cannot assign to `x` because it is borrowed
  --> errors/e0506_assign_to_borrowed.rs:16:5
   |
15 |     let r = &x;
   |             -- `x` is borrowed here
16 |     x = 6;
   |     ^^^^^ `x` is assigned to here but it was already borrowed
17 |     println!("{r}");
   |                - borrow later used here
```

**编译器在说什么**："cannot assign to `x` because it is borrowed"：先借出 `&x`，然后赋值，之后引用又被使用，三处都有标注。

**常见的错误直觉**：以为赋值只改"值"，不影响引用。

**地道修法**：调整顺序；或者不用引用而是拷贝：`let r = x;`。

出错的代码：

```rust,compile_fail,E0506
pub fn demo() {
    let mut x = 5;
    let r = &x;
    x = 6;
    println!("{r}");
}

fn main() {}
```

修好之后：

```rust
pub fn demo() {
    let mut x = 5;
    let r = &x;
    println!("{r}");
    x = 6;
    println!("{x}");
}

fn main() {}
```

示例文件：[`errors/e0506_assign_to_borrowed.rs`](../errors/e0506_assign_to_borrowed.rs) ｜ 修复版：[`errors/fixed/e0506_assign_to_borrowed.rs`](../errors/fixed/e0506_assign_to_borrowed.rs)

### E0594 通过 & 引用给字段赋值

**一句话**：不能通过只读引用写字段。 **常见触发**：`fn reset(p: &Point) { p.x = 0; }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0594]: cannot assign to `p.x`, which is behind a `&` reference
  --> errors/e0594_assign_through_shared_ref.rs:18:5
   |
18 |     p.x = 0;
   |     ^^^^^^^ `p` is a `&` reference, so it cannot be written to
   |
help: consider changing this to be a mutable reference
   |
17 | pub fn reset(p: &mut Point) {
   |                  +++
```

**编译器在说什么**："cannot assign to `p.x`, which is behind a `&` reference"。

**常见的错误直觉**：以为只要拿到对象就能改字段。

**地道修法**：`&mut Point`；调用处 `reset(&mut p)`。

出错的代码：

```rust,compile_fail,E0594
pub struct Point {
    pub x: i32,
}

pub fn reset(p: &Point) {
    p.x = 0;
}

fn main() {}
```

修好之后：

```rust
pub struct Point {
    pub x: i32,
}

pub fn reset(p: &mut Point) {
    p.x = 0;
}

fn main() {}
```

示例文件：[`errors/e0594_assign_through_shared_ref.rs`](../errors/e0594_assign_through_shared_ref.rs) ｜ 修复版：[`errors/fixed/e0594_assign_through_shared_ref.rs`](../errors/fixed/e0594_assign_through_shared_ref.rs)

### E0594 闭包里修改了没有 mut 的变量

**一句话**：闭包要改捕获的变量，变量本身也得是 `mut`。 **常见触发**：`let count = 0; let mut inc = || count += 1;`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0594]: cannot assign to `count`, as it is not declared as mutable
  --> errors/e0594_closure_captures_immutable.rs:15:22
   |
15 |     let mut inc = || count += 1;
   |                      ^^^^^^^^^^ cannot assign
   |
help: consider changing this to be mutable
   |
14 |     let mut count = 0;
   |         +++
```

**编译器在说什么**："cannot assign to `count`, as it is not declared as mutable"。

**常见的错误直觉**：只给闭包变量加了 `mut`（调用 FnMut 闭包确实需要），却忘了被捕获的变量。

**地道修法**：两个地方都要 `mut`：被捕获的变量，以及保存 FnMut 闭包的变量。

出错的代码：

```rust,compile_fail,E0594
pub fn demo() {
    let count = 0;
    let mut inc = || count += 1;
    inc();
}

fn main() {}
```

修好之后：

```rust
pub fn demo() -> i32 {
    let mut count = 0;
    let mut inc = || count += 1;
    inc();
    count
}

fn main() {}
```

示例文件：[`errors/e0594_closure_captures_immutable.rs`](../errors/e0594_closure_captures_immutable.rs) ｜ 修复版：[`errors/fixed/e0594_closure_captures_immutable.rs`](../errors/fixed/e0594_closure_captures_immutable.rs)

### E0596 对不可变变量调用了需要 &mut 的方法

**一句话**：变量没写 `mut`，却要修改它。 **常见触发**：`let v = Vec::new(); v.push(1);`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0596]: cannot borrow `v` as mutable, as it is not declared as mutable
  --> errors/e0596_borrow_immutable_as_mut.rs:15:5
   |
15 |     v.push(1);
   |     ^ cannot borrow as mutable
   |
help: consider changing this to be mutable
   |
14 |     let mut v = Vec::new();
   |         +++
```

**编译器在说什么**："cannot borrow `v` as mutable, as it is not declared as mutable"，help 直接告诉你写 `let mut v`。

**常见的错误直觉**：习惯了其他语言里的"变量随便改"。

**地道修法**：加 `mut`。这是少数可以放心盲信 help 的错误。

出错的代码：

```rust,compile_fail,E0596
pub fn demo() {
    let v = Vec::new();
    v.push(1);
}

fn main() {}
```

修好之后：

```rust
pub fn demo() -> Vec<i32> {
    let mut v = Vec::new();
    v.push(1);
    v
}

fn main() {}
```

示例文件：[`errors/e0596_borrow_immutable_as_mut.rs`](../errors/e0596_borrow_immutable_as_mut.rs) ｜ 修复版：[`errors/fixed/e0596_borrow_immutable_as_mut.rs`](../errors/fixed/e0596_borrow_immutable_as_mut.rs)

### E0596 通过 & 引用参数修改数据

**一句话**：参数是 `&T`（只读），不能当 `&mut T` 用。 **常见触发**：`fn add(v: &Vec<i32>) { v.push(1); }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0596]: cannot borrow `*v` as mutable, as it is behind a `&` reference
  --> errors/e0596_ref_param.rs:14:5
   |
14 |     v.push(1);
   |     ^ `v` is a `&` reference, so it cannot be borrowed as mutable
   |
help: consider changing this to be a mutable reference
   |
13 | pub fn add(v: &mut Vec<i32>) {
   |                +++
```

**编译器在说什么**："cannot borrow `*v` as mutable, as it is behind a `&` reference"，help 建议把 `&` 改成 `&mut`。

**常见的错误直觉**：以为 Vec 本身是"引用类型"，传进去就能改（Java/Python 是这样）。

**地道修法**：要改就收 `&mut Vec<T>`（或更通用的 `&mut [T]` 只改元素）；调用处明确写 `&mut`，读代码时一眼就知道会被改。

出错的代码：

```rust,compile_fail,E0596
pub fn add(v: &Vec<i32>) {
    v.push(1);
}

fn main() {}
```

修好之后：

```rust
pub fn add(v: &mut Vec<i32>) {
    v.push(1);
}

fn main() {}
```

> 🧠 对比：Swift 的 `inout` 参数调用时要写 `&x`，思路相同：修改必须在调用点显式可见。

示例文件：[`errors/e0596_ref_param.rs`](../errors/e0596_ref_param.rs) ｜ 修复版：[`errors/fixed/e0596_ref_param.rs`](../errors/fixed/e0596_ref_param.rs)

### E0596 在 &self 方法里修改字段

**一句话**：`&self` 方法里不能改字段。 **常见触发**：`fn push(&self, x: i32) { self.items.push(x); }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0596]: cannot borrow `self.items` as mutable, as it is behind a `&` reference
  --> errors/e0596_self_not_mut.rs:19:9
   |
19 |         self.items.push(x);
   |         ^^^^^^^^^^ `self` is a `&` reference, so it cannot be borrowed as mutable
   |
help: consider changing this to be a mutable reference
   |
18 |     pub fn push(&mut self, x: i32) {
   |                  +++
```

**编译器在说什么**："cannot borrow `self.items` as mutable, as it is behind a `&` reference"。

**常见的错误直觉**：方法"看起来"是修改对象，就该能改。

**地道修法**：默认改成 `&mut self`。只有确实需要"外表只读、内部可变"（缓存、计数器、共享句柄）时才用 `Cell`/`RefCell`/`Mutex`。

出错的代码：

```rust,compile_fail,E0596
pub struct Stack {
    pub items: Vec<i32>,
}

impl Stack {
    pub fn push(&self, x: i32) {
        self.items.push(x);
    }
}

fn main() {}
```

修好之后：

```rust
pub struct Stack {
    pub items: Vec<i32>,
}

impl Stack {
    pub fn push(&mut self, x: i32) {
        self.items.push(x);
    }
}

fn main() {}
```

示例文件：[`errors/e0596_self_not_mut.rs`](../errors/e0596_self_not_mut.rs) ｜ 修复版：[`errors/fixed/e0596_self_not_mut.rs`](../errors/fixed/e0596_self_not_mut.rs)

## 分类：生命周期

生命周期错误的共同点：**引用比它指向的数据活得更久**。生命周期标注只描述关系，不会延长任何数据的寿命。

### E0106 返回引用却没有说明借自哪个参数

**一句话**：编译器无法推断返回的引用与哪个入参绑定。 **常见触发**：`fn longest(a: &str, b: &str) -> &str`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0106]: missing lifetime specifier
  --> errors/e0106_missing_lifetime.rs:13:37
   |
13 | pub fn longest(a: &str, b: &str) -> &str {
   |                   ----     ----     ^ expected named lifetime parameter
   |
   = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
   |
13 | pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
   |               ++++     ++          ++          ++
```

**编译器在说什么**："missing lifetime specifier"，help 给出了 `<'a>` 的写法。

**常见的错误直觉**：以为生命周期标注会"延长"数据的寿命。

**地道修法**：`fn longest<'a>(a: &'a str, b: &'a str) -> &'a str`。标注只是描述关系，不会改变任何变量的真实寿命。

出错的代码：

```rust,compile_fail,E0106
pub fn longest(a: &str, b: &str) -> &str {
    if a.len() > b.len() { a } else { b }
}

fn main() {}
```

修好之后：

```rust
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {}
```

示例文件：[`errors/e0106_missing_lifetime.rs`](../errors/e0106_missing_lifetime.rs) ｜ 修复版：[`errors/fixed/e0106_missing_lifetime.rs`](../errors/fixed/e0106_missing_lifetime.rs)

### E0106 结构体里的引用字段没有生命周期

**一句话**：结构体字段是引用时，必须声明它借用的寿命。 **常见触发**：`struct Parser { input: &str }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0106]: missing lifetime specifier
  --> errors/e0106_struct_ref_field.rs:14:16
   |
14 |     pub input: &str,
   |                ^ expected named lifetime parameter
   |
help: consider introducing a named lifetime parameter
   |
13 ~ pub struct Parser<'a> {
14 ~     pub input: &'a str,
   |
```

**编译器在说什么**：字段 `input` 的类型 `&str` 缺少生命周期说明符。

**常见的错误直觉**：想避免拷贝而直接存引用。

**地道修法**：初学阶段先让结构体拥有数据（`String`、`Vec<T>`）；确实需要零拷贝（解析器、迭代器）再引入 `<'a>`。

出错的代码：

```rust,compile_fail,E0106
pub struct Parser {
    pub input: &str,
}

fn main() {}
```

修好之后：

```rust
pub struct Parser<'a> {
    pub input: &'a str,
}

fn main() {}
```

示例文件：[`errors/e0106_struct_ref_field.rs`](../errors/e0106_struct_ref_field.rs) ｜ 修复版：[`errors/fixed/e0106_struct_ref_field.rs`](../errors/fixed/e0106_struct_ref_field.rs)

### E0261 使用了没有声明的生命周期

**一句话**：`'a` 必须先在 `<...>` 里声明才能使用。 **常见触发**：`fn first(x: &'a str) -> &'a str`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0261]: use of undeclared lifetime name `'a`
  --> errors/e0261_undeclared_lifetime.rs:13:18
   |
13 | pub fn first(x: &'a str) -> &'a str {
   |                  ^^ undeclared lifetime
   |
help: consider introducing lifetime `'a` here
   |
13 | pub fn first<'a>(x: &'a str) -> &'a str {
   |             ++++

error[E0261]: use of undeclared lifetime name `'a`
  --> errors/e0261_undeclared_lifetime.rs:13:30
   |
13 | pub fn first(x: &'a str) -> &'a str {
   |                              ^^ undeclared lifetime
   |
help: consider introducing lifetime `'a` here
   |
13 | pub fn first<'a>(x: &'a str) -> &'a str {
   |             ++++
```

**编译器在说什么**："use of undeclared lifetime name `'a`"，help 指出应该写 `fn first<'a>`。

**常见的错误直觉**：以为 `'a` 是内置名字。

**地道修法**：在函数名后（或 `impl<'a>`、`struct S<'a>`）里声明。

出错的代码：

```rust,compile_fail,E0261
pub fn first(x: &'a str) -> &'a str {
    x
}

fn main() {}
```

修好之后：

```rust
pub fn first<'a>(x: &'a str) -> &'a str {
    x
}

fn main() {}
```

示例文件：[`errors/e0261_undeclared_lifetime.rs`](../errors/e0261_undeclared_lifetime.rs) ｜ 修复版：[`errors/fixed/e0261_undeclared_lifetime.rs`](../errors/fixed/e0261_undeclared_lifetime.rs)

### E0262 生命周期参数起了保留名字

**一句话**：`'static`（以及 `'_`）不能当作你自己声明的参数名。 **常见触发**：`fn f<'static>(..)`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0262]: invalid lifetime parameter name: `'static`
  --> errors/e0262_invalid_lifetime_name.rs:13:13
   |
13 | pub fn show<'static>(x: &'static str) -> usize {
   |             ^^^^^^^ 'static is a reserved lifetime name
```

**编译器在说什么**："invalid lifetime parameter name: `'static`"。

**常见的错误直觉**：想表达"这个引用永远有效"时写成了声明。

**地道修法**：声明 `<'a>` 再用；若真是要 `'static`，直接写在类型上 `&'static str`，不需要声明。

出错的代码：

```rust,compile_fail,E0262
pub fn show<'static>(x: &'static str) -> usize {
    x.len()
}

fn main() {}
```

修好之后：

```rust
pub fn show(x: &'static str) -> usize {
    x.len()
}

fn main() {}
```

示例文件：[`errors/e0262_invalid_lifetime_name.rs`](../errors/e0262_invalid_lifetime_name.rs) ｜ 修复版：[`errors/fixed/e0262_invalid_lifetime_name.rs`](../errors/fixed/e0262_invalid_lifetime_name.rs)

### E0310 泛型参数 T 可能活得不够久

**一句话**：要装进 `Box<dyn Trait>`（默认 'static）的泛型必须保证 `T: 'static`。 **常见触发**：`fn boxed<T: Debug>(x: T) -> Box<dyn Debug>`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0310]: the parameter type `T` may not live long enough
  --> errors/e0310_param_may_not_live_long_enough.rs:16:5
   |
15 | pub fn boxed<T: Debug>(x: T) -> Box<dyn Debug> {
   |                                     --------- this `dyn Trait` has an implicit `'static` lifetime bound
16 |     Box::new(x)
   |     ^^^^^^^^^^^
   |     |
   |     the parameter type `T` must be valid for the static lifetime...
   |     ...so that the type `T` will meet its required lifetime bounds
   |
help: consider adding an explicit lifetime bound
   |
15 | pub fn boxed<T: Debug + 'static>(x: T) -> Box<dyn Debug> {
   |                       +++++++++
```

**编译器在说什么**："the parameter type `T` may not live long enough"；label 指出 "this `dyn Trait` has an implicit `'static` lifetime bound"，help: "consider adding an explicit lifetime bound"。

**常见的错误直觉**：以为 `'static` 的意思是"必须是静态变量"。

**地道修法**：`T: 'static` 的真正含义是"T 不含非 'static 引用"（拥有所有权的类型 String、i32 都满足）。想接受带借用的 T，就写 `Box<dyn Debug + 'a>` 并声明 `'a`。

出错的代码：

```rust,compile_fail,E0310
use std::fmt::Debug;

pub fn boxed<T: Debug>(x: T) -> Box<dyn Debug> {
    Box::new(x)
}

fn main() {}
```

修好之后：

```rust
use std::fmt::Debug;

pub fn boxed<T: Debug + 'static>(x: T) -> Box<dyn Debug> {
    Box::new(x)
}

fn main() {}
```

示例文件：[`errors/e0310_param_may_not_live_long_enough.rs`](../errors/e0310_param_may_not_live_long_enough.rs) ｜ 修复版：[`errors/fixed/e0310_param_may_not_live_long_enough.rs`](../errors/fixed/e0310_param_may_not_live_long_enough.rs)

### E0515 返回了指向局部变量的引用

**一句话**：函数结束时局部变量被销毁，返回的引用会悬空。 **常见触发**：`fn f(s: &str) -> &str { let owned = s.to_uppercase(); &owned[..1] }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0515]: cannot return value referencing local variable `owned`
  --> errors/e0515_return_ref_to_local.rs:15:5
   |
15 |     &owned[..1]
   |     ^-----^^^^^
   |     ||
   |     |`owned` is borrowed here
   |     returns a value referencing data owned by the current function
```

**编译器在说什么**："cannot return value referencing local variable `owned`"：返回值借用了 `owned`，而 `owned` 活不到调用者那里。

**常见的错误直觉**：以为"返回引用"比"返回值"更高效。

**地道修法**：把返回类型改成 `String`，把所有权交给调用者；或者让返回值借用参数而不是局部变量。

出错的代码：

```rust,compile_fail,E0515
pub fn first_upper(s: &str) -> &str {
    let owned = s.to_uppercase();
    &owned[..1]
}

fn main() {}
```

修好之后：

```rust
pub fn first_upper(s: &str) -> String {
    let owned = s.to_uppercase();
    owned[..1].to_string()
}

fn main() {}
```

示例文件：[`errors/e0515_return_ref_to_local.rs`](../errors/e0515_return_ref_to_local.rs) ｜ 修复版：[`errors/fixed/e0515_return_ref_to_local.rs`](../errors/fixed/e0515_return_ref_to_local.rs)

### E0597 被借用的值在内层作用域里就销毁了

**一句话**：引用比它指向的变量活得更久。 **常见触发**：`let r; { let x = 5; r = &x; } println!("{r}");`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0597]: `x` does not live long enough
  --> errors/e0597_inner_scope.rs:17:13
   |
16 |         let x = 5;
   |             - binding `x` declared here
17 |         r = &x;
   |             ^^ borrowed value does not live long enough
18 |     }
   |     - `x` dropped here while still borrowed
19 |     println!("{r}");
   |                - borrow later used here
```

**编译器在说什么**："`x` does not live long enough"：x 的借用在内层作用域结束时终止，引用却在外层被使用。

**常见的错误直觉**：以为变量的值会被"保留"到有人用为止（GC 语言是这样）。

**地道修法**：让被借用者活得至少和引用一样久，把声明挪到外层。

出错的代码：

```rust,compile_fail,E0597
pub fn demo() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("{r}");
}

fn main() {}
```

修好之后：

```rust
pub fn demo() {
    let x = 5;
    let r = &x;
    println!("{r}");
}

fn main() {}
```

示例文件：[`errors/e0597_inner_scope.rs`](../errors/e0597_inner_scope.rs) ｜ 修复版：[`errors/fixed/e0597_inner_scope.rs`](../errors/fixed/e0597_inner_scope.rs)

### E0621 参数需要显式生命周期

**一句话**：返回值声明借自 'a，却返回了没有标 'a 的参数。 **常见触发**：`fn pick<'a>(x: &'a i32, y: &i32) -> &'a i32`，某个分支返回 y。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0621]: explicit lifetime required in the type of `y`
  --> errors/e0621_explicit_lifetime_required.rs:14:29
   |
14 |     if *x > *y { x } else { y }
   |                             ^ lifetime `'a` required
   |
help: add explicit lifetime `'a` to the type of `y`
   |
13 | pub fn pick<'a>(x: &'a i32, y: &'a i32) -> &'a i32 {
   |                                 ++
```

**编译器在说什么**："explicit lifetime required in the type of `y`"：y 的类型需要带上 `'a`。

**常见的错误直觉**：觉得"只是比较一下"就不需要标注（但返回的分支暴露了 y）。

**地道修法**：`y: &'a i32`；或者只返回 x、不要返回 y。

出错的代码：

```rust,compile_fail,E0621
pub fn pick<'a>(x: &'a i32, y: &i32) -> &'a i32 {
    if *x > *y { x } else { y }
}

fn main() {}
```

修好之后：

```rust
pub fn pick<'a>(x: &'a i32, y: &'a i32) -> &'a i32 {
    if *x > *y { x } else { y }
}

fn main() {}
```

示例文件：[`errors/e0621_explicit_lifetime_required.rs`](../errors/e0621_explicit_lifetime_required.rs) ｜ 修复版：[`errors/fixed/e0621_explicit_lifetime_required.rs`](../errors/fixed/e0621_explicit_lifetime_required.rs)

### E0716 临时值在语句结束时就被丢弃了

**一句话**：借用了一个只活到分号为止的临时值。 **常见触发**：`let s = String::from("hi").as_str();`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0716]: temporary value dropped while borrowed
  --> errors/e0716_temporary_dropped.rs:14:19
   |
14 |     let s: &str = String::from("hello").as_str();
   |                   ^^^^^^^^^^^^^^^^^^^^^         - temporary value is freed at the end of this statement
   |                   |
   |                   creates a temporary value which is freed while still in use
15 |     println!("{s}");
   |                - borrow later used here
   |
help: consider using a `let` binding to create a longer lived value
   |
14 ~     let binding = String::from("hello");
15 ~     let s: &str = binding.as_str();
   |
```

**编译器在说什么**："temporary value dropped while borrowed"，help 建议 "consider using a `let` binding to create a longer lived value"。

**常见的错误直觉**：链式调用写得越短越好。

**地道修法**：拆成两步：`let owned = String::from("hi"); let s = owned.as_str();`。

出错的代码：

```rust,compile_fail,E0716
pub fn demo() {
    let s: &str = String::from("hello").as_str();
    println!("{s}");
}

fn main() {}
```

修好之后：

```rust
pub fn demo() {
    let owned = String::from("hello");
    let s: &str = owned.as_str();
    println!("{s}");
}

fn main() {}
```

示例文件：[`errors/e0716_temporary_dropped.rs`](../errors/e0716_temporary_dropped.rs) ｜ 修复版：[`errors/fixed/e0716_temporary_dropped.rs`](../errors/fixed/e0716_temporary_dropped.rs)

### 无错误码 lifetime may not live long enough

**一句话**：两个生命周期之间缺少"谁比谁长"的约束。 **常见触发**：`fn pick<'a, 'b>(x: &'a str, y: &'b str) -> &'a str` 返回 y。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error: lifetime may not live long enough
  --> errors/msg_lifetime_may_not_live_long_enough.rs:14:23
   |
13 | pub fn pick<'a, 'b>(x: &'a str, y: &'b str) -> &'a str {
   |             --  -- lifetime `'b` defined here
   |             |
   |             lifetime `'a` defined here
14 |     if x.is_empty() { y } else { x }
   |                       ^ function was supposed to return data with lifetime `'a` but it is returning data with lifetime `'b`
   |
   = help: consider adding the following bound: `'b: 'a`
```

**编译器在说什么**：报错带 "lifetime may not live long enough"，help 会提示 "consider adding the following bound: `'b: 'a`"。这个错误没有 E 开头的错误码。

**常见的错误直觉**：为每个引用都起一个不同的生命周期名，以为越"精确"越好。

**地道修法**：大多数时候让相关参数共用同一个 `'a` 就够了；确实要区分时才写 `'b: 'a`（读作 'b outlives 'a）。

出错的代码：

```rust,compile_fail
pub fn pick<'a, 'b>(x: &'a str, y: &'b str) -> &'a str {
    if x.is_empty() { y } else { x }
}

fn main() {}
```

修好之后：

```rust
pub fn pick<'a, 'b: 'a>(x: &'a str, y: &'b str) -> &'a str {
    if x.is_empty() { y } else { x }
}

fn main() {}
```

示例文件：[`errors/msg_lifetime_may_not_live_long_enough.rs`](../errors/msg_lifetime_may_not_live_long_enough.rs) ｜ 修复版：[`errors/fixed/msg_lifetime_may_not_live_long_enough.rs`](../errors/fixed/msg_lifetime_may_not_live_long_enough.rs)

## 分类：类型与表达式

类型错误占日常报错的大头。Rust 不做隐式转换，几乎所有「差一点」的类型都要显式转换。

### E0015 在常量里调用了非 const 函数

**一句话**：`const`/`static` 的初始值在编译期求值，只能调用 `const fn`。 **常见触发**：`const NAME: String = String::from("x");`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0015]: cannot call non-const associated function `<String as From<&str>>::from` in constants
  --> errors/e0015_non_const_fn_in_const.rs:13:26
   |
13 | pub const NAME: String = String::from("x");
   |                          ^^^^^^^^^^^^^^^^^
   |
   = note: calls in constants are limited to constant functions, tuple structs and tuple variants
```

**编译器在说什么**："cannot call non-const associated function `<String as From<&str>>::from` in constants"。

**常见的错误直觉**：想要一个"全局字符串"。

**地道修法**：全局字符串常量用 `&'static str`；需要运行期构造的全局对象用 `std::sync::LazyLock`（1.80+）。

出错的代码：

```rust,compile_fail,E0015
pub const NAME: String = String::from("x");

fn main() {}
```

修好之后：

```rust
pub const NAME: &str = "x";

fn main() {}
```

示例文件：[`errors/e0015_non_const_fn_in_const.rs`](../errors/e0015_non_const_fn_in_const.rs) ｜ 修复版：[`errors/fixed/e0015_non_const_fn_in_const.rs`](../errors/fixed/e0015_non_const_fn_in_const.rs)

### E0061 函数调用的参数个数不对

**一句话**：实参数量与签名不一致。 **常见触发**：`add(1)`，而 add 需要两个参数。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
  --> errors/e0061_wrong_arg_count.rs:18:5
   |
18 |     add(1)
   |     ^^^--- argument #2 of type `i32` is missing
   |
note: function defined here
  --> errors/e0061_wrong_arg_count.rs:13:8
   |
13 | pub fn add(a: i32, b: i32) -> i32 {
   |        ^^^         ------
help: provide the argument
   |
18 |     add(1, /* i32 */)
   |          +++++++++++
```

**编译器在说什么**："this function takes 2 arguments but 1 argument was supplied"，并指出缺的参数。

**常见的错误直觉**：想用默认参数（Python/Swift 有）。

**地道修法**：补参数；想要可选参数用 `Option<T>` 或 builder 模式。

出错的代码：

```rust,compile_fail,E0061
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn demo() -> i32 {
    add(1)
}

fn main() {}
```

修好之后：

```rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn demo() -> i32 {
    add(1, 2)
}

fn main() {}
```

示例文件：[`errors/e0061_wrong_arg_count.rs`](../errors/e0061_wrong_arg_count.rs) ｜ 修复版：[`errors/fixed/e0061_wrong_arg_count.rs`](../errors/fixed/e0061_wrong_arg_count.rs)

### E0063 构造结构体时漏了字段

**一句话**：结构体字面量必须初始化每一个字段。 **常见触发**：`P { x: 1 }`，而 P 有 x 和 y。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0063]: missing field `y` in initializer of `P`
  --> errors/e0063_missing_struct_field.rs:19:5
   |
19 |     P { x: 1 }
   |     ^ missing `y`
```

**编译器在说什么**："missing field `y` in initializer of `P`"。

**常见的错误直觉**：来自 C 的 `struct P p = {1};`（剩余字段补零）。

**地道修法**：补上字段；有很多字段时 derive `Default` 并使用结构体更新语法 `..Default::default()`。

出错的代码：

```rust,compile_fail,E0063
pub struct P {
    pub x: i32,
    pub y: i32,
}

pub fn make() -> P {
    P { x: 1 }
}

fn main() {}
```

修好之后：

```rust
#[derive(Default)]
pub struct P {
    pub x: i32,
    pub y: i32,
}

pub fn make() -> P {
    P {
        x: 1,
        ..Default::default()
    }
}

fn main() {}
```

示例文件：[`errors/e0063_missing_struct_field.rs`](../errors/e0063_missing_struct_field.rs) ｜ 修复版：[`errors/fixed/e0063_missing_struct_field.rs`](../errors/fixed/e0063_missing_struct_field.rs)

### E0080 常量求值失败

**一句话**：编译期计算发生了溢出、越界或除零。 **常见触发**：`const X: u8 = 255 + 1;`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0080]: attempt to compute `u8::MAX + 1_u8`, which would overflow
  --> errors/e0080_const_eval_failed.rs:13:19
   |
13 | pub const X: u8 = 255 + 1;
   |                   ^^^^^^^ evaluation of `X` failed here
```

**编译器在说什么**："attempt to compute `u8::MAX + 1_u8`, which would overflow"，label 写着 "evaluation of `X` failed here"。

**常见的错误直觉**：以为溢出只会发生在运行时。

**地道修法**：换更宽的类型 `u16`，或检查数值。

出错的代码：

```rust,compile_fail,E0080
pub const X: u8 = 255 + 1;

fn main() {}
```

修好之后：

```rust
pub const X: u16 = 255 + 1;

fn main() {}
```

示例文件：[`errors/e0080_const_eval_failed.rs`](../errors/e0080_const_eval_failed.rs) ｜ 修复版：[`errors/fixed/e0080_const_eval_failed.rs`](../errors/fixed/e0080_const_eval_failed.rs)

### E0277 整数和浮点数不能直接相加

**一句话**：`i32 + f64` 没有对应的 `Add` 实现。 **常见触发**：`a + b`，a 是 i32，b 是 f64。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0277]: cannot add `f64` to `i32`
   --> errors/e0277_add_int_float.rs:16:7
    |
 16 |     a + b
    |       ^ no implementation for `i32 + f64`
    |
    = help: the trait `Add<f64>` is not implemented for `i32`
   = (后面还有一段指向标准库源码的 help/note，这里省略)
```

**编译器在说什么**："cannot add `f64` to `i32`"。

**常见的错误直觉**：Python/JS 里 `1 + 2.0` 理所当然。

**地道修法**：在两边选一个目标类型，用 `as` 或 `f64::from(a)`（i32 可以无损转 f64）。

出错的代码：

```rust,compile_fail,E0277
pub fn mix() -> f64 {
    let a: i32 = 1;
    let b: f64 = 2.0;
    a + b
}

fn main() {}
```

修好之后：

```rust
pub fn mix() -> f64 {
    let a: i32 = 1;
    let b: f64 = 2.0;
    f64::from(a) + b
}

fn main() {}
```

示例文件：[`errors/e0277_add_int_float.rs`](../errors/e0277_add_int_float.rs) ｜ 修复版：[`errors/fixed/e0277_add_int_float.rs`](../errors/fixed/e0277_add_int_float.rs)

### E0277 用 i32 做下标

**一句话**：切片/Vec 的下标必须是 usize。 **常见触发**：`fn at(v: &[i32], i: i32) -> i32 { v[i] }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0277]: the type `[i32]` cannot be indexed by `i32`
   --> errors/e0277_index_with_i32.rs:14:7
    |
 14 |     v[i]
    |       ^ slice indices are of type `usize` or ranges of `usize`
    |
    = help: the trait `SliceIndex<[i32]>` is not implemented for `i32`
   = (后面还有一段指向标准库源码的 help/note，这里省略)
```

**编译器在说什么**："the type `[i32]` cannot be indexed by `i32`"，并列出了可用的下标类型（usize、各种 Range）。

**常见的错误直觉**：来自 C 的 `int i`。

**地道修法**：能用 usize 就一直用 usize；必须接收有符号数时先检查再转换（`usize::try_from(i).ok()`），否则负数 `as usize` 会变成巨大的数。

出错的代码：

```rust,compile_fail,E0277
pub fn at(v: &[i32], i: i32) -> i32 {
    v[i]
}

fn main() {}
```

修好之后：

```rust
pub fn at(v: &[i32], i: usize) -> i32 {
    v[i]
}

fn main() {}
```

示例文件：[`errors/e0277_index_with_i32.rs`](../errors/e0277_index_with_i32.rs) ｜ 修复版：[`errors/fixed/e0277_index_with_i32.rs`](../errors/fixed/e0277_index_with_i32.rs)

### E0277 for 循环里放了一个不是迭代器的东西

**一句话**：`for x in expr` 要求 expr 实现 `IntoIterator`。 **常见触发**：`for i in 5 { }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0277]: `{integer}` is not an iterator
  --> errors/e0277_not_iterator.rs:14:14
   |
14 |     for i in 5 {
   |              ^ `{integer}` is not an iterator
   |
   = help: the trait `Iterator` is not implemented for `{integer}`
   = note: if you want to iterate between `start` until a value `end`, use the exclusive range syntax `start..end` or the inclusive range syntax `start..=end`
   = note: required for `{integer}` to implement `IntoIterator`
```

**编译器在说什么**："`{integer}` is not an iterator"，help 提示可能想写区间。

**常见的错误直觉**：想"循环 5 次"。

**地道修法**：`for i in 0..5`；自己的结构体想被 for 遍历，就实现 `IntoIterator`（见 ch13）。

出错的代码：

```rust,compile_fail,E0277
pub fn demo() {
    for i in 5 {
        println!("{i}");
    }
}

fn main() {}
```

修好之后：

```rust
pub fn demo() {
    for i in 0..5 {
        println!("{i}");
    }
}

fn main() {}
```

示例文件：[`errors/e0277_not_iterator.rs`](../errors/e0277_not_iterator.rs) ｜ 修复版：[`errors/fixed/e0277_not_iterator.rs`](../errors/fixed/e0277_not_iterator.rs)

### E0277 把大小未知的类型放在栈上

**一句话**：参数/局部变量的类型必须在编译期知道大小（Sized）。 **常见触发**：`fn f(s: str)`、`let a: [i32] = ..`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0277]: the size for values of type `str` cannot be known at compilation time
  --> errors/e0277_sized_str.rs:13:16
   |
13 | pub fn show(s: str) -> usize {
   |                ^^^ doesn't have a size known at compile-time
   |
   = help: the trait `Sized` is not implemented for `str`
help: function arguments must have a statically known size, borrowed types always have a known size
   |
13 | pub fn show(s: &str) -> usize {
   |                +
```

**编译器在说什么**："the size for values of type `str` cannot be known at compilation time"。

**常见的错误直觉**：把 `&str` 的 `&` 当成可有可无的装饰。

**地道修法**：加 `&`。`&str` 是"指针 + 长度"的胖指针，它本身大小固定。

出错的代码：

```rust,compile_fail,E0277
pub fn show(s: str) -> usize {
    s.len()
}

fn main() {}
```

修好之后：

```rust
pub fn show(s: &str) -> usize {
    s.len()
}

fn main() {}
```

示例文件：[`errors/e0277_sized_str.rs`](../errors/e0277_sized_str.rs) ｜ 修复版：[`errors/fixed/e0277_sized_str.rs`](../errors/fixed/e0277_sized_str.rs)

### E0277 用整数下标取字符串里的字符

**一句话**：String/&str 不支持 `s[0]`。 **常见触发**：`s[0]`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0277]: the type `str` cannot be indexed by `{integer}`
   --> errors/e0277_str_index.rs:14:7
    |
 14 |     s[0]
    |       ^ string indices are ranges of `usize`
    |
    = help: the trait `SliceIndex<str>` is not implemented for `{integer}`
    = note: you can use `.chars().nth()` or `.bytes().nth()`
            for more information, see chapter 8 in The Book: <https://doc.rust-lang.org/book/ch08-02-strings.html#indexing-into-strings>
   = (后面还有一段指向标准库源码的 help/note，这里省略)
```

**编译器在说什么**："the type `str` cannot be indexed by `{integer}`"，note 解释了字符串索引的含义。

**常见的错误直觉**：来自 Python/JS 的 `s[0]`。

**地道修法**：取第一个字符 `s.chars().next()`；按字节处理 ASCII 用 `s.as_bytes()`；切片按字节范围 `&s[0..3]`（落在字符中间会 panic）。需要字形簇用 `unicode-segmentation` crate。

出错的代码：

```rust,compile_fail,E0277
pub fn first_char(s: &str) -> char {
    s[0]
}

fn main() {}
```

修好之后：

```rust
pub fn first_char(s: &str) -> Option<char> {
    s.chars().next()
}

fn main() {}
```

示例文件：[`errors/e0277_str_index.rs`](../errors/e0277_str_index.rs) ｜ 修复版：[`errors/fixed/e0277_str_index.rs`](../errors/fixed/e0277_str_index.rs)

### E0282 编译器无法推断类型

**一句话**：光有 `Vec::new()`，不知道里面装什么。 **常见触发**：`let v = Vec::new();` 之后没有任何线索。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0282]: type annotations needed for `Vec<_>`
  --> errors/e0282_vec_new_unknown_type.rs:14:9
   |
14 |     let v = Vec::new();
   |         ^   ---------- type must be known at this point
   |
help: consider giving `v` an explicit type, where the type for type parameter `T` is specified
   |
14 |     let v: Vec<T> = Vec::new();
   |          ++++++++
```

**编译器在说什么**："type annotations needed for `Vec<_>`"，label: "type must be known at this point"；help 建议写成 `let v: Vec<T> = ...`，这里的 `T` 只是占位，要换成真实类型。

**常见的错误直觉**：期待 Python 式的"什么都能装"。

**地道修法**：给变量标注类型；或者之后真的 `push(1i32)`，让类型信息流进来。

出错的代码：

```rust,compile_fail,E0282
pub fn demo() {
    let v = Vec::new();
    println!("{}", v.len());
}

fn main() {}
```

修好之后：

```rust
pub fn demo() {
    let v: Vec<i32> = Vec::new();
    println!("{}", v.len());
}

fn main() {}
```

示例文件：[`errors/e0282_vec_new_unknown_type.rs`](../errors/e0282_vec_new_unknown_type.rs) ｜ 修复版：[`errors/fixed/e0282_vec_new_unknown_type.rs`](../errors/fixed/e0282_vec_new_unknown_type.rs)

### E0283 collect 不知道要收集成什么

**一句话**：`collect`/`sum`/`parse` 是"返回类型多态"的方法，需要目标类型。 **常见触发**：`let v = (0..3).collect();`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0283]: type annotations needed
    --> errors/e0283_collect_needs_type.rs:14:9
     |
  14 |     let v = (0..3).collect();
     |         ^          ------- type must be known at this point
     |
     = note: the type must implement `FromIterator<i32>`
   = (后面还有一段指向标准库源码的 help/note，这里省略)
```

**编译器在说什么**："type annotations needed"，label: "type must be known at this point"，note: "the type must implement `FromIterator<i32>`"，help 建议 `let v: Vec<_> = ...`。

**常见的错误直觉**：以为 collect 总是返回 Vec。

**地道修法**：在变量上或用 turbofish `::<Vec<_>>` 指定；`_` 让编译器推断元素类型。

出错的代码：

```rust,compile_fail,E0283
pub fn demo() {
    let v = (0..3).collect();
    drop(v);
}

fn main() {}
```

修好之后：

```rust
pub fn demo() {
    let v: Vec<i32> = (0..3).collect();
    drop(v);
}

fn main() {}
```

示例文件：[`errors/e0283_collect_needs_type.rs`](../errors/e0283_collect_needs_type.rs) ｜ 修复版：[`errors/fixed/e0283_collect_needs_type.rs`](../errors/fixed/e0283_collect_needs_type.rs)

### E0284 parse 不知道要解析成什么

**一句话**：`"5".parse()` 的目标类型没有出现在任何地方。 **常见触发**：`let n = "5".parse().unwrap();`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0284]: type annotations needed
  --> errors/e0284_parse_needs_type.rs:14:9
   |
14 |     let n = "5".parse().unwrap();
   |         ^       ----- type must be known at this point
   |
   = note: cannot satisfy `<_ as FromStr>::Err == _`
help: consider giving `n` an explicit type
   |
14 |     let n: /* Type */ = "5".parse().unwrap();
   |          ++++++++++++
```

**编译器在说什么**："type annotations needed"，指出无法确定 `<_ as FromStr>::Err`。注意这次错误码是 E0284 而不是 E0282/E0283。

**常见的错误直觉**：以为字符串"5"自然就是整数。

**地道修法**：标注变量类型，或写 `"5".parse::<i32>()`。

出错的代码：

```rust,compile_fail,E0284
pub fn demo() {
    let n = "5".parse().unwrap();
    println!("{n}");
}

fn main() {}
```

修好之后：

```rust
pub fn demo() {
    let n: i32 = "5".parse().unwrap();
    println!("{n}");
}

fn main() {}
```

示例文件：[`errors/e0284_parse_needs_type.rs`](../errors/e0284_parse_needs_type.rs) ｜ 修复版：[`errors/fixed/e0284_parse_needs_type.rs`](../errors/fixed/e0284_parse_needs_type.rs)

### E0308 if / else 两个分支类型不一致

**一句话**：if 是表达式，两个分支必须产生同一种类型。 **常见触发**：`if c { 1 } else { "no" }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0308]: mismatched types
  --> errors/e0308_if_else_arms.rs:14:23
   |
13 | pub fn f(c: bool) -> i32 {
   |                      --- expected `i32` because of return type
14 |     if c { 1 } else { "no" }
   |                       ^^^^ expected `i32`, found `&str`
```

**编译器在说什么**："mismatched types"：第一分支是 `i32`，else 分支里的 `&str` 与之冲突，label 写着 "expected `i32`, found `&str`"。（把 if 的结果赋给变量而不是作为返回值时，标题会变成 『`if` and `else` have incompatible types』。）

**常见的错误直觉**：动态语言里分支返回不同类型很常见。

**地道修法**：改成同一种类型；确实要两种用 enum 或 `Result`/`Option`。

出错的代码：

```rust,compile_fail,E0308
pub fn f(c: bool) -> i32 {
    if c { 1 } else { "no" }
}

fn main() {}
```

修好之后：

```rust
pub fn f(c: bool) -> i32 {
    if c { 1 } else { 0 }
}

fn main() {}
```

示例文件：[`errors/e0308_if_else_arms.rs`](../errors/e0308_if_else_arms.rs) ｜ 修复版：[`errors/fixed/e0308_if_else_arms.rs`](../errors/fixed/e0308_if_else_arms.rs)

### E0308 不同整数类型之间不会隐式转换

**一句话**：i32 和 i64（以及 usize）是不同的类型。 **常见触发**：`let b: i64 = a;`（a 是 i32）。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0308]: mismatched types
  --> errors/e0308_integer_widths.rs:14:18
   |
14 |     let b: i64 = a;
   |            ---   ^ expected `i64`, found `i32`
   |            |
   |            expected due to this
   |
help: you can convert an `i32` to an `i64`
   |
14 |     let b: i64 = a.into();
   |                   +++++++
```

**编译器在说什么**："mismatched types"，label: "expected `i64`, found `i32`"；help: "you can convert an `i32` to an `i64`"，给出的补丁是 `a.into()`（等价于 `i64::from(a)`）。

**常见的错误直觉**：来自 C/Java 的隐式拓宽。

**地道修法**：无损拓宽用 `From`/`Into`（`i64::from(a)`）；可能丢失信息用 `try_from` 拿到 `Result`；只在明确想要截断/回绕时用 `as`。

出错的代码：

```rust,compile_fail,E0308
pub fn widen(a: i32) -> i64 {
    let b: i64 = a;
    b
}

fn main() {}
```

修好之后：

```rust
pub fn widen(a: i32) -> i64 {
    let b: i64 = i64::from(a);
    b
}

fn main() {}
```

示例文件：[`errors/e0308_integer_widths.rs`](../errors/e0308_integer_widths.rs) ｜ 修复版：[`errors/fixed/e0308_integer_widths.rs`](../errors/fixed/e0308_integer_widths.rs)

### E0308 把 Option<T> 当成 T 用

**一句话**：可能不存在的值被 `Option` 包住，必须先处理 None。 **常见触发**：`fn first(v: &[i32]) -> i32 { v.first() }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0308]: mismatched types
  --> errors/e0308_option_vs_value.rs:14:5
   |
13 | pub fn first(v: &[i32]) -> i32 {
   |                            --- expected `i32` because of return type
14 |     v.first()
   |     ^^^^^^^^^ expected `i32`, found `Option<&i32>`
   |
   = note: expected type `i32`
              found enum `Option<&i32>`
```

**编译器在说什么**："expected `i32`, found `Option<&i32>`"。

**常见的错误直觉**：以为 `first()` 直接返回元素。

**地道修法**：有合理默认值用 `v.first().copied().unwrap_or(0)`；没有就让函数返回 `Option<i32>`，把选择权留给调用者。

出错的代码：

```rust,compile_fail,E0308
pub fn first(v: &[i32]) -> i32 {
    v.first()
}

fn main() {}
```

修好之后：

```rust
pub fn first(v: &[i32]) -> i32 {
    v.first().copied().unwrap_or(0)
}

fn main() {}
```

示例文件：[`errors/e0308_option_vs_value.rs`](../errors/e0308_option_vs_value.rs) ｜ 修复版：[`errors/fixed/e0308_option_vs_value.rs`](../errors/fixed/e0308_option_vs_value.rs)

### E0308 末尾多了一个分号，函数返回了 ()

**一句话**：带分号的是语句，值是 `()`。 **常见触发**：`fn add(a: i32, b: i32) -> i32 { a + b; }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0308]: mismatched types
  --> errors/e0308_semicolon_returns_unit.rs:13:31
   |
13 | pub fn add(a: i32, b: i32) -> i32 {
   |        ---                    ^^^ expected `i32`, found `()`
   |        |
   |        implicitly returns `()` as its body has no tail or `return` expression
14 |     a + b;
   |          - help: remove this semicolon to return this value
```

**编译器在说什么**："expected `i32`, found `()`"，并有 help: "remove this semicolon to return this value"。这条 help 可以放心照做。

**常见的错误直觉**：来自 C/Java 的习惯，每行都要分号。

**地道修法**：删掉分号，或者显式 `return a + b;`。

出错的代码：

```rust,compile_fail,E0308
pub fn add(a: i32, b: i32) -> i32 {
    a + b;
}

fn main() {}
```

修好之后：

```rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {}
```

示例文件：[`errors/e0308_semicolon_returns_unit.rs`](../errors/e0308_semicolon_returns_unit.rs) ｜ 修复版：[`errors/fixed/e0308_semicolon_returns_unit.rs`](../errors/fixed/e0308_semicolon_returns_unit.rs)

### E0308 需要 String 却给了 &str

**一句话**：`&str`（借用的字符串切片）和 `String`（拥有的字符串）是两种类型。 **常见触发**：`greet("bob")`，而参数是 `String`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0308]: mismatched types
  --> errors/e0308_string_vs_str.rs:18:11
   |
18 |     greet("bob")
   |     ----- ^^^^^ expected `String`, found `&str`
   |     |
   |     arguments to this function are incorrect
   |
note: function defined here
  --> errors/e0308_string_vs_str.rs:13:8
   |
13 | pub fn greet(name: String) -> usize {
   |        ^^^^^ ------------
help: try using a conversion method
   |
18 |     greet("bob".to_string())
   |                ++++++++++++
```

**编译器在说什么**："expected `String`, found `&str`"，help 建议 `.to_string()`。

**常见的错误直觉**：以为字符串就是字符串。

**地道修法**：函数只读字符串时参数写 `&str`（`&String` 会自动转换过去）；需要保存字符串时才收 `String`。

出错的代码：

```rust,compile_fail,E0308
pub fn greet(name: String) -> usize {
    name.len()
}

pub fn demo() -> usize {
    greet("bob")
}

fn main() {}
```

修好之后：

```rust
pub fn greet(name: &str) -> usize {
    name.len()
}

pub fn demo() -> usize {
    greet("bob")
}

fn main() {}
```

> 🧠 对比：Swift 的 `String` 和 `Substring` 有类似的区别；C++ 里对应 `std::string` 和 `std::string_view`。

示例文件：[`errors/e0308_string_vs_str.rs`](../errors/e0308_string_vs_str.rs) ｜ 修复版：[`errors/fixed/e0308_string_vs_str.rs`](../errors/fixed/e0308_string_vs_str.rs)

### E0435 数组长度必须是编译期常量

**一句话**：`[0; n]` 里的 n 是运行期变量。 **常见触发**：`let a = [0; n];`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0435]: attempt to use a non-constant value in a constant
  --> errors/e0435_non_constant_in_const.rs:14:17
   |
13 | pub fn make(n: usize) -> usize {
   |             - this would need to be a `const`
14 |     let a = [0; n];
   |                 ^
```

**编译器在说什么**："attempt to use a non-constant value in a constant"，help 建议使用 `const`。

**常见的错误直觉**：来自 C99 的变长数组。

**地道修法**：运行时长度用 `Vec`（`vec![0; n]`）；固定长度用 const 或常量泛型。

出错的代码：

```rust,compile_fail,E0435
pub fn make(n: usize) -> usize {
    let a = [0; n];
    a.len()
}

fn main() {}
```

修好之后：

```rust
pub fn make(n: usize) -> usize {
    let a = vec![0; n];
    a.len()
}

fn main() {}
```

示例文件：[`errors/e0435_non_constant_in_const.rs`](../errors/e0435_non_constant_in_const.rs) ｜ 修复版：[`errors/fixed/e0435_non_constant_in_const.rs`](../errors/fixed/e0435_non_constant_in_const.rs)

### E0593 闭包参数个数与调用方期望的不一致

**一句话**：`map` 期望一个参数的闭包，给了两个。 **常见触发**：`v.iter().map(|a, b| a + b)`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0593]: closure is expected to take 1 argument, but it takes 2 arguments
  --> errors/e0593_closure_arg_count.rs:14:14
   |
14 |     v.iter().map(|a, b| a + b).collect()
   |              ^^^ ------ takes 2 arguments
   |              |
   |              expected closure that takes 1 argument
```

**编译器在说什么**："closure is expected to take 1 argument, but it takes 2 arguments"。

**常见的错误直觉**：想要"前后两个元素"。

**地道修法**：成对处理用 `zip`、`windows(2)` 或 `fold`；元素是元组时用模式 `|(a, b)|`。

出错的代码：

```rust,compile_fail,E0593
pub fn demo(v: &[i32]) -> Vec<i32> {
    v.iter().map(|a, b| a + b).collect()
}

fn main() {}
```

修好之后：

```rust
pub fn demo(v: &[i32]) -> Vec<i32> {
    v.windows(2).map(|w| w[0] + w[1]).collect()
}

fn main() {}
```

示例文件：[`errors/e0593_closure_arg_count.rs`](../errors/e0593_closure_arg_count.rs) ｜ 修复版：[`errors/fixed/e0593_closure_arg_count.rs`](../errors/fixed/e0593_closure_arg_count.rs)

### E0599 类型上没有这个方法

**一句话**：方法名拼错，或者这个类型根本没有该方法。 **常见触发**：`v.length()`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0599]: no method named `length` found for struct `Vec<i32>` in the current scope
  --> errors/e0599_method_not_found.rs:14:7
   |
14 |     v.length()
   |       ^^^^^^
   |
help: you might have meant to use `len`
   |
14 -     v.length()
14 +     v.len()
   |
```

**编译器在说什么**："no method named `length` found for struct `Vec<i32>` in the current scope"，help: "you might have meant to use `len`"。

**常见的错误直觉**：想当然地套用别的语言的方法名。

**地道修法**：相信 help 里的相似名字建议；用 `cargo doc --open` 或 IDE 补全查看真实方法。

出错的代码：

```rust,compile_fail,E0599
pub fn count(v: Vec<i32>) -> usize {
    v.length()
}

fn main() {}
```

修好之后：

```rust
pub fn count(v: Vec<i32>) -> usize {
    v.len()
}

fn main() {}
```

示例文件：[`errors/e0599_method_not_found.rs`](../errors/e0599_method_not_found.rs) ｜ 修复版：[`errors/fixed/e0599_method_not_found.rs`](../errors/fixed/e0599_method_not_found.rs)

### E0604 只有 u8 可以用 as 转成 char

**一句话**：u32 → char 不一定是合法的 Unicode 标量值。 **常见触发**：`x as char`，x 是 u32。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0604]: only `u8` can be cast as `char`, not `u32`
  --> errors/e0604_cast_to_char.rs:14:5
   |
14 |     x as char
   |     ^^^^^^^^^ invalid cast
   |
help: consider using `char::from_u32` instead
   |
14 -     x as char
14 +     char::from_u32(x)
   |
```

**编译器在说什么**："only `u8` can be cast as `char`, not `u32`"，help 建议 `char::from_u32`。

**常见的错误直觉**：C 里 int 和 char 随便转。

**地道修法**：`char::from_u32(x)`；ASCII 用 `x as u8 as char`；`char::from_digit(d, 10)` 把数字转字符。

出错的代码：

```rust,compile_fail,E0604
pub fn to_char(x: u32) -> char {
    x as char
}

fn main() {}
```

修好之后：

```rust
pub fn to_char(x: u32) -> char {
    char::from_u32(x).unwrap_or('?')
}

fn main() {}
```

示例文件：[`errors/e0604_cast_to_char.rs`](../errors/e0604_cast_to_char.rs) ｜ 修复版：[`errors/fixed/e0604_cast_to_char.rs`](../errors/fixed/e0604_cast_to_char.rs)

### E0605 非法的 as 转换

**一句话**：`as` 只能在基础数值类型、指针等少数类型之间转换。 **常见触发**：`s as i32`，s 是 String。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0605]: non-primitive cast: `String` as `i32`
  --> errors/e0605_invalid_cast.rs:14:5
   |
14 |     s as i32
   |     ^^^^^^^^ an `as` expression can only be used to convert between primitive types or to coerce to a specific trait object
```

**编译器在说什么**："non-primitive cast: `String` as `i32`"。

**常见的错误直觉**：来自 C 风格的强制类型转换。

**地道修法**：`s.parse::<i32>()`；结构体之间转换用 `From`/`Into`。

出错的代码：

```rust,compile_fail,E0605
pub fn to_num(s: String) -> i32 {
    s as i32
}

fn main() {}
```

修好之后：

```rust
pub fn to_num(s: String) -> i32 {
    s.parse().unwrap_or(0)
}

fn main() {}
```

示例文件：[`errors/e0605_invalid_cast.rs`](../errors/e0605_invalid_cast.rs) ｜ 修复版：[`errors/fixed/e0605_invalid_cast.rs`](../errors/fixed/e0605_invalid_cast.rs)

### E0609 结构体没有这个字段

**一句话**：字段名拼错或不存在。 **常见触发**：`p.y`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0609]: no field `y` on type `&P`
  --> errors/e0609_no_field.rs:18:7
   |
18 |     p.y
   |       ^ unknown field
   |
help: a field with a similar name exists
   |
18 -     p.y
18 +     p.x
   |
```

**编译器在说什么**："no field `y` on type `&P`"，附带可用字段列表。

**常见的错误直觉**：来自动态语言。

**地道修法**：对照结构体定义；需要动态字段用 `HashMap<String, V>`。

出错的代码：

```rust,compile_fail,E0609
pub struct P {
    pub x: i32,
}

pub fn get(p: &P) -> i32 {
    p.y
}

fn main() {}
```

修好之后：

```rust
pub struct P {
    pub x: i32,
}

pub fn get(p: &P) -> i32 {
    p.x
}

fn main() {}
```

示例文件：[`errors/e0609_no_field.rs`](../errors/e0609_no_field.rs) ｜ 修复版：[`errors/fixed/e0609_no_field.rs`](../errors/fixed/e0609_no_field.rs)

### E0614 对不是指针的值解引用

**一句话**：`*x` 只能用于引用、智能指针。 **常见触发**：`fn f(x: u32) -> u32 { *x }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0614]: type `u32` cannot be dereferenced
  --> errors/e0614_deref_non_pointer.rs:14:5
   |
14 |     *x
   |     ^^ can't be dereferenced
```

**编译器在说什么**："type `u32` cannot be dereferenced"。

**常见的错误直觉**：在迭代器闭包里到处写 `*x`，养成了习惯。

**地道修法**：检查类型：是 `&u32` 才需要 `*`。

出错的代码：

```rust,compile_fail,E0614
pub fn f(x: u32) -> u32 {
    *x
}

fn main() {}
```

修好之后：

```rust
pub fn f(x: u32) -> u32 {
    x
}

fn main() {}
```

示例文件：[`errors/e0614_deref_non_pointer.rs`](../errors/e0614_deref_non_pointer.rs) ｜ 修复版：[`errors/fixed/e0614_deref_non_pointer.rs`](../errors/fixed/e0614_deref_non_pointer.rs)

### E0618 把不是函数的东西当函数调用

**一句话**：值后面写了 `()`，但它不是函数/闭包。 **常见触发**：`let x = 1; x();`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0618]: expected function, found `{integer}`
  --> errors/e0618_call_non_function.rs:15:5
   |
14 |     let x = 1;
   |         - `x` has type `{integer}`
15 |     x();
   |     ^--
   |     |
   |     call expression requires function
```

**编译器在说什么**："expected function, found `{integer}`"。

**常见的错误直觉**：手滑，或变量名与函数名冲突（局部变量遮蔽了同名函数）。

**地道修法**：检查是否有同名局部变量遮蔽了函数。

出错的代码：

```rust,compile_fail,E0618
pub fn demo() {
    let x = 1;
    x();
}

fn main() {}
```

修好之后：

```rust
pub fn demo() -> i32 {
    let x = || 1;
    x()
}

fn main() {}
```

示例文件：[`errors/e0618_call_non_function.rs`](../errors/e0618_call_non_function.rs) ｜ 修复版：[`errors/fixed/e0618_call_non_function.rs`](../errors/fixed/e0618_call_non_function.rs)

### E0658 使用了尚未稳定的特性

**一句话**：该语法/API 只在 nightly 编译器中可用。 **常见触发**：`type T = !;`（never 类型作为通用类型）。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0658]: the `!` type is experimental
  --> errors/e0658_unstable_feature.rs:13:18
   |
13 | pub type Never = !;
   |                  ^
   |
   = note: see issue #35121 <https://github.com/rust-lang/rust/issues/35121> for more information
```

**编译器在说什么**："the `!` type is experimental"，note 指向 tracking issue 编号。

**常见的错误直觉**：在博客或 RFC 里读到了新特性就直接用。

**地道修法**：查特性的 tracking issue；用稳定替代；确实要用就切 nightly（`rustup` 工具链，本机 Homebrew 版没有）。生产代码尽量不要依赖。

出错的代码：

```rust,compile_fail,E0658
pub type Never = !;

fn main() {}
```

修好之后：

```rust
pub type Never = std::convert::Infallible;

fn main() {}
```

示例文件：[`errors/e0658_unstable_feature.rs`](../errors/e0658_unstable_feature.rs) ｜ 修复版：[`errors/fixed/e0658_unstable_feature.rs`](../errors/fixed/e0658_unstable_feature.rs)

### E0689 对类型未定的数字字面量调用方法

**一句话**：`2.0` 可能是 f32 也可能是 f64，编译器不替你决定。 **常见触发**：`2.0.powi(2)`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0689]: can't call method `powi` on ambiguous numeric type `{float}`
  --> errors/e0689_ambiguous_numeric.rs:14:9
   |
14 |     2.0.powi(2)
   |         ^^^^
   |
help: you must specify a concrete type for this numeric value, like `f32`
   |
14 |     2.0_f32.powi(2)
   |        ++++
```

**编译器在说什么**："can't call method `powi` on ambiguous numeric type `{float}`"，help 建议给字面量加类型后缀。

**常见的错误直觉**：以为字面量显然是 f64。

**地道修法**：`2.0_f64.powi(2)` 或 `let x: f64 = 2.0; x.powi(2)`。

出错的代码：

```rust,compile_fail,E0689
pub fn square() -> f64 {
    2.0.powi(2)
}

fn main() {}
```

修好之后：

```rust
pub fn square() -> f64 {
    2.0_f64.powi(2)
}

fn main() {}
```

示例文件：[`errors/e0689_ambiguous_numeric.rs`](../errors/e0689_ambiguous_numeric.rs) ｜ 修复版：[`errors/fixed/e0689_ambiguous_numeric.rs`](../errors/fixed/e0689_ambiguous_numeric.rs)

## 分类：trait 与 impl

trait 错误多半是在说：**这个类型没有实现你需要的能力**。先读 `the trait bound ... is not satisfied` 这句，再看 note 里列出的候选实现。

### E0038 trait 不能做成 trait object（dyn 不兼容）

**一句话**：方法返回 Self 或带泛型，虚表无法表示。 **常见触发**：`trait Cl { fn dup(&self) -> Self; }` 然后 `&dyn Cl`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0038]: the trait `Cl` is not dyn compatible
  --> errors/e0038_not_dyn_compatible.rs:17:15
   |
17 | pub fn f(_x: &dyn Cl) {}
   |               ^^^^^^ `Cl` is not dyn compatible
   |
note: for a trait to be dyn compatible it needs to allow building a vtable
      for more information, visit <https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility>
  --> errors/e0038_not_dyn_compatible.rs:14:22
   |
13 | pub trait Cl {
   |           -- this trait is not dyn compatible...
14 |     fn dup(&self) -> Self;
   |                      ^^^^ ...because method `dup` references the `Self` type in its return type
   = help: consider moving `dup` to another trait
```

**编译器在说什么**："the trait `Cl` is not dyn compatible"，并列出是哪个方法使它不兼容。

**常见的错误直觉**：以为任何 trait 都能当接口使用。

**地道修法**：排除出问题的方法：`fn dup(&self) -> Self where Self: Sized;`；或者设计时用泛型 `fn f<T: Cl>(x: &T)` 而不是 `dyn`。

出错的代码：

```rust,compile_fail,E0038
pub trait Cl {
    fn dup(&self) -> Self;
}

pub fn f(_x: &dyn Cl) {}

fn main() {}
```

修好之后：

```rust
pub trait Cl {
    fn dup(&self) -> Self
    where
        Self: Sized;
}

pub fn f(_x: &dyn Cl) {}

fn main() {}
```

示例文件：[`errors/e0038_not_dyn_compatible.rs`](../errors/e0038_not_dyn_compatible.rs) ｜ 修复版：[`errors/fixed/e0038_not_dyn_compatible.rs`](../errors/fixed/e0038_not_dyn_compatible.rs)

### E0046 impl 漏掉了 trait 的必需方法

**一句话**：实现 trait 必须提供所有没有默认实现的项。 **常见触发**：`impl Shape for Sq` 只写了 `area`，漏了 `name`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0046]: not all trait items implemented, missing: `name`
  --> errors/e0046_missing_trait_items.rs:20:1
   |
15 |     fn name(&self) -> String;
   |     ------------------------- `name` from trait
...
20 | impl Shape for Sq {
   | ^^^^^^^^^^^^^^^^^ missing `name` in implementation
```

**编译器在说什么**："not all trait items implemented, missing: `name`"，并指出 trait 里定义该方法的位置。

**常见的错误直觉**：只想实现自己用得到的那一部分（Java 的 abstract class 也不让你这样）。

**地道修法**：补全；很多实现都一样时，在 trait 里给默认方法体，impl 里就可以省略。

出错的代码：

```rust,compile_fail,E0046
pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
}

pub struct Sq(pub f64);

impl Shape for Sq {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

fn main() {}
```

修好之后：

```rust
pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
}

pub struct Sq(pub f64);

impl Shape for Sq {
    fn area(&self) -> f64 {
        self.0 * self.0
    }

    fn name(&self) -> String {
        "square".to_string()
    }
}

fn main() {}
```

示例文件：[`errors/e0046_missing_trait_items.rs`](../errors/e0046_missing_trait_items.rs) ｜ 修复版：[`errors/fixed/e0046_missing_trait_items.rs`](../errors/fixed/e0046_missing_trait_items.rs)

### E0053 impl 里方法签名和 trait 声明不一致

**一句话**：参数/返回类型、&self/&mut self 必须与 trait 完全一致。 **常见触发**：trait 里是 `x: i32`，impl 里写成 `x: u32`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0053]: method `f` has an incompatible type for trait
  --> errors/e0053_incompatible_signature.rs:20:21
   |
20 |     fn f(&self, _x: u32) {}
   |                     ^^^ expected `i32`, found `u32`
   |
note: type in trait
  --> errors/e0053_incompatible_signature.rs:14:20
   |
14 |     fn f(&self, x: i32);
   |                    ^^^
   = note: expected signature `fn(&S, i32)`
              found signature `fn(&S, u32)`
help: change the parameter type to match the trait
   |
20 -     fn f(&self, _x: u32) {}
20 +     fn f(&self, _x: i32) {}
   |
```

**编译器在说什么**："method `f` has an incompatible type for trait"，同时列出 expected/found 两种签名。

**常见的错误直觉**：觉得 u32 更合适就换了。

**地道修法**：先改 trait（若合理），再改所有 impl；或在 impl 里转换类型。

出错的代码：

```rust,compile_fail,E0053
pub trait T {
    fn f(&self, x: i32);
}

pub struct S;

impl T for S {
    fn f(&self, _x: u32) {}
}

fn main() {}
```

修好之后：

```rust
pub trait T {
    fn f(&self, x: i32);
}

pub struct S;

impl T for S {
    fn f(&self, _x: i32) {}
}

fn main() {}
```

示例文件：[`errors/e0053_incompatible_signature.rs`](../errors/e0053_incompatible_signature.rs) ｜ 修复版：[`errors/fixed/e0053_incompatible_signature.rs`](../errors/fixed/e0053_incompatible_signature.rs)

### E0116 不能给外部类型写固有 impl

**一句话**：`impl Vec<i32> { .. }` 只能写在定义 Vec 的 crate 里。 **常见触发**：`impl Vec<i32> { pub fn total(&self) -> i32 {..} }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0116]: cannot define inherent `impl` for a type outside of the crate where the type is defined
  --> errors/e0116_inherent_impl_on_foreign_type.rs:13:1
   |
13 | impl Vec<i32> {
   | ^^^^^^^^^^^^^ impl for type defined outside of crate
   |
   = help: consider defining a trait and implementing it for the type or using a newtype wrapper like `struct MyType(ExternalType);` and implement it
   = note: for more details about the orphan rules, see <https://doc.rust-lang.org/reference/items/implementations.html?highlight=orphan#orphan-rules>
```

**编译器在说什么**："cannot define inherent `impl` for a type outside of the crate where the type is defined"，help 建议使用 trait。

**常见的错误直觉**：来自 Ruby/Swift/C# 的"打开类/扩展方法"。

**地道修法**：扩展 trait 模式（extension trait）：`pub trait VecExt { fn total(&self) -> i32; } impl VecExt for Vec<i32> {..}`，使用时 `use` 这个 trait。社区 crate 如 `itertools` 就是这么做的。

出错的代码：

```rust,compile_fail,E0116
impl Vec<i32> {
    pub fn total(&self) -> i32 {
        self.iter().sum()
    }
}

fn main() {}
```

修好之后：

```rust
pub trait VecExt {
    fn total(&self) -> i32;
}

impl VecExt for Vec<i32> {
    fn total(&self) -> i32 {
        self.iter().sum()
    }
}

fn main() {}
```

示例文件：[`errors/e0116_inherent_impl_on_foreign_type.rs`](../errors/e0116_inherent_impl_on_foreign_type.rs) ｜ 修复版：[`errors/fixed/e0116_inherent_impl_on_foreign_type.rs`](../errors/fixed/e0116_inherent_impl_on_foreign_type.rs)

### E0117 孤儿规则：不能给外部类型实现外部 trait

**一句话**：trait 和类型至少有一个定义在当前 crate。 **常见触发**：`impl Display for Vec<i32>`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
  --> errors/e0117_orphan_rule.rs:15:1
   |
15 | impl fmt::Display for Vec<i32> {
   | ^^^^^^^^^^^^^^^^^^^^^^--------
   |                       |
   |                       `Vec` is not defined in the current crate
   |
   = note: impl doesn't have any local type before any uncovered type parameters
   = note: for more information see https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules
   = note: define and implement a trait or new type instead
```

**编译器在说什么**："only traits defined in the current crate can be implemented for types defined outside of the crate"。

**常见的错误直觉**：想给标准库类型"加功能"（Swift 的 extension、Kotlin 的扩展函数可以）。

**地道修法**：newtype：`pub struct Wrapper(pub Vec<i32>);`，给 Wrapper 实现 Display；想给外部类型加方法，定义自己的"扩展 trait"。

出错的代码：

```rust,compile_fail,E0117
use std::fmt;

impl fmt::Display for Vec<i32> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "vec")
    }
}

fn main() {}
```

修好之后：

```rust
use std::fmt;

pub struct Wrapper(pub Vec<i32>);

impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{} items]", self.0.len())
    }
}

fn main() {}
```

> 🧠 对比：Swift 的 extension 可以给任何类型加协议实现；Rust 为了全局一致性（coherence）禁止这样做。

示例文件：[`errors/e0117_orphan_rule.rs`](../errors/e0117_orphan_rule.rs) ｜ 修复版：[`errors/fixed/e0117_orphan_rule.rs`](../errors/fixed/e0117_orphan_rule.rs)

### E0119 两个 impl 重叠

**一句话**：同一个类型可能同时匹配两个 impl。 **常见触发**：`impl<T> Hello for T {}` 加 `impl Hello for i32 {}`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0119]: conflicting implementations of trait `Hello` for type `i32`
  --> errors/e0119_conflicting_impls.rs:17:1
   |
15 | impl<T> Hello for T {}
   | ------------------- first implementation here
16 |
17 | impl Hello for i32 {}
   | ^^^^^^^^^^^^^^^^^^ conflicting implementation for `i32`
```

**编译器在说什么**："conflicting implementations of trait `Hello` for type `i32`"，指出与哪个 impl 冲突。

**常见的错误直觉**：想"提供一个通用默认实现，再对个别类型覆盖"（类似继承）。

**地道修法**：缩小泛型 impl 的范围（`T: SomeTrait`），或者只写具体实现。

出错的代码：

```rust,compile_fail,E0119
pub trait Hello {}

impl<T> Hello for T {}

impl Hello for i32 {}

fn main() {}
```

修好之后：

```rust
pub trait Hello {}

impl Hello for i32 {}

impl Hello for String {}

fn main() {}
```

示例文件：[`errors/e0119_conflicting_impls.rs`](../errors/e0119_conflicting_impls.rs) ｜ 修复版：[`errors/fixed/e0119_conflicting_impls.rs`](../errors/fixed/e0119_conflicting_impls.rs)

### E0191 dyn Trait 缺少关联类型

**一句话**：`dyn Iterator` 必须说明 Item 是什么。 **常见触发**：`Box<dyn Iterator>`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0191]: the value of the associated type `Item` in `Iterator` must be specified
  --> errors/e0191_missing_assoc_type.rs:13:22
   |
13 | pub fn f(_i: Box<dyn Iterator>) {}
   |                      ^^^^^^^^
   |
help: specify the associated type
   |
13 | pub fn f(_i: Box<dyn Iterator<Item = /* Type */>>) {}
   |                              +++++++++++++++++++
```

**编译器在说什么**："the value of the associated type `Item` in `Iterator` must be specified"。

**常见的错误直觉**：忘了迭代器是带关联类型的。

**地道修法**：写成 `dyn Iterator<Item = T>`。

出错的代码：

```rust,compile_fail,E0191
pub fn f(_i: Box<dyn Iterator>) {}

fn main() {}
```

修好之后：

```rust
pub fn f(_i: Box<dyn Iterator<Item = i32>>) {}

fn main() {}
```

示例文件：[`errors/e0191_missing_assoc_type.rs`](../errors/e0191_missing_assoc_type.rs) ｜ 修复版：[`errors/fixed/e0191_missing_assoc_type.rs`](../errors/fixed/e0191_missing_assoc_type.rs)

### E0201 trait impl 里重复定义了同一个方法

**一句话**：一个 impl 块里同名项只能出现一次。 **常见触发**：`impl T for S { fn f(&self){} fn f(&self){} }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0201]: duplicate definitions with name `f`:
  --> errors/e0201_duplicate_in_trait_impl.rs:21:5
   |
16 |     fn f(&self);
   |     ------------ item in trait
...
20 |     fn f(&self) {}
   |     -------------- previous definition here
21 |     fn f(&self) {}
   |     ^^^^^^^^^^^^^^ duplicate definition
```

**编译器在说什么**："duplicate definitions with name `f`"。

**常见的错误直觉**：多半是复制粘贴的结果。

**地道修法**：删掉其一。

出错的代码：

```rust,compile_fail,E0201
pub struct S;

pub trait T {
    fn f(&self);
}

impl T for S {
    fn f(&self) {}
    fn f(&self) {}
}

fn main() {}
```

修好之后：

```rust
pub struct S;

pub trait T {
    fn f(&self);
}

impl T for S {
    fn f(&self) {}
}

fn main() {}
```

示例文件：[`errors/e0201_duplicate_in_trait_impl.rs`](../errors/e0201_duplicate_in_trait_impl.rs) ｜ 修复版：[`errors/fixed/e0201_duplicate_in_trait_impl.rs`](../errors/fixed/e0201_duplicate_in_trait_impl.rs)

### E0225 dyn 里不能同时放两个普通 trait

**一句话**：trait object 最多一个"主 trait"，其余只能是 Send/Sync 等 auto trait。 **常见触发**：`Box<dyn Display + Debug>`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0225]: only auto traits can be used as additional traits in a trait object
  --> errors/e0225_multiple_non_auto_traits.rs:15:35
   |
15 | pub fn show(_x: Box<dyn Display + Debug>) {}
   |                         -------   ^^^^^ additional non-auto trait
   |                         |
   |                         first non-auto trait
   |
   = help: consider creating a new trait with all of these as supertraits and using that trait here instead: `trait NewTrait: std::fmt::Display + Debug {}`
   = note: auto-traits like `Send` and `Sync` are traits that have special properties; for more information on them, visit <https://doc.rust-lang.org/reference/special-types-and-traits.html#auto-traits>
```

**编译器在说什么**："only auto traits can be used as additional traits in a trait object"。

**常见的错误直觉**：以为 `+` 能拼任意 trait。

**地道修法**：`trait Both: Display + Debug {}` 加一个 blanket impl，再用 `dyn Both`。

出错的代码：

```rust,compile_fail,E0225
use std::fmt::{Debug, Display};

pub fn show(_x: Box<dyn Display + Debug>) {}

fn main() {}
```

修好之后：

```rust
use std::fmt::{Debug, Display};

pub trait Both: Display + Debug {}

impl<T: Display + Debug> Both for T {}

pub fn show(_x: Box<dyn Both>) {}

fn main() {}
```

示例文件：[`errors/e0225_multiple_non_auto_traits.rs`](../errors/e0225_multiple_non_auto_traits.rs) ｜ 修复版：[`errors/fixed/e0225_multiple_non_auto_traits.rs`](../errors/fixed/e0225_multiple_non_auto_traits.rs)

### E0277 collect 的目标集合与元素类型对不上

**一句话**：`Vec<i32>` 不能由产生 String 的迭代器构造。 **常见触发**：`let v: Vec<i32> = (0..3).map(|x| x.to_string()).collect();`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0277]: a value of type `Vec<i32>` cannot be built from an iterator over elements of type `String`
    --> errors/e0277_collect_wrong_item.rs:14:53
     |
  14 |     let v: Vec<i32> = (0..3).map(|x| x.to_string()).collect();
     |                                                     ^^^^^^^ value of type `Vec<i32>` cannot be built from `std::iter::Iterator<Item=String>`
     |
   = (后面还有一段指向标准库源码的 help/note，这里省略)
```

**编译器在说什么**："a value of type `Vec<i32>` cannot be built from an iterator over elements of type `String`"。

**常见的错误直觉**：以为 collect 会帮你转换类型。

**地道修法**：对齐类型：要么收集成 `Vec<String>`，要么在 map 里不做 `to_string`。

出错的代码：

```rust,compile_fail,E0277
pub fn demo() -> Vec<i32> {
    let v: Vec<i32> = (0..3).map(|x| x.to_string()).collect();
    v
}

fn main() {}
```

修好之后：

```rust
pub fn demo() -> Vec<String> {
    let v: Vec<String> = (0..3).map(|x| x.to_string()).collect();
    v
}

fn main() {}
```

示例文件：[`errors/e0277_collect_wrong_item.rs`](../errors/e0277_collect_wrong_item.rs) ｜ 修复版：[`errors/fixed/e0277_collect_wrong_item.rs`](../errors/fixed/e0277_collect_wrong_item.rs)

### E0277 没有 derive(Debug) 就用 {:?} 打印

**一句话**：`{:?}` 需要 `Debug`。 **常见触发**：`println!("{:?}", p)`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0277]: `P` doesn't implement `Debug`
  --> errors/e0277_debug_missing.rs:19:22
   |
19 |     println!("{:?}", p);
   |               ----   ^ `P` cannot be formatted using `{:?}` because it doesn't implement `Debug`
   |               |
   |               required by this formatting parameter
   |
   = help: the trait `Debug` is not implemented for `P`
   = note: add `#[derive(Debug)]` to `P` or manually `impl Debug for P`
help: consider annotating `P` with `#[derive(Debug)]`
   |
13 + #[derive(Debug)]
14 | pub struct P {
   |
```

**编译器在说什么**："`P` doesn't implement `Debug`"，help 直接给出 `#[derive(Debug)]`。

**常见的错误直觉**：以为所有类型都有 `toString`。

**地道修法**：加 `#[derive(Debug)]`。注意：所有字段的类型也必须实现 Debug。

出错的代码：

```rust,compile_fail,E0277
pub struct P {
    pub x: i32,
}

pub fn demo() {
    let p = P { x: 1 };
    println!("{:?}", p);
}

fn main() {}
```

修好之后：

```rust
#[derive(Debug)]
pub struct P {
    pub x: i32,
}

pub fn demo() {
    let p = P { x: 1 };
    println!("{:?}", p);
}

fn main() {}
```

示例文件：[`errors/e0277_debug_missing.rs`](../errors/e0277_debug_missing.rs) ｜ 修复版：[`errors/fixed/e0277_debug_missing.rs`](../errors/fixed/e0277_debug_missing.rs)

### E0277 derive 的前提：每个字段也要实现该 trait

**一句话**：`#[derive(Clone)]` 要求所有字段都是 Clone。 **常见触发**：外层结构体 derive Clone，内层没有。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0277]: the trait bound `Inner: Clone` is not satisfied
  --> errors/e0277_derive_field_missing_trait.rs:17:5
   |
15 | #[derive(Clone)]
   |          ----- in this derive macro expansion
16 | pub struct Outer {
17 |     pub i: Inner,
   |     ^^^^^^^^^^^^ the trait `Clone` is not implemented for `Inner`
   |
help: consider annotating `Inner` with `#[derive(Clone)]`
   |
13 + #[derive(Clone)]
14 | pub struct Inner;
   |
```

**编译器在说什么**："the trait bound `Inner: Clone` is not satisfied"，指向 derive 展开处的字段。

**常见的错误直觉**：以为 derive 能凭空造出能力。

**地道修法**：给所有字段类型 derive，或手写 impl。

出错的代码：

```rust,compile_fail,E0277
pub struct Inner;

#[derive(Clone)]
pub struct Outer {
    pub i: Inner,
}

fn main() {}
```

修好之后：

```rust
#[derive(Clone)]
pub struct Inner;

#[derive(Clone)]
pub struct Outer {
    pub i: Inner,
}

fn main() {}
```

示例文件：[`errors/e0277_derive_field_missing_trait.rs`](../errors/e0277_derive_field_missing_trait.rs) ｜ 修复版：[`errors/fixed/e0277_derive_field_missing_trait.rs`](../errors/fixed/e0277_derive_field_missing_trait.rs)

### E0277 结构体没有实现 Display 就用 {} 打印

**一句话**：`{}` 需要 `Display`，自定义类型不会自动拥有。 **常见触发**：`println!("{}", p)`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0277]: `P` doesn't implement `std::fmt::Display`
  --> errors/e0277_display_missing.rs:16:20
   |
16 |     println!("{}", P);
   |               --   ^ `P` cannot be formatted with the default formatter
   |               |
   |               required by this formatting parameter
   |
help: the trait `std::fmt::Display` is not implemented for `P`
  --> errors/e0277_display_missing.rs:13:1
   |
13 | pub struct P;
   | ^^^^^^^^^^^^
   = note: in format strings you may be able to use `{:?}` (or {:#?} for pretty-print) instead
```

**编译器在说什么**："`P` doesn't implement `std::fmt::Display`"，note 提到可以用 `{:?}`。

**常见的错误直觉**：Python 的 `print(obj)` 总能打印点什么。

**地道修法**：手写 `impl fmt::Display`；调试用途 derive Debug 就够了。

出错的代码：

```rust,compile_fail,E0277
pub struct P;

pub fn demo() {
    println!("{}", P);
}

fn main() {}
```

修好之后：

```rust
use std::fmt;

pub struct P;

impl fmt::Display for P {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "P")
    }
}

pub fn demo() {
    println!("{}", P);
}

fn main() {}
```

示例文件：[`errors/e0277_display_missing.rs`](../errors/e0277_display_missing.rs) ｜ 修复版：[`errors/fixed/e0277_display_missing.rs`](../errors/fixed/e0277_display_missing.rs)

### E0277 在返回 () 的函数里使用 ?

**一句话**：`?` 要把错误向上返回，所在函数的返回类型必须能装下这个错误。 **常见触发**：在 `fn main()` 或 `fn demo()` 里 `let n: i32 = s.parse()?;`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
  --> errors/e0277_question_in_unit_fn.rs:14:29
   |
13 | pub fn demo() {
   | ------------- this function should return `Result` or `Option` to accept `?`
14 |     let n: i32 = "5".parse()?;
   |                             ^ cannot use the `?` operator in a function that returns `()`
   |
help: consider adding return type
   |
13 ~ pub fn demo() -> Result<(), Box<dyn std::error::Error>> {
14 |     let n: i32 = "5".parse()?;
15 |     println!("{n}");
16 +     Ok(())
   |
```

**编译器在说什么**："the `?` operator can only be used in a function that returns `Result` or `Option`"。

**常见的错误直觉**：想"简单点处理错误"。

**地道修法**：返回 `Result<(), Box<dyn Error>>`（`main` 也可以这么写），或用 `anyhow::Result<()>`（第三方，见 ch09）。

出错的代码：

```rust,compile_fail,E0277
pub fn demo() {
    let n: i32 = "5".parse()?;
    println!("{n}");
}

fn main() {}
```

修好之后：

```rust
pub fn demo() -> Result<(), std::num::ParseIntError> {
    let n: i32 = "5".parse()?;
    println!("{n}");
    Ok(())
}

fn main() {}
```

示例文件：[`errors/e0277_question_in_unit_fn.rs`](../errors/e0277_question_in_unit_fn.rs) ｜ 修复版：[`errors/fixed/e0277_question_in_unit_fn.rs`](../errors/fixed/e0277_question_in_unit_fn.rs)

### E0277 在返回 Result 的函数里对 Option 使用 ?

**一句话**：`?` 不会自动把 None 变成某个 Err。 **常见触发**：`fn f(v: &[i32]) -> Result<i32, String> { let x = v.first()?; .. }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0277]: the `?` operator can only be used on `Result`s, not `Option`s, in a function that returns `Result`
  --> errors/e0277_question_option_in_result.rs:14:22
   |
13 | pub fn head(v: &[i32]) -> Result<i32, String> {
   | --------------------------------------------- this function returns a `Result`
14 |     let x = v.first()?;
   |                      ^ use `.ok_or(...)?` to provide an error compatible with `Result<i32, String>`
```

**编译器在说什么**："the `?` operator can only be used on `Result`s ... in a function that returns `Result`"。

**常见的错误直觉**：以为 `?` 通吃所有"可能失败"的类型。

**地道修法**：`v.first().ok_or("empty".to_string())?`；反方向用 `.ok()`。

出错的代码：

```rust,compile_fail,E0277
pub fn head(v: &[i32]) -> Result<i32, String> {
    let x = v.first()?;
    Ok(*x)
}

fn main() {}
```

修好之后：

```rust
pub fn head(v: &[i32]) -> Result<i32, String> {
    let x = v.first().ok_or("empty".to_string())?;
    Ok(*x)
}

fn main() {}
```

示例文件：[`errors/e0277_question_option_in_result.rs`](../errors/e0277_question_option_in_result.rs) ｜ 修复版：[`errors/fixed/e0277_question_option_in_result.rs`](../errors/fixed/e0277_question_option_in_result.rs)

### E0277 对 f64 调用 sort

**一句话**：f64 只有 `PartialOrd`（因为 NaN），没有全序 `Ord`。 **常见触发**：`let mut v = vec![2.0, 1.0]; v.sort();`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0277]: the trait bound `f64: Ord` is not satisfied
   --> errors/e0277_sort_floats.rs:15:7
    |
 15 |     v.sort();
    |       ^^^^ the trait `Ord` is not implemented for `f64`
    |
    = help: the following other types implement trait `Ord`:
              i128
              i16
              i32
              i64
              i8
              isize
              u128
              u16
            and 4 others
   = (后面还有一段指向标准库源码的 help/note，这里省略)
```

**编译器在说什么**："the trait bound `f64: Ord` is not satisfied"。

**常见的错误直觉**：排序数字天经地义。

**地道修法**：用 `sort_by` + `f64::total_cmp`（把 NaN 也排进去）或 `partial_cmp(...).unwrap()`（遇到 NaN 会 panic）。

出错的代码：

```rust,compile_fail,E0277
pub fn demo() -> Vec<f64> {
    let mut v: Vec<f64> = vec![2.0, 1.0];
    v.sort();
    v
}

fn main() {}
```

修好之后：

```rust
pub fn demo() -> Vec<f64> {
    let mut v: Vec<f64> = vec![2.0, 1.0];
    v.sort_by(|a, b| a.total_cmp(b));
    v
}

fn main() {}
```

示例文件：[`errors/e0277_sort_floats.rs`](../errors/e0277_sort_floats.rs) ｜ 修复版：[`errors/fixed/e0277_sort_floats.rs`](../errors/fixed/e0277_sort_floats.rs)

### E0369 自定义类型不能直接用 ==、+ 等运算符

**一句话**：运算符是 trait 的语法糖，类型没有实现对应 trait。 **常见触发**：`a == b`，其中类型没有 `PartialEq`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0369]: binary operation `==` cannot be applied to type `&P`
  --> errors/e0369_binary_op_missing.rs:18:7
   |
18 |     a == b
   |     - ^^ - &P
   |     |
   |     &P
   |
note: an implementation of `PartialEq` might be missing for `P`
  --> errors/e0369_binary_op_missing.rs:13:1
   |
13 | pub struct P {
   | ^^^^^^^^^^^^ must implement `PartialEq`
help: consider annotating `P` with `#[derive(PartialEq)]`
   |
13 + #[derive(PartialEq)]
14 | pub struct P {
   |
```

**编译器在说什么**："binary operation `==` cannot be applied to type `&P`"，help 提示 derive PartialEq。

**常见的错误直觉**：来自 Python/Java 的"对象总能比较"（那里默认比较身份而不是内容）。

**地道修法**：derive 一个就行；浮点字段整个类型只能 derive `PartialEq`（不能 `Eq`）。

出错的代码：

```rust,compile_fail,E0369
pub struct P {
    pub x: i32,
}

pub fn same(a: &P, b: &P) -> bool {
    a == b
}

fn main() {}
```

修好之后：

```rust
#[derive(PartialEq)]
pub struct P {
    pub x: i32,
}

pub fn same(a: &P, b: &P) -> bool {
    a == b
}

fn main() {}
```

示例文件：[`errors/e0369_binary_op_missing.rs`](../errors/e0369_binary_op_missing.rs) ｜ 修复版：[`errors/fixed/e0369_binary_op_missing.rs`](../errors/fixed/e0369_binary_op_missing.rs)

### E0404 impl ... for 后面的名字不是 trait

**一句话**：`impl X for Y` 里 X 必须是 trait。 **常见触发**：`impl Foo for Bar`，Foo 是结构体。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0404]: expected trait, found struct `Foo`
  --> errors/e0404_not_a_trait.rs:16:6
   |
16 | impl Foo for Bar {}
   |      ^^^ not a trait
   |
help: consider importing this trait instead
   |
13 + use crate::fixed::Foo;
   |
```

**编译器在说什么**："expected trait, found struct `Foo`"。

**常见的错误直觉**：想"继承"一个结构体。

**地道修法**：Rust 没有结构体继承，共享行为用 trait，共享数据用组合（字段）。

出错的代码：

```rust,compile_fail,E0404
pub struct Foo;
pub struct Bar;

impl Foo for Bar {}

fn main() {}
```

修好之后：

```rust
pub trait Foo {}
pub struct Bar;

impl Foo for Bar {}

fn main() {}
```

示例文件：[`errors/e0404_not_a_trait.rs`](../errors/e0404_not_a_trait.rs) ｜ 修复版：[`errors/fixed/e0404_not_a_trait.rs`](../errors/fixed/e0404_not_a_trait.rs)

### E0405 找不到这个 trait

**一句话**：trait 名拼错或没有导入。 **常见触发**：`T: Displey`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0405]: cannot find trait `Displey` in this scope
  --> errors/e0405_unknown_trait.rs:13:16
   |
13 | pub fn show<T: Displey>(_x: T) {}
   |                ^^^^^^^ not found in this scope
```

**编译器在说什么**："cannot find trait `Displey` in this scope"，help 给出相近的名字。

**常见的错误直觉**：凭记忆写名字。

**地道修法**：照 help 修正；标准库的 trait 多数在 prelude 里（Clone、Copy、Iterator…），`Display` 不在，需要 `use std::fmt::Display`。

出错的代码：

```rust,compile_fail,E0405
pub fn show<T: Displey>(_x: T) {}

fn main() {}
```

修好之后：

```rust
use std::fmt::Display;

pub fn show<T: Display>(_x: T) {}

fn main() {}
```

示例文件：[`errors/e0405_unknown_trait.rs`](../errors/e0405_unknown_trait.rs) ｜ 修复版：[`errors/fixed/e0405_unknown_trait.rs`](../errors/fixed/e0405_unknown_trait.rs)

### E0407 impl 里写了 trait 里没有的方法

**一句话**：trait impl 块只能包含该 trait 声明过的项。 **常见触发**：`impl A for S { fn b(&self) {} }`，而 A 没有 b。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0407]: method `b` is not a member of trait `A`
  --> errors/e0407_method_not_in_trait.rs:21:5
   |
21 |     fn b(&self) {}
   |     ^^^-^^^^^^^^^^
   |     |  |
   |     |  help: there is an associated function with a similar name: `a`
   |     not a member of trait `A`
```

**编译器在说什么**："method `b` is not a member of trait `A`"。

**常见的错误直觉**：以为 impl 块是"这个类型的所有方法的集合"。

**地道修法**：额外方法放进单独的固有 `impl S { }`，或者先在 trait 里添加。

出错的代码：

```rust,compile_fail,E0407
pub trait A {
    fn a(&self);
}

pub struct S;

impl A for S {
    fn a(&self) {}
    fn b(&self) {}
}

fn main() {}
```

修好之后：

```rust
pub trait A {
    fn a(&self);
}

pub struct S;

impl A for S {
    fn a(&self) {}
}

impl S {
    pub fn b(&self) {}
}

fn main() {}
```

示例文件：[`errors/e0407_method_not_in_trait.rs`](../errors/e0407_method_not_in_trait.rs) ｜ 修复版：[`errors/fixed/e0407_method_not_in_trait.rs`](../errors/fixed/e0407_method_not_in_trait.rs)

### E0437 impl 里多写了关联类型

**一句话**：trait 没有声明这个关联类型。 **常见触发**：`impl A for S { type X = i32; }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0437]: type `X` is not a member of trait `A`
  --> errors/e0437_type_not_member_of_trait.rs:18:5
   |
18 |     type X = i32;
   |     ^^^^^^^^^^^^^ not a member of trait `A`
```

**编译器在说什么**："type `X` is not a member of trait `A`"。

**常见的错误直觉**：抄了别的 trait 的 impl。

**地道修法**：对照 trait 定义。

出错的代码：

```rust,compile_fail,E0437
pub trait A {}

pub struct S;

impl A for S {
    type X = i32;
}

fn main() {}
```

修好之后：

```rust
pub trait A {
    type X;
}

pub struct S;

impl A for S {
    type X = i32;
}

fn main() {}
```

示例文件：[`errors/e0437_type_not_member_of_trait.rs`](../errors/e0437_type_not_member_of_trait.rs) ｜ 修复版：[`errors/fixed/e0437_type_not_member_of_trait.rs`](../errors/fixed/e0437_type_not_member_of_trait.rs)

### E0438 impl 里多写了关联常量

**一句话**：trait 没有声明这个关联常量。 **常见触发**：`impl A for S { const X: i32 = 1; }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0438]: const `X` is not a member of trait `A`
  --> errors/e0438_const_not_member_of_trait.rs:18:5
   |
18 |     const X: i32 = 1;
   |     ^^^^^^^^^^^^^^^^^ not a member of trait `A`
```

**编译器在说什么**："const `X` is not a member of trait `A`"。

**常见的错误直觉**：抄了别的 trait 的 impl。

**地道修法**：对照 trait 定义。

出错的代码：

```rust,compile_fail,E0438
pub trait A {}

pub struct S;

impl A for S {
    const X: i32 = 1;
}

fn main() {}
```

修好之后：

```rust
pub trait A {
    const X: i32;
}

pub struct S;

impl A for S {
    const X: i32 = 1;
}

fn main() {}
```

示例文件：[`errors/e0438_const_not_member_of_trait.rs`](../errors/e0438_const_not_member_of_trait.rs) ｜ 修复版：[`errors/fixed/e0438_const_not_member_of_trait.rs`](../errors/fixed/e0438_const_not_member_of_trait.rs)

### E0525 闭包只能调用一次，却被要求可以多次调用

**一句话**：闭包把捕获的值移走了（FnOnce），而函数要求 `Fn`。 **常见触发**：把 `move || drop(s)` 先存进变量 c，再 `call_twice(c)`，其中 `call_twice<F: Fn()>`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnOnce`
  --> errors/e0525_closure_fnonce_not_fn.rs:20:13
   |
20 |     let c = move || drop(s);
   |             ^^^^^^^      - closure is `FnOnce` because it moves the variable `s` out of its environment
   |             |
   |             this closure implements `FnOnce`, not `Fn`
21 |     call_twice(c);
   |     ---------- - the requirement to implement `Fn` derives from here
   |     |
   |     required by a bound introduced by this call
   |
note: required by a bound in `call_twice`
  --> errors/e0525_closure_fnonce_not_fn.rs:13:22
   |
13 | pub fn call_twice<F: Fn()>(f: F) {
   |                      ^^^^ required by this bound in `call_twice`
```

**编译器在说什么**："expected a closure that implements the `Fn` trait, but this closure only implements `FnOnce`"，label: "closure is `FnOnce` because it moves the variable `s` out of its environment"。如果闭包直接写在调用处（`call_twice(move || drop(s))`），本机 rustc 1.97 改报 E0507 『cannot move out of `s`, a captured variable in an `Fn` closure』，意思相同。

**常见的错误直觉**：以为闭包都可以反复调用。

**地道修法**：只调一次就写 `F: FnOnce()`；要调多次，闭包体里不要把捕获的值移出去（用借用或 clone）。

出错的代码：

```rust,compile_fail,E0525
pub fn call_twice<F: Fn()>(f: F) {
    f();
    f();
}

pub fn demo() {
    let s = String::from("a");
    let c = move || drop(s);
    call_twice(c);
}

fn main() {}
```

修好之后：

```rust
pub fn call_once<F: FnOnce()>(f: F) {
    f();
}

pub fn demo() {
    let s = String::from("a");
    call_once(move || drop(s));
}

fn main() {}
```

示例文件：[`errors/e0525_closure_fnonce_not_fn.rs`](../errors/e0525_closure_fnonce_not_fn.rs) ｜ 修复版：[`errors/fixed/e0525_closure_fnonce_not_fn.rs`](../errors/fixed/e0525_closure_fnonce_not_fn.rs)

### E0592 固有方法重复定义

**一句话**：同一个类型上两个同名固有方法。 **常见触发**：两个 `impl S` 块里各有一个 `fn f`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0592]: duplicate definitions with name `f`
  --> errors/e0592_duplicate_inherent_method.rs:16:5
   |
16 |     pub fn f() {}
   |     ^^^^^^^^^^ duplicate definitions for `f`
...
20 |     pub fn f() {}
   |     ---------- other definition for `f`
```

**编译器在说什么**："duplicate definitions with name `f`"，同时标出两处位置。

**常见的错误直觉**：想用"重载"。

**地道修法**：取不同名字（`new_with_x`），或使用泛型/trait 表达多种输入。

出错的代码：

```rust,compile_fail,E0592
pub struct S;

impl S {
    pub fn f() {}
}

impl S {
    pub fn f() {}
}

fn main() {}
```

修好之后：

```rust
pub struct S;

impl S {
    pub fn f() {}
}

impl S {
    pub fn g() {}
}

fn main() {}
```

示例文件：[`errors/e0592_duplicate_inherent_method.rs`](../errors/e0592_duplicate_inherent_method.rs) ｜ 修复版：[`errors/fixed/e0592_duplicate_inherent_method.rs`](../errors/fixed/e0592_duplicate_inherent_method.rs)

### E0599 方法存在，但泛型参数不满足它的约束

**一句话**：`Vec<T>` 的 clone 要求 `T: Clone`。 **常见触发**：对 `Vec<NoClone>` 调 `.clone()`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
   = (后面还有一段指向标准库源码的 help/note，这里省略)
```

**编译器在说什么**："the method `clone` exists for struct `Vec<Item>`, but its trait bounds were not satisfied"，并指出 `Item: Clone` 不成立。

**常见的错误直觉**：以为 Vec 自己就能 clone。

**地道修法**：`#[derive(Clone)]` 给元素类型。

出错的代码：

```rust,compile_fail,E0599
pub struct Item;

pub fn demo() {
    let v = vec![Item];
    let _w = v.clone();
}

fn main() {}
```

修好之后：

```rust
#[derive(Clone)]
pub struct Item;

pub fn demo() {
    let v = vec![Item];
    let _w = v.clone();
}

fn main() {}
```

示例文件：[`errors/e0599_trait_bounds_not_satisfied.rs`](../errors/e0599_trait_bounds_not_satisfied.rs) ｜ 修复版：[`errors/fixed/e0599_trait_bounds_not_satisfied.rs`](../errors/fixed/e0599_trait_bounds_not_satisfied.rs)

### E0599 方法来自一个没有引入作用域的 trait

**一句话**：要调用 trait 的方法，必须先把 trait `use` 进来。 **常见触发**：对 `Vec<u8>` 调 `write_all`，却没有 `use std::io::Write`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0599]: no method named `write_all` found for mutable reference `&mut Vec<u8>` in the current scope
  --> errors/e0599_trait_not_in_scope.rs:14:9
   |
14 |     buf.write_all(b"x").unwrap();
   |         ^^^^^^^^^
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `Write` which provides `write_all` is implemented but not in scope; perhaps you want to import it
   |
13 + use std::io::Write;
   |
help: there is a method `write` with a similar name
   |
14 -     buf.write_all(b"x").unwrap();
14 +     buf.write(b"x").unwrap();
   |
```

**编译器在说什么**："no method named `write_all` found ..."，help 写着 "trait `Write` which provides `write_all` is implemented but not in scope"。

**常见的错误直觉**：以为类型实现了 trait 就一定能直接调用。

**地道修法**：按 help 加 `use`。常见的"忘了 use"：`std::io::{Read, Write, BufRead}`、`std::fmt::Write`、`std::str::FromStr`。

出错的代码：

```rust,compile_fail,E0599
pub fn demo(buf: &mut Vec<u8>) {
    buf.write_all(b"x").unwrap();
}

fn main() {}
```

修好之后：

```rust
use std::io::Write;

pub fn demo(buf: &mut Vec<u8>) {
    buf.write_all(b"x").unwrap();
}

fn main() {}
```

示例文件：[`errors/e0599_trait_not_in_scope.rs`](../errors/e0599_trait_not_in_scope.rs) ｜ 修复版：[`errors/fixed/e0599_trait_not_in_scope.rs`](../errors/fixed/e0599_trait_not_in_scope.rs)

### E0746 函数不能直接返回 dyn Trait

**一句话**：返回类型必须有确定大小；`dyn Trait` 没有。 **常见触发**：`fn make() -> dyn Animal`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0746]: return type cannot be a trait object without pointer indirection
  --> errors/e0746_return_dyn_trait.rs:25:18
   |
25 | pub fn make() -> dyn Animal {
   |                  ^^^^^^^^^^ doesn't have a size known at compile-time
   |
help: consider returning an `impl Trait` instead of a `dyn Trait`
   |
25 - pub fn make() -> dyn Animal {
25 + pub fn make() -> impl Animal {
   |
help: alternatively, box the return type, and wrap all of the returned values in `Box::new`
   |
25 ~ pub fn make() -> Box<dyn Animal> {
26 ~     Box::new(Dog)
   |
```

**编译器在说什么**："return type cannot be a trait object without pointer indirection"，help 给出两种改法。

**常见的错误直觉**：来自面向对象语言，直接返回接口类型。

**地道修法**：返回单一具体类型就用 `impl Animal`（静态分发，零开销）；需要运行时在多种类型里选择就用 `Box<dyn Animal>`。

出错的代码：

```rust,compile_fail,E0746
pub trait Animal {
    fn name(&self) -> String;
}

pub struct Dog;

impl Animal for Dog {
    fn name(&self) -> String {
        "dog".to_string()
    }
}

pub fn make() -> dyn Animal {
    Dog
}

fn main() {}
```

修好之后：

```rust
pub trait Animal {
    fn name(&self) -> String;
}

pub struct Dog;

impl Animal for Dog {
    fn name(&self) -> String {
        "dog".to_string()
    }
}

pub fn make() -> Box<dyn Animal> {
    Box::new(Dog)
}

fn main() {}
```

示例文件：[`errors/e0746_return_dyn_trait.rs`](../errors/e0746_return_dyn_trait.rs) ｜ 修复版：[`errors/fixed/e0746_return_dyn_trait.rs`](../errors/fixed/e0746_return_dyn_trait.rs)

### E0782 trait 当类型用时必须写 dyn

**一句话**：2021 版起，`Box<Trait>` 必须写成 `Box<dyn Trait>`。 **常见触发**：`Box<Animal>`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0782]: expected a type, found a trait
  --> errors/e0782_missing_dyn.rs:17:18
   |
17 | pub fn f(_a: Box<Animal>) {}
   |                  ^^^^^^
   |
help: you can add the `dyn` keyword if you want a trait object
   |
17 | pub fn f(_a: Box<dyn Animal>) {}
   |                  +++
```

**编译器在说什么**："expected a type, found a trait"，help 建议 "you can add the `dyn` keyword"。

**常见的错误直觉**：看了旧教程（2018 之前不写 dyn）。

**地道修法**：加 `dyn`；想静态分发就用 `impl Trait` 或泛型。

出错的代码：

```rust,compile_fail,E0782
pub trait Animal {
    fn name(&self) -> String;
}

pub fn f(_a: Box<Animal>) {}

fn main() {}
```

修好之后：

```rust
pub trait Animal {
    fn name(&self) -> String;
}

pub fn f(_a: Box<dyn Animal>) {}

fn main() {}
```

示例文件：[`errors/e0782_missing_dyn.rs`](../errors/e0782_missing_dyn.rs) ｜ 修复版：[`errors/fixed/e0782_missing_dyn.rs`](../errors/fixed/e0782_missing_dyn.rs)

## 分类：泛型

泛型函数里的 `T` 只拥有约束里写明的能力。C++ 模板等实例化再报错，Rust 在**定义处**就报错。

### E0107 泛型参数个数不对

**一句话**：给类型提供了多余/缺少的泛型参数。 **常见触发**：`Option<i32, i32>`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0107]: enum takes 1 generic argument but 2 generic arguments were supplied
   --> errors/e0107_wrong_generic_count.rs:13:14
    |
 13 | pub fn f(_x: Option<i32, i32>) {}
    |              ^^^^^^    ----- help: remove the unnecessary generic argument
    |              |
    |              expected 1 generic argument
    |
   = (后面还有一段指向标准库源码的 help/note，这里省略)
```

**编译器在说什么**："enum takes 1 generic argument but 2 generic arguments were supplied"。

**常见的错误直觉**：把别的泛型类型的形状套了过来。

**地道修法**：看文档里的类型签名。

出错的代码：

```rust,compile_fail,E0107
pub fn f(_x: Option<i32, i32>) {}

fn main() {}
```

修好之后：

```rust
pub fn f(_x: Option<i32>) {}

fn main() {}
```

示例文件：[`errors/e0107_wrong_generic_count.rs`](../errors/e0107_wrong_generic_count.rs) ｜ 修复版：[`errors/fixed/e0107_wrong_generic_count.rs`](../errors/fixed/e0107_wrong_generic_count.rs)

### E0207 impl 的泛型参数没有被用到

**一句话**：impl 上声明的 `T` 必须出现在类型或 trait 里。 **常见触发**：`impl<T: Default> S { .. }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0207]: the type parameter `T` is not constrained by the impl trait, self type, or predicates
  --> errors/e0207_unconstrained_type_param.rs:15:6
   |
15 | impl<T: Default> S {
   |     -^----------
   |     ||
   |     |unconstrained type parameter
   |     help: remove the unused type parameter `T`
```

**编译器在说什么**："the type parameter `T` is not constrained by the impl trait, self type, or predicates"。

**常见的错误直觉**：想让方法"内部用"某个泛型。

**地道修法**：把泛型挪到方法上 `pub fn make<T: Default>() -> T`；或者让结构体带上 T。

出错的代码：

```rust,compile_fail,E0207
pub struct S;

impl<T: Default> S {
    pub fn make() -> i32 {
        0
    }
}

fn main() {}
```

修好之后：

```rust
pub struct S;

impl S {
    pub fn make<T: Default>() -> T {
        T::default()
    }
}

fn main() {}
```

示例文件：[`errors/e0207_unconstrained_type_param.rs`](../errors/e0207_unconstrained_type_param.rs) ｜ 修复版：[`errors/fixed/e0207_unconstrained_type_param.rs`](../errors/fixed/e0207_unconstrained_type_param.rs)

### E0277 泛型函数缺少 trait 约束

**一句话**：函数体用到了 T 没有声明过的能力。 **常见触发**：`fn show<T>(x: T) { println!("{x}"); }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0277]: `T` doesn't implement `std::fmt::Display`
  --> errors/e0277_missing_trait_bound.rs:14:15
   |
14 |     println!("{x}");
   |               ^^^ `T` cannot be formatted with the default formatter
   |
   = note: in format strings you may be able to use `{:?}` (or {:#?} for pretty-print) instead
help: consider restricting type parameter `T` with trait `Display`
   |
13 | pub fn show<T: std::fmt::Display>(x: T) {
   |              +++++++++++++++++++
```

**编译器在说什么**："`T` doesn't implement `std::fmt::Display`"，help: "consider restricting type parameter `T`"。

**常见的错误直觉**：C++ 模板会等到实例化才检查。

**地道修法**：加最小约束。参数多、约束长时改用 `where` 子句。

出错的代码：

```rust,compile_fail,E0277
pub fn show<T>(x: T) {
    println!("{x}");
}

fn main() {}
```

修好之后：

```rust
pub fn show<T: std::fmt::Display>(x: T) {
    println!("{x}");
}

fn main() {}
```

示例文件：[`errors/e0277_missing_trait_bound.rs`](../errors/e0277_missing_trait_bound.rs) ｜ 修复版：[`errors/fixed/e0277_missing_trait_bound.rs`](../errors/fixed/e0277_missing_trait_bound.rs)

### E0308 泛型函数里返回了具体类型

**一句话**：`T` 是调用者决定的类型，函数体不能擅自返回 i32。 **常见触发**：`fn zero<T>() -> T { 0 }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0308]: mismatched types
  --> errors/e0308_generic_return.rs:14:5
   |
13 | pub fn zero<T>() -> T {
   |             -       - expected `T` because of return type
   |             |
   |             expected this type parameter
14 |     0
   |     ^ expected type parameter `T`, found integer
   |
   = note: expected type parameter `T`
                        found type `{integer}`
   = note: the caller chooses a type for `T` which can be different from `i32`
```

**编译器在说什么**："expected type parameter `T`, found integer"。

**常见的错误直觉**：把泛型当成"任意类型"，类似 TypeScript 的 any。

**地道修法**：用 trait 约束描述需要的能力：`T: Default`、`T: From<i32>`、`T: num::Zero`（第三方）等。

出错的代码：

```rust,compile_fail,E0308
pub fn zero<T>() -> T {
    0
}

fn main() {}
```

修好之后：

```rust
pub fn zero<T: Default>() -> T {
    T::default()
}

fn main() {}
```

示例文件：[`errors/e0308_generic_return.rs`](../errors/e0308_generic_return.rs) ｜ 修复版：[`errors/fixed/e0308_generic_return.rs`](../errors/fixed/e0308_generic_return.rs)

### E0369 泛型 T 不能直接相加

**一句话**：没有约束的 T 没有任何运算能力。 **常见触发**：`fn add<T>(a: T, b: T) -> T { a + b }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0369]: cannot add `T` to `T`
  --> errors/e0369_generic_add.rs:14:7
   |
14 |     a + b
   |     - ^ - T
   |     |
   |     T
   |
help: consider restricting type parameter `T` with trait `Add`
   |
13 | pub fn add<T: std::ops::Add<Output = T>>(a: T, b: T) -> T {
   |             +++++++++++++++++++++++++++
```

**编译器在说什么**："cannot add `T` to `T`"，help 建议 "consider restricting type parameter `T` with trait `Add`"。

**常见的错误直觉**：来自 C++ 模板（鸭子类型）。

**地道修法**：`T: Add<Output = T>`；对于 Copy 数值再加 `Copy`，或使用 `num-traits` crate 的 `Num`。

出错的代码：

```rust,compile_fail,E0369
pub fn add<T>(a: T, b: T) -> T {
    a + b
}

fn main() {}
```

修好之后：

```rust
use std::ops::Add;

pub fn add<T: Add<Output = T>>(a: T, b: T) -> T {
    a + b
}

fn main() {}
```

示例文件：[`errors/e0369_generic_add.rs`](../errors/e0369_generic_add.rs) ｜ 修复版：[`errors/fixed/e0369_generic_add.rs`](../errors/fixed/e0369_generic_add.rs)

### E0392 类型参数没有被使用

**一句话**：结构体声明了 `T` 却没有任何字段用到它。 **常见触发**：`struct Wrapper<T> { n: i32 }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0392]: type parameter `T` is never used
  --> errors/e0392_unused_type_param.rs:13:20
   |
13 | pub struct Wrapper<T> {
   |                    ^ unused type parameter
   |
   = help: consider removing `T`, referring to it in a field, or using a marker such as `PhantomData`
   = help: if you intended `T` to be a const parameter, use `const T: /* Type */` instead
```

**编译器在说什么**："type parameter `T` is never used"，help 建议 `PhantomData`。

**常见的错误直觉**：想用 T 当"类型标签"。

**地道修法**：`use std::marker::PhantomData; struct Wrapper<T> { n: i32, _t: PhantomData<T> }`。这是 typestate/新类型标记（如 `Id<User>`）的常见写法。

出错的代码：

```rust,compile_fail,E0392
pub struct Wrapper<T> {
    pub n: i32,
}

fn main() {}
```

修好之后：

```rust
use std::marker::PhantomData;

pub struct Wrapper<T> {
    pub n: i32,
    pub _marker: PhantomData<T>,
}

fn main() {}
```

示例文件：[`errors/e0392_unused_type_param.rs`](../errors/e0392_unused_type_param.rs) ｜ 修复版：[`errors/fixed/e0392_unused_type_param.rs`](../errors/fixed/e0392_unused_type_param.rs)

### E0403 泛型参数重名

**一句话**：同一个 `<...>` 里 T 出现了两次。 **常见触发**：`fn f<T, T>(..)`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0403]: the name `T` is already used for a generic parameter in this item's generic parameters
  --> errors/e0403_duplicate_generic_param.rs:13:16
   |
13 | pub fn pair<T, T>(_a: T, _b: T) {}
   |             -  ^ already used
   |             |
   |             first use of `T`
```

**编译器在说什么**："the name `T` is already used for a generic parameter in this item's generic parameters"。

**常见的错误直觉**：手误或复制粘贴。

**地道修法**：`<T, U>`。

出错的代码：

```rust,compile_fail,E0403
pub fn pair<T, T>(_a: T, _b: T) {}

fn main() {}
```

修好之后：

```rust
pub fn pair<T, U>(_a: T, _b: U) {}

fn main() {}
```

示例文件：[`errors/e0403_duplicate_generic_param.rs`](../errors/e0403_duplicate_generic_param.rs) ｜ 修复版：[`errors/fixed/e0403_duplicate_generic_param.rs`](../errors/fixed/e0403_duplicate_generic_param.rs)

### E0599 泛型 T 上没有这个方法

**一句话**：T 没有声明"能 to_string"，不能调用 to_string。 **常见触发**：`fn show<T>(x: T) -> String { x.to_string() }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0599]: no method named `to_string` found for type parameter `T` in the current scope
  --> errors/e0599_generic_method.rs:14:7
   |
13 | pub fn show<T>(x: T) -> String {
   |             - method `to_string` not found for this type parameter
14 |     x.to_string()
   |       ^^^^^^^^^ method cannot be called on `T` due to unsatisfied trait bounds
   |
   = help: items from traits can only be used if the type parameter is bounded by the trait
help: the following trait defines an item `to_string`, perhaps you need to restrict type parameter `T` with it:
   |
13 | pub fn show<T: ToString>(x: T) -> String {
   |              ++++++++++
```

**编译器在说什么**："no method named `to_string` found for type parameter `T` in the current scope"，help: "items from traits can only be used if the type parameter is bounded by the trait"，并建议 "perhaps you need to restrict type parameter `T` with it"。

**常见的错误直觉**：以为所有类型都有 to_string。

**地道修法**：补上约束。用最少的约束写出泛型代码，是 Rust 泛型的基本功。

出错的代码：

```rust,compile_fail,E0599
pub fn show<T>(x: T) -> String {
    x.to_string()
}

fn main() {}
```

修好之后：

```rust
pub fn show<T: std::fmt::Display>(x: T) -> String {
    x.to_string()
}

fn main() {}
```

示例文件：[`errors/e0599_generic_method.rs`](../errors/e0599_generic_method.rs) ｜ 修复版：[`errors/fixed/e0599_generic_method.rs`](../errors/fixed/e0599_generic_method.rs)

## 分类：名称解析、模块与可见性

名称解析错误发生得很早：名字根本不存在、没有导入、或者不可见。大部分直接照 `help` 里的候选项修即可。

### E0252 两个 use 引入了同一个名字

**一句话**：同名项不能同时导入。 **常见触发**：`use std::fmt::Result; use std::io::Result;`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0252]: the name `Result` is defined multiple times
  --> errors/e0252_double_import.rs:14:5
   |
13 | use std::fmt::Result;
   |     ---------------- previous import of the type `Result` here
14 | use std::io::Result;
   |     ^^^^^^^^^^^^^^^ `Result` reimported here
   |
   = note: `Result` must be defined only once in the type namespace of this module
help: you can use `as` to change the binding name of the import
   |
14 | use std::io::Result as OtherResult;
   |                     ++++++++++++++
```

**编译器在说什么**："the name `Result` is defined multiple times"，help 建议用 `as` 改名。

**常见的错误直觉**：fmt::Result 和 io::Result 太常见，经常同时需要。

**地道修法**：`use std::io::Result as IoResult;`，或只导入模块 `use std::{fmt, io};` 后写 `io::Result`（社区最常见做法）。

出错的代码：

```rust,compile_fail,E0252
use std::fmt::Result;
use std::io::Result;

fn main() {}
```

修好之后：

```rust
use std::fmt::Result;
use std::io::Result as IoResult;

pub fn a() -> Result {
    Ok(())
}

pub fn b() -> IoResult<()> {
    Ok(())
}

fn main() {}
```

示例文件：[`errors/e0252_double_import.rs`](../errors/e0252_double_import.rs) ｜ 修复版：[`errors/fixed/e0252_double_import.rs`](../errors/fixed/e0252_double_import.rs)

### E0255 导入的名字与本地定义冲突

**一句话**：`use` 进来的名字和本模块里定义的同名项撞了。 **常见触发**：`use std::collections::HashMap; struct HashMap;`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0255]: the name `HashMap` is defined multiple times
  --> errors/e0255_import_conflicts_local.rs:15:1
   |
13 | use std::collections::HashMap;
   |     ------------------------- previous import of the type `HashMap` here
14 |
15 | pub struct HashMap;
   | ^^^^^^^^^^^^^^^^^^^ `HashMap` redefined here
   |
   = note: `HashMap` must be defined only once in the type namespace of this module
help: you can use `as` to change the binding name of the import
   |
13 | use std::collections::HashMap as OtherHashMap;
   |                               +++++++++++++++
```

**编译器在说什么**："the name `HashMap` is defined multiple times"，help 建议 "you can use `as` to change the binding name of the import"。

**常见的错误直觉**：想给自己的类型起一个很"自然"的名字。

**地道修法**：改别名：`use std::collections::HashMap as StdHashMap;`。

出错的代码：

```rust,compile_fail,E0255
use std::collections::HashMap;

pub struct HashMap;

fn main() {}
```

修好之后：

```rust
use std::collections::HashMap as StdHashMap;

pub struct HashMap;

pub fn make() -> StdHashMap<i32, i32> {
    StdHashMap::new()
}

fn main() {}
```

示例文件：[`errors/e0255_import_conflicts_local.rs`](../errors/e0255_import_conflicts_local.rs) ｜ 修复版：[`errors/fixed/e0255_import_conflicts_local.rs`](../errors/fixed/e0255_import_conflicts_local.rs)

### E0423 把有名字段的结构体当函数或值使用

**一句话**：具名字段结构体必须用 `P { x: 1 }` 构造。 **常见触发**：`P(1)`，而 P 是 `struct P { x: i32 }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0423]: expected function, tuple struct or tuple variant, found struct `P`
  --> errors/e0423_struct_called_as_function.rs:18:5
   |
13 | / pub struct P {
14 | |     pub x: i32,
15 | | }
   | |_- `P` defined here
...
18 |       P(1)
   |       ^^^^
   |
help: use struct literal syntax instead of calling
   |
18 -     P(1)
18 +     P{x: 1}
   |
```

**编译器在说什么**："expected function, tuple struct or tuple variant, found struct `P`"。

**常见的错误直觉**：套用元组结构体的写法。

**地道修法**：用对应的构造语法；想要类似函数的构造器就写 `impl P { pub fn new(x: i32) -> P }`。

出错的代码：

```rust,compile_fail,E0423
pub struct P {
    pub x: i32,
}

pub fn make() -> P {
    P(1)
}

fn main() {}
```

修好之后：

```rust
pub struct P {
    pub x: i32,
}

pub fn make() -> P {
    P { x: 1 }
}

fn main() {}
```

示例文件：[`errors/e0423_struct_called_as_function.rs`](../errors/e0423_struct_called_as_function.rs) ｜ 修复版：[`errors/fixed/e0423_struct_called_as_function.rs`](../errors/fixed/e0423_struct_called_as_function.rs)

### E0424 关联函数里使用了 self

**一句话**：参数列表里没有 self，函数体却用了 self。 **常见触发**：`fn get() -> i32 { self.n }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0424]: expected value, found module `self`
  --> errors/e0424_self_without_receiver.rs:19:9
   |
18 |     pub fn get() -> i32 {
   |            --- this function doesn't have a `self` parameter
19 |         self.n
   |         ^^^^ `self` value is a keyword only available in methods with a `self` parameter
   |
help: add a `self` receiver parameter to make the associated `fn` a method
   |
18 |     pub fn get(&self) -> i32 {
   |                +++++
```

**编译器在说什么**："`self` value is a keyword only available in methods with a `self` parameter"，help 建议加 `&self`。

**常见的错误直觉**：来自 Java/JS，以为 this 总是隐式存在。

**地道修法**：加 `&self`/`&mut self`/`self`。

出错的代码：

```rust,compile_fail,E0424
pub struct C {
    pub n: i32,
}

impl C {
    pub fn get() -> i32 {
        self.n
    }
}

fn main() {}
```

修好之后：

```rust
pub struct C {
    pub n: i32,
}

impl C {
    pub fn get(&self) -> i32 {
        self.n
    }
}

fn main() {}
```

示例文件：[`errors/e0424_self_without_receiver.rs`](../errors/e0424_self_without_receiver.rs) ｜ 修复版：[`errors/fixed/e0424_self_without_receiver.rs`](../errors/fixed/e0424_self_without_receiver.rs)

### E0425 找不到这个类型名

**一句话**：类型名拼错、没导入或没定义。 **常见触发**：`fn f(x: Strng)`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
   = (后面还有一段指向标准库源码的 help/note，这里省略)
```

**编译器在说什么**："cannot find type `Strng` in this scope"，help: "a struct with a similar name exists"。

**常见的错误直觉**：手误。

**地道修法**：照 help 修。

出错的代码：

```rust,compile_fail,E0425
pub fn len(x: Strng) -> usize {
    x.len()
}

fn main() {}
```

修好之后：

```rust
pub fn len(x: String) -> usize {
    x.len()
}

fn main() {}
```

示例文件：[`errors/e0425_unknown_type.rs`](../errors/e0425_unknown_type.rs) ｜ 修复版：[`errors/fixed/e0425_unknown_type.rs`](../errors/fixed/e0425_unknown_type.rs)

### E0425 找不到这个变量或函数

**一句话**：名字拼错、作用域已结束，或根本没定义。 **常见触发**：`cout + 1`，其实想写 `count`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0425]: cannot find value `cout` in this scope
  --> errors/e0425_unresolved_name.rs:15:5
   |
15 |     cout + 1
   |     ^^^^
   |
help: a local variable with a similar name exists
   |
15 |     count + 1
   |        +
```

**编译器在说什么**："cannot find value `cout` in this scope"，help: "a local variable with a similar name exists"。

**常见的错误直觉**：手误；或者变量声明在内层块，却在外层使用。

**地道修法**：用 help 的建议；检查花括号嵌套。

出错的代码：

```rust,compile_fail,E0425
pub fn f() -> i32 {
    let count = 1;
    cout + 1
}

fn main() {}
```

修好之后：

```rust
pub fn f() -> i32 {
    let count = 1;
    count + 1
}

fn main() {}
```

示例文件：[`errors/e0425_unresolved_name.rs`](../errors/e0425_unresolved_name.rs) ｜ 修复版：[`errors/fixed/e0425_unresolved_name.rs`](../errors/fixed/e0425_unresolved_name.rs)

### E0426 break/continue 的标签不存在

**一句话**：`break 'outer` 需要一个叫 'outer 的循环标签。 **常见触发**：`loop { break 'outer; }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0426]: use of undeclared label `'outer`
  --> errors/e0426_undeclared_label.rs:15:15
   |
15 |         break 'outer;
   |               ^^^^^^ undeclared label `'outer`
```

**编译器在说什么**："use of undeclared label `'outer`"，help 提示加标签。

**常见的错误直觉**：想跳出多层嵌套。

**地道修法**：`'outer: for ... { for ... { break 'outer; } }`。

出错的代码：

```rust,compile_fail,E0426
pub fn f() {
    loop {
        break 'outer;
    }
}

fn main() {}
```

修好之后：

```rust
pub fn f() {
    'outer: loop {
        loop {
            break 'outer;
        }
    }
}

fn main() {}
```

示例文件：[`errors/e0426_undeclared_label.rs`](../errors/e0426_undeclared_label.rs) ｜ 修复版：[`errors/fixed/e0426_undeclared_label.rs`](../errors/fixed/e0426_undeclared_label.rs)

### E0428 同一个作用域里重复定义同名项

**一句话**：类型/函数/trait 在同一命名空间里不能重名。 **常见触发**：两个 `struct A;`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0428]: the name `A` is defined multiple times
  --> errors/e0428_duplicate_definition.rs:14:1
   |
13 | pub struct A;
   | ------------- previous definition of the type `A` here
14 | pub struct A;
   | ^^^^^^^^^^^^^ `A` redefined here
   |
   = note: `A` must be defined only once in the type namespace of this module
```

**编译器在说什么**："the name `A` is defined multiple times"，指出两处位置。

**常见的错误直觉**：复制粘贴；或用 `mod` 拆分前同一个文件里放了两份。

**地道修法**：改名，或放到不同的 `mod`。

出错的代码：

```rust,compile_fail,E0428
pub struct A;
pub struct A;

fn main() {}
```

修好之后：

```rust
pub struct A;

pub mod other {
    pub struct A;
}

fn main() {}
```

示例文件：[`errors/e0428_duplicate_definition.rs`](../errors/e0428_duplicate_definition.rs) ｜ 修复版：[`errors/fixed/e0428_duplicate_definition.rs`](../errors/fixed/e0428_duplicate_definition.rs)

### E0432 use 的路径不存在

**一句话**：导入的项不存在，或路径写错。 **常见触发**：`use std::collections::HashMapp;`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0432]: unresolved import `std::collections::HashMapp`
  --> errors/e0432_unresolved_import.rs:13:5
   |
13 | use std::collections::HashMapp;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^ no `HashMapp` in `collections`
   |
help: a similar name exists in the module
   |
13 - use std::collections::HashMapp;
13 + use std::collections::HashMap;
   |
```

**编译器在说什么**："unresolved import `std::collections::HashMapp`"，label: "no `HashMapp` in `collections`"，help: "a similar name exists in the module"。

**常见的错误直觉**：凭记忆写路径；或者依赖没有在 Cargo.toml 里声明。

**地道修法**：查文档；外部 crate 先 `cargo add`。2018 以后本 crate 内路径用 `crate::`、`self::`、`super::` 开头。

出错的代码：

```rust,compile_fail,E0432
use std::collections::HashMapp;

fn main() {}
```

修好之后：

```rust
use std::collections::HashMap;

pub fn make() -> HashMap<i32, i32> {
    HashMap::new()
}

fn main() {}
```

示例文件：[`errors/e0432_unresolved_import.rs`](../errors/e0432_unresolved_import.rs) ｜ 修复版：[`errors/fixed/e0432_unresolved_import.rs`](../errors/fixed/e0432_unresolved_import.rs)

### E0433 路径的第一段无法解析

**一句话**：使用了没有导入的类型或模块名。 **常见触发**：没写 `use std::collections::HashMap` 就 `HashMap::new()`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0433]: cannot find type `HashMap` in this scope
  --> errors/e0433_undeclared_type_or_module.rs:14:13
   |
14 |     let m = HashMap::<i32, i32>::new();
   |             ^^^^^^^ use of undeclared type `HashMap`
   |
help: consider importing this struct
   |
13 + use std::collections::HashMap;
   |
```

**编译器在说什么**："cannot find type `HashMap` in this scope"，label: "use of undeclared type `HashMap`"，help: "consider importing this struct"（后面列出完整路径）。

**常见的错误直觉**：以为常用类型都是全局可见的。

**地道修法**：照 help 加 `use std::collections::HashMap;`。

出错的代码：

```rust,compile_fail,E0433
pub fn make() -> usize {
    let m = HashMap::<i32, i32>::new();
    m.len()
}

fn main() {}
```

修好之后：

```rust
use std::collections::HashMap;

pub fn make() -> usize {
    let m = HashMap::<i32, i32>::new();
    m.len()
}

fn main() {}
```

示例文件：[`errors/e0433_undeclared_type_or_module.rs`](../errors/e0433_undeclared_type_or_module.rs) ｜ 修复版：[`errors/fixed/e0433_undeclared_type_or_module.rs`](../errors/fixed/e0433_undeclared_type_or_module.rs)

### E0434 内部 fn 不能捕获外层变量

**一句话**：嵌套定义的 `fn` 不是闭包，看不到外层局部变量。 **常见触发**：`let x = 1; fn inner() -> i32 { x }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0434]: can't capture dynamic environment in a fn item
  --> errors/e0434_fn_cannot_capture.rs:16:9
   |
16 |         x
   |         ^
   |
   = help: use the `|| { ... }` closure form instead
```

**编译器在说什么**："can't capture dynamic environment in a fn item"，help 提示 "use the `|| { ... }` closure form instead"。

**常见的错误直觉**：来自 Python/JS，嵌套函数天然可以访问外层变量。

**地道修法**：用闭包，或把需要的值作为参数传入。

出错的代码：

```rust,compile_fail,E0434
pub fn outer() -> i32 {
    let x = 1;
    fn inner() -> i32 {
        x
    }
    inner()
}

fn main() {}
```

修好之后：

```rust
pub fn outer() -> i32 {
    let x = 1;
    let inner = || x;
    inner()
}

fn main() {}
```

示例文件：[`errors/e0434_fn_cannot_capture.rs`](../errors/e0434_fn_cannot_capture.rs) ｜ 修复版：[`errors/fixed/e0434_fn_cannot_capture.rs`](../errors/fixed/e0434_fn_cannot_capture.rs)

### E0449 trait impl 里的方法不能写 pub

**一句话**：trait 项的可见性由 trait 决定，impl 里不能再写。 **常见触发**：`impl T for S { pub fn a(&self) {} }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0449]: visibility qualifiers are not permitted here
  --> errors/e0449_visibility_on_trait_impl.rs:20:5
   |
20 |     pub fn a(&self) {}
   |     ^^^ help: remove the qualifier
   |
   = note: trait items always share the visibility of their trait
```

**编译器在说什么**："visibility qualifiers are not permitted here"，note 解释 "trait items always share the visibility of their trait"。

**常见的错误直觉**：习惯性给每个对外方法加 pub。

**地道修法**：删掉。

出错的代码：

```rust,compile_fail,E0449
pub trait T {
    fn a(&self);
}

pub struct S;

impl T for S {
    pub fn a(&self) {}
}

fn main() {}
```

修好之后：

```rust
pub trait T {
    fn a(&self);
}

pub struct S;

impl T for S {
    fn a(&self) {}
}

fn main() {}
```

示例文件：[`errors/e0449_visibility_on_trait_impl.rs`](../errors/e0449_visibility_on_trait_impl.rs) ｜ 修复版：[`errors/fixed/e0449_visibility_on_trait_impl.rs`](../errors/fixed/e0449_visibility_on_trait_impl.rs)

### E0451 构造结构体时用到了私有字段

**一句话**：模块外不能用字面量初始化含私有字段的结构体。 **常见触发**：`m::S { a: 1, b: 2 }`，b 是私有字段。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0451]: field `b` of struct `m::S` is private
  --> errors/e0451_private_field_in_literal.rs:21:18
   |
21 |     m::S { a: 1, b: 2 }
   |                  ^ private field
```

**编译器在说什么**："field `b` of struct `m::S` is private"，label: "private field"。

**常见的错误直觉**：想"直接填字段"。

**地道修法**：在模块内写 `pub fn new(..) -> S`，在里面校验；外部调用 `m::S::new(..)`。

出错的代码：

```rust,compile_fail,E0451
pub mod m {
    pub struct S {
        pub a: i32,
        b: i32,
    }
}

pub fn make() -> m::S {
    m::S { a: 1, b: 2 }
}

fn main() {}
```

修好之后：

```rust
pub mod m {
    pub struct S {
        pub a: i32,
        b: i32,
    }

    impl S {
        pub fn new(a: i32, b: i32) -> S {
            S { a, b }
        }

        pub fn b(&self) -> i32 {
            self.b
        }
    }
}

pub fn make() -> m::S {
    m::S::new(1, 2)
}

fn main() {}
```

示例文件：[`errors/e0451_private_field_in_literal.rs`](../errors/e0451_private_field_in_literal.rs) ｜ 修复版：[`errors/fixed/e0451_private_field_in_literal.rs`](../errors/fixed/e0451_private_field_in_literal.rs)

### E0583 mod 声明找不到对应文件

**一句话**：`mod foo;` 会去找 foo.rs 或 foo/mod.rs。 **常见触发**：`mod missing_module_file;` 但没有这个文件。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0583]: file not found for module `missing_module_file`
  --> errors/e0583_module_file_not_found.rs:13:1
   |
13 | mod missing_module_file;
   | ^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = help: to create the module `missing_module_file`, create file "errors/missing_module_file.rs" or "errors/missing_module_file/mod.rs"
   = note: if there is a `mod missing_module_file` elsewhere in the crate already, import it with `use crate::...` instead
```

**编译器在说什么**："file not found for module `missing_module_file`"，help 列出它查找过的两个路径。

**常见的错误直觉**：以为创建文件就自动成为模块（Python/JS 是这样）。

**地道修法**：新建文件并在父模块里 `mod xxx;`，两件事缺一不可。

出错的代码：

```rust,compile_fail,E0583
mod missing_module_file;

fn main() {}
```

修好之后：

```rust
pub mod missing_module_file {
    pub fn hello() {}
}

fn main() {}
```

示例文件：[`errors/e0583_module_file_not_found.rs`](../errors/e0583_module_file_not_found.rs) ｜ 修复版：[`errors/fixed/e0583_module_file_not_found.rs`](../errors/fixed/e0583_module_file_not_found.rs)

### E0603 访问了私有的函数/类型

**一句话**：模块里的项默认私有。 **常见触发**：`m::secret()`，而 secret 没有 pub。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0603]: function `secret` is private
  --> errors/e0603_private_item.rs:18:8
   |
18 |     m::secret();
   |        ^^^^^^ private function
   |
note: the function `secret` is defined here
  --> errors/e0603_private_item.rs:14:5
   |
14 |     fn secret() {}
   |     ^^^^^^^^^^^
```

**编译器在说什么**："function `secret` is private"，并有 note 指向定义处。

**常见的错误直觉**：来自 Python（一切公开）或 Java 的包私有。

**地道修法**：想暴露给整个 crate 用 `pub(crate)`，对外公开用 `pub`。

出错的代码：

```rust,compile_fail,E0603
pub mod m {
    fn secret() {}
}

pub fn call() {
    m::secret();
}

fn main() {}
```

修好之后：

```rust
pub mod m {
    pub fn secret() {}
}

pub fn call() {
    m::secret();
}

fn main() {}
```

示例文件：[`errors/e0603_private_item.rs`](../errors/e0603_private_item.rs) ｜ 修复版：[`errors/fixed/e0603_private_item.rs`](../errors/fixed/e0603_private_item.rs)

### E0616 读取了私有字段

**一句话**：结构体字段默认私有，在模块外读不到。 **常见触发**：`s.x`，x 没有 pub。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0616]: field `x` of struct `m::S` is private
  --> errors/e0616_private_field_access.rs:26:7
   |
26 |     s.x
   |       ^ private field
```

**编译器在说什么**："field `x` of struct `m::S` is private"，label: "private field"。

**常见的错误直觉**：来自 C 的 struct、Python 的"公开一切"。

**地道修法**：提供 `pub fn x(&self) -> i32`；纯数据结构（没有不变量）直接 `pub` 字段也是常见做法。

出错的代码：

```rust,compile_fail,E0616
pub mod m {
    pub struct S {
        x: i32,
    }

    impl S {
        pub fn new() -> S {
            S { x: 1 }
        }
    }
}

pub fn get(s: &m::S) -> i32 {
    s.x
}

fn main() {}
```

修好之后：

```rust
pub mod m {
    pub struct S {
        x: i32,
    }

    impl S {
        pub fn new() -> S {
            S { x: 1 }
        }

        pub fn x(&self) -> i32 {
            self.x
        }
    }

    impl Default for S {
        fn default() -> S {
            S::new()
        }
    }
}

pub fn get(s: &m::S) -> i32 {
    s.x()
}

fn main() {}
```

示例文件：[`errors/e0616_private_field_access.rs`](../errors/e0616_private_field_access.rs) ｜ 修复版：[`errors/fixed/e0616_private_field_access.rs`](../errors/fixed/e0616_private_field_access.rs)

### E0624 调用了私有方法

**一句话**：impl 里的方法默认私有。 **常见触发**：`s.hidden()`，方法没有 pub。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0624]: method `hidden` is private
  --> errors/e0624_private_method.rs:22:7
   |
17 |         fn hidden(&self) {}
   |         ---------------- private method defined here
...
22 |     s.hidden();
   |       ^^^^^^ private method
```

**编译器在说什么**："method `hidden` is private"，note 指向定义。

**常见的错误直觉**：以为 impl 里写的方法天然公开。

**地道修法**：需要对外使用就加 `pub`；仅内部使用就把调用也挪到模块内部。

出错的代码：

```rust,compile_fail,E0624
pub mod m {
    pub struct S;

    impl S {
        fn hidden(&self) {}
    }
}

pub fn call(s: &m::S) {
    s.hidden();
}

fn main() {}
```

修好之后：

```rust
pub mod m {
    pub struct S;

    impl S {
        pub fn hidden(&self) {}
    }
}

pub fn call(s: &m::S) {
    s.hidden();
}

fn main() {}
```

示例文件：[`errors/e0624_private_method.rs`](../errors/e0624_private_method.rs) ｜ 修复版：[`errors/fixed/e0624_private_method.rs`](../errors/fixed/e0624_private_method.rs)

## 分类：模式匹配

模式匹配错误的共同点：**模式的形状与数据的形状对不上，或者没有覆盖所有情况**。穷尽性检查是 Rust 枚举最实用的特性之一。

### E0004 match 没有覆盖所有变体

**一句话**：match 必须穷尽所有可能。 **常见触发**：4 个变体只写了 3 个分支。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0004]: non-exhaustive patterns: `Dir::West` not covered
  --> errors/e0004_non_exhaustive_enum.rs:21:11
   |
21 |     match d {
   |           ^ pattern `Dir::West` not covered
   |
note: `Dir` defined here
  --> errors/e0004_non_exhaustive_enum.rs:13:10
   |
13 | pub enum Dir {
   |          ^^^
...
17 |     West,
   |     ---- not covered
   = note: the matched value is of type `Dir`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
24 ~         Dir::East => "e",
25 ~         Dir::West => todo!(),
   |
```

**编译器在说什么**："non-exhaustive patterns: `Dir::West` not covered"，并给出缺的模式与 help 的补全模板。

**常见的错误直觉**：想"其他情况什么都不做"。

**地道修法**：逐个补全最安全；确实无所谓的才用 `_`。注意 `_` 会让以后新增的变体悄悄进入兜底，失去穷尽检查的好处。

出错的代码：

```rust,compile_fail,E0004
pub enum Dir {
    North,
    South,
    East,
    West,
}

pub fn name(d: Dir) -> &'static str {
    match d {
        Dir::North => "n",
        Dir::South => "s",
        Dir::East => "e",
    }
}

fn main() {}
```

修好之后：

```rust
pub enum Dir {
    North,
    South,
    East,
    West,
}

pub fn name(d: Dir) -> &'static str {
    match d {
        Dir::North => "n",
        Dir::South => "s",
        Dir::East => "e",
        Dir::West => "w",
    }
}

fn main() {}
```

示例文件：[`errors/e0004_non_exhaustive_enum.rs`](../errors/e0004_non_exhaustive_enum.rs) ｜ 修复版：[`errors/fixed/e0004_non_exhaustive_enum.rs`](../errors/fixed/e0004_non_exhaustive_enum.rs)

### E0004 对整数 match 却没有兜底

**一句话**：整数的取值太多，必须有 `_` 或变量绑定来兜底。 **常见触发**：`match n { 0..=9 => .., 10..=99 => .. }`（n 是 u8）。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0004]: non-exhaustive patterns: `100_u8..=u8::MAX` not covered
  --> errors/e0004_non_exhaustive_integer.rs:14:11
   |
14 |     match n {
   |           ^ pattern `100_u8..=u8::MAX` not covered
   |
   = note: the matched value is of type `u8`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
16 ~         10..=99 => "two",
17 ~         100_u8..=u8::MAX => todo!(),
   |
```

**编译器在说什么**："non-exhaustive patterns: `100_u8..=u8::MAX` not covered"。

**常见的错误直觉**：以为"我知道值不会超过 99"。

**地道修法**：加 `_` 或把范围写完整 `100..=255`。

出错的代码：

```rust,compile_fail,E0004
pub fn size(n: u8) -> &'static str {
    match n {
        0..=9 => "digit",
        10..=99 => "two",
    }
}

fn main() {}
```

修好之后：

```rust
pub fn size(n: u8) -> &'static str {
    match n {
        0..=9 => "digit",
        10..=99 => "two",
        100..=u8::MAX => "three",
    }
}

fn main() {}
```

示例文件：[`errors/e0004_non_exhaustive_integer.rs`](../errors/e0004_non_exhaustive_integer.rs) ｜ 修复版：[`errors/fixed/e0004_non_exhaustive_integer.rs`](../errors/fixed/e0004_non_exhaustive_integer.rs)

### E0005 let 里用了可能匹配失败的模式

**一句话**：普通 `let` 只接受一定会成功的模式。 **常见触发**：`let Some(x) = opt;`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0005]: refutable pattern in local binding
  --> errors/e0005_refutable_pattern_in_let.rs:14:9
   |
14 |     let Some(x) = opt;
   |         ^^^^^^^ pattern `None` not covered
   |
   = note: `let` bindings require an "irrefutable pattern", like a `struct` or an `enum` with only one variant
   = note: for more information, visit https://doc.rust-lang.org/book/ch19-02-refutability.html
   = note: the matched value is of type `Option<i32>`
help: you might want to use `let...else` to handle the variant that isn't matched
   |
14 |     let Some(x) = opt else { todo!() };
   |                       ++++++++++++++++
```

**编译器在说什么**："refutable pattern in local binding"，label: "pattern `None` not covered"，help: "you might want to use `let...else` to handle the variant that isn't matched"。

**常见的错误直觉**：想"解包出来再用"。

**地道修法**：`let Some(x) = opt else { return 0; };`（let-else，1.65 稳定，非常常用）。

出错的代码：

```rust,compile_fail,E0005
pub fn get(opt: Option<i32>) -> i32 {
    let Some(x) = opt;
    x
}

fn main() {}
```

修好之后：

```rust
pub fn get(opt: Option<i32>) -> i32 {
    let Some(x) = opt else {
        return 0;
    };
    x
}

fn main() {}
```

示例文件：[`errors/e0005_refutable_pattern_in_let.rs`](../errors/e0005_refutable_pattern_in_let.rs) ｜ 修复版：[`errors/fixed/e0005_refutable_pattern_in_let.rs`](../errors/fixed/e0005_refutable_pattern_in_let.rs)

### E0023 元组变体的模式字段数量不对

**一句话**：模式里的字段个数必须与定义一致。 **常见触发**：`Shape::Rect(w)`，Rect 有两个字段。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0023]: this pattern has 1 field, but the corresponding tuple variant has 2 fields
  --> errors/e0023_wrong_field_count_in_pattern.rs:19:21
   |
14 |     Rect(i32, i32),
   |          ---  --- tuple variant has 2 fields
...
19 |         Shape::Rect(w) => w,
   |                     ^ expected 2 fields, found 1
   |
help: use `_` to explicitly ignore each field
   |
19 |         Shape::Rect(w, _) => w,
   |                      +++
```

**编译器在说什么**："this pattern has 1 field, but the corresponding tuple variant has 2 fields"。

**常见的错误直觉**：只关心第一个字段，就只写一个。

**地道修法**：`Shape::Rect(w, _)` 或 `Shape::Rect(w, ..)`。

出错的代码：

```rust,compile_fail,E0023
pub enum Shape {
    Rect(i32, i32),
}

pub fn width(s: Shape) -> i32 {
    match s {
        Shape::Rect(w) => w,
    }
}

fn main() {}
```

修好之后：

```rust
pub enum Shape {
    Rect(i32, i32),
}

pub fn width(s: Shape) -> i32 {
    match s {
        Shape::Rect(w, _) => w,
    }
}

fn main() {}
```

示例文件：[`errors/e0023_wrong_field_count_in_pattern.rs`](../errors/e0023_wrong_field_count_in_pattern.rs) ｜ 修复版：[`errors/fixed/e0023_wrong_field_count_in_pattern.rs`](../errors/fixed/e0023_wrong_field_count_in_pattern.rs)

### E0026 模式里引用了不存在的字段

**一句话**：结构体模式里的字段名必须真实存在。 **常见触发**：`let P { z, .. } = p;`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0026]: struct `P` does not have a field named `z`
  --> errors/e0026_no_such_field_in_pattern.rs:18:13
   |
18 |     let P { z, .. } = p;
   |             ^ struct `P` does not have this field
   |
help: a field with a similar name exists
   |
18 -     let P { z, .. } = p;
18 +     let P { x, .. } = p;
   |
```

**编译器在说什么**："struct `P` does not have a field named `z`"。

**常见的错误直觉**：手误。

**地道修法**：对照定义。

出错的代码：

```rust,compile_fail,E0026
pub struct P {
    pub x: i32,
}

pub fn get(p: P) -> i32 {
    let P { z, .. } = p;
    z
}

fn main() {}
```

修好之后：

```rust
pub struct P {
    pub x: i32,
}

pub fn get(p: P) -> i32 {
    let P { x } = p;
    x
}

fn main() {}
```

示例文件：[`errors/e0026_no_such_field_in_pattern.rs`](../errors/e0026_no_such_field_in_pattern.rs) ｜ 修复版：[`errors/fixed/e0026_no_such_field_in_pattern.rs`](../errors/fixed/e0026_no_such_field_in_pattern.rs)

### E0027 结构体模式没有写全字段

**一句话**：解构结构体要么写全，要么加 `..`。 **常见触发**：`let P { x } = p;`，P 有 x 和 y。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0027]: pattern does not mention field `y`
  --> errors/e0027_missing_fields_in_pattern.rs:19:9
   |
19 |     let P { x } = p;
   |         ^^^^^^^ missing field `y`
   |
help: include the missing field in the pattern
   |
19 |     let P { x, y } = p;
   |              +++
help: if you don't care about this missing field, you can explicitly ignore it
   |
19 |     let P { x, y: _ } = p;
   |              ++++++
help: or always ignore missing fields here
   |
19 |     let P { x, .. } = p;
   |              ++++
```

**编译器在说什么**："pattern does not mention field `y`"，help 提供 `..` 或补全字段两种写法。

**常见的错误直觉**：只写关心的字段。

**地道修法**：`P { x, .. }`。

出错的代码：

```rust,compile_fail,E0027
pub struct P {
    pub x: i32,
    pub y: i32,
}

pub fn get(p: P) -> i32 {
    let P { x } = p;
    x
}

fn main() {}
```

修好之后：

```rust
pub struct P {
    pub x: i32,
    pub y: i32,
}

pub fn get(p: P) -> i32 {
    let P { x, .. } = p;
    x
}

fn main() {}
```

示例文件：[`errors/e0027_missing_fields_in_pattern.rs`](../errors/e0027_missing_fields_in_pattern.rs) ｜ 修复版：[`errors/fixed/e0027_missing_fields_in_pattern.rs`](../errors/fixed/e0027_missing_fields_in_pattern.rs)

### E0170 模式里的名字和枚举变体同名，却被当成了变量绑定

**一句话**：忘了写 `Dir::`，`North` 变成了一个"匹配一切"的新变量。 **常见触发**：`match d { North => .., South => .. }`，没有 `use Dir::*`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0170]: pattern binding `North` is named the same as one of the variants of the type `Dir`
  --> errors/e0170_binding_named_like_variant.rs:20:9
   |
20 |         North => "n",
   |         ^^^^^ help: to match on the variant, qualify the path: `Dir::North`
   |
   = note: `#[deny(bindings_with_variant_name)]` on by default

error[E0170]: pattern binding `South` is named the same as one of the variants of the type `Dir`
  --> errors/e0170_binding_named_like_variant.rs:21:9
   |
21 |         South => "s",
   |         ^^^^^ help: to match on the variant, qualify the path: `Dir::South`
```

**编译器在说什么**："pattern binding `North` is named the same as one of the variants of the type `Dir`"。

**常见的错误直觉**：来自枚举简写（Swift 的 `.north`）。

**地道修法**：写全路径，或 `use Dir::*;`（小范围使用）。

出错的代码：

```rust,compile_fail,E0170
pub enum Dir {
    North,
    South,
}

pub fn name(d: Dir) -> &'static str {
    match d {
        North => "n",
        South => "s",
    }
}

fn main() {}
```

修好之后：

```rust
pub enum Dir {
    North,
    South,
}

pub fn name(d: Dir) -> &'static str {
    match d {
        Dir::North => "n",
        Dir::South => "s",
    }
}

fn main() {}
```

示例文件：[`errors/e0170_binding_named_like_variant.rs`](../errors/e0170_binding_named_like_variant.rs) ｜ 修复版：[`errors/fixed/e0170_binding_named_like_variant.rs`](../errors/fixed/e0170_binding_named_like_variant.rs)

### E0408 `|` 连接的模式里绑定的变量不一致

**一句话**：or-pattern 的每个分支必须绑定相同的名字。 **常见触发**：`E::A(x) | E::B(y) => x`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0408]: variable `y` is not bound in all patterns
  --> errors/e0408_variable_not_bound_in_all_patterns.rs:20:9
   |
20 |         E::A(x) | E::B(y) => 0,
   |         ^^^^^^^        - variable not in all patterns
   |         |
   |         pattern doesn't bind `y`
   |
help: you might have meant to use the similarly named previously used binding `x`
   |
20 -         E::A(x) | E::B(y) => 0,
20 +         E::A(x) | E::B(x) => 0,
   |

error[E0408]: variable `x` is not bound in all patterns
  --> errors/e0408_variable_not_bound_in_all_patterns.rs:20:19
   |
20 |         E::A(x) | E::B(y) => 0,
   |              -    ^^^^^^^ pattern doesn't bind `x`
   |              |
   |              variable not in all patterns
   |
help: you might have meant to use the similarly named previously used binding `y`
   |
20 -         E::A(x) | E::B(y) => 0,
20 +         E::A(y) | E::B(y) => 0,
   |
```

**编译器在说什么**："variable `x` is not bound in all patterns"，指出缺失的位置。

**常见的错误直觉**：以为各分支名字可以不同。

**地道修法**：`E::A(x) | E::B(x) => x`（类型也必须相同）。

出错的代码：

```rust,compile_fail,E0408
pub enum E {
    A(i32),
    B(i32),
}

pub fn get(e: E) -> i32 {
    match e {
        E::A(x) | E::B(y) => 0,
    }
}

fn main() {}
```

修好之后：

```rust
pub enum E {
    A(i32),
    B(i32),
}

pub fn get(e: E) -> i32 {
    match e {
        E::A(x) | E::B(x) => x,
    }
}

fn main() {}
```

示例文件：[`errors/e0408_variable_not_bound_in_all_patterns.rs`](../errors/e0408_variable_not_bound_in_all_patterns.rs) ｜ 修复版：[`errors/fixed/e0408_variable_not_bound_in_all_patterns.rs`](../errors/fixed/e0408_variable_not_bound_in_all_patterns.rs)

### E0416 同一个模式里同一个名字绑定了两次

**一句话**：一个模式里每个绑定名必须唯一。 **常见触发**：`let (a, a) = pair;`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0416]: identifier `a` is bound more than once in the same pattern
  --> errors/e0416_identifier_bound_twice.rs:14:13
   |
14 |     let (a, a) = pair;
   |             ^ used in a pattern more than once
```

**编译器在说什么**："identifier `a` is bound more than once in the same pattern"。

**常见的错误直觉**：想用同名表示"两个相等"（Prolog/Haskell 风格）。

**地道修法**：`(a, b)`，相等性用 `if a == b` 判断。

出错的代码：

```rust,compile_fail,E0416
pub fn f(pair: (i32, i32)) -> i32 {
    let (a, a) = pair;
    a
}

fn main() {}
```

修好之后：

```rust
pub fn f(pair: (i32, i32)) -> i32 {
    let (a, b) = pair;
    a + b
}

fn main() {}
```

示例文件：[`errors/e0416_identifier_bound_twice.rs`](../errors/e0416_identifier_bound_twice.rs) ｜ 修复版：[`errors/fixed/e0416_identifier_bound_twice.rs`](../errors/fixed/e0416_identifier_bound_twice.rs)

### E0586 闭区间 `..=` 缺少右端点

**一句话**：`..=` 必须有结束值。 **常见触发**：`&v[1..=]`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0586]: inclusive range with no end
  --> errors/e0586_inclusive_range_no_end.rs:14:9
   |
14 |     &v[1..=]
   |         ^^^
   |
   = note: inclusive ranges must be bounded at the end (`..=b` or `a..=b`)
help: use `..` instead
   |
14 -     &v[1..=]
14 +     &v[1..]
   |
```

**编译器在说什么**："inclusive range with no end"，help 建议 "use `..` instead"。

**常见的错误直觉**：想"到末尾"，顺手写了 `=`。

**地道修法**：`&v[1..]`。

出错的代码：

```rust,compile_fail,E0586
pub fn tail(v: &[i32]) -> &[i32] {
    &v[1..=]
}

fn main() {}
```

修好之后：

```rust
pub fn tail(v: &[i32]) -> &[i32] {
    &v[1..]
}

fn main() {}
```

示例文件：[`errors/e0586_inclusive_range_no_end.rs`](../errors/e0586_inclusive_range_no_end.rs) ｜ 修复版：[`errors/fixed/e0586_inclusive_range_no_end.rs`](../errors/fixed/e0586_inclusive_range_no_end.rs)

### E0599 枚举里没有这个变体

**一句话**：`Color::Blue` 不存在。 **常见触发**：变体名拼错或忘了定义。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0599]: no variant, associated function, or constant named `Blue` found for enum `Color` in the current scope
  --> errors/e0599_no_variant.rs:19:12
   |
13 | pub enum Color {
   | -------------- variant, associated function, or constant `Blue` not found for this enum
...
19 |     Color::Blue
   |            ^^^^ variant, associated function, or constant not found in `Color`
```

**编译器在说什么**："no variant, associated function, or constant named `Blue` found for enum `Color` in the current scope"。

**常见的错误直觉**：随手写一个想要的变体名。

**地道修法**：补上变体，或者改成已有的。补变体后，所有 `match` 都会因 E0004 提醒你处理它——这是 Rust 枚举的优势。

出错的代码：

```rust,compile_fail,E0599
pub enum Color {
    Red,
    Green,
}

pub fn pick() -> Color {
    Color::Blue
}

fn main() {}
```

修好之后：

```rust
pub enum Color {
    Red,
    Green,
    Blue,
}

pub fn pick() -> Color {
    Color::Blue
}

fn main() {}
```

示例文件：[`errors/e0599_no_variant.rs`](../errors/e0599_no_variant.rs) ｜ 修复版：[`errors/fixed/e0599_no_variant.rs`](../errors/fixed/e0599_no_variant.rs)

## 分类：异步与并发

并发错误来自 `Send`/`Sync` 这两个标记 trait 和 `'static` 要求：线程能带走什么、能共享什么，由编译器检查。

### E0277 Rc 不能跨线程发送

**一句话**：`thread::spawn` 要求闭包是 `Send`，而 `Rc` 的引用计数不是原子的。 **常见触发**：`let rc = Rc::new(1); thread::spawn(move || println!("{rc}"));`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0277]: `Rc<i32>` cannot be sent between threads safely
   --> errors/e0277_rc_not_send.rs:18:27
    |
 18 |     let h = thread::spawn(move || println!("{rc}"));
    |             ------------- -------^^^^^^^^^^^^^^^^^
    |             |             |
    |             |             `Rc<i32>` cannot be sent between threads safely
    |             |             within this `{closure@errors/e0277_rc_not_send.rs:18:27: 18:34}`
    |             required by a bound introduced by this call
    |
    = help: within `{closure@errors/e0277_rc_not_send.rs:18:27: 18:34}`, the trait `Send` is not implemented for `Rc<i32>`
note: required because it's used within this closure
   --> errors/e0277_rc_not_send.rs:18:27
    |
 18 |     let h = thread::spawn(move || println!("{rc}"));
    |                           ^^^^^^^
   = (后面还有一段指向标准库源码的 help/note，这里省略)
```

**编译器在说什么**："`Rc<i32>` cannot be sent between threads safely"，并沿着调用栈告诉你是 spawn 要求 `F: Send`，而闭包捕获了 Rc。

**常见的错误直觉**：想"共享一个值给线程"。

**地道修法**：线程间共享所有权用 `Arc<T>`；要修改就再配 `Mutex`：`Arc<Mutex<T>>`。

出错的代码：

```rust,compile_fail,E0277
use std::rc::Rc;
use std::thread;

pub fn demo() {
    let rc = Rc::new(1);
    let h = thread::spawn(move || println!("{rc}"));
    h.join().unwrap();
}

fn main() {}
```

修好之后：

```rust
use std::sync::Arc;
use std::thread;

pub fn demo() {
    let arc = Arc::new(1);
    let h = thread::spawn(move || println!("{arc}"));
    h.join().unwrap();
}

fn main() {}
```

示例文件：[`errors/e0277_rc_not_send.rs`](../errors/e0277_rc_not_send.rs) ｜ 修复版：[`errors/fixed/e0277_rc_not_send.rs`](../errors/fixed/e0277_rc_not_send.rs)

### E0277 RefCell 不能被多线程共享

**一句话**：`Arc<T>` 要求 `T: Sync` 才能 Send，而 RefCell 不是 Sync。 **常见触发**：`Arc<RefCell<i32>>` 被 `thread::spawn` 捕获。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0277]: `RefCell<i32>` cannot be shared between threads safely
   --> errors/e0277_refcell_not_sync.rs:20:27
    |
 20 |       let h = thread::spawn(move || {
    |  _____________-------------_^
    | |             |
    | |             required by a bound introduced by this call
 21 | |         *c2.borrow_mut() += 1;
 22 | |     });
    | |_____^ `RefCell<i32>` cannot be shared between threads safely
    |
    = help: the trait `Sync` is not implemented for `RefCell<i32>`
    = note: if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` instead
    = note: required for `Arc<RefCell<i32>>` to implement `Send`
note: required because it's used within this closure
   --> errors/e0277_refcell_not_sync.rs:20:27
    |
 20 |     let h = thread::spawn(move || {
    |                           ^^^^^^^
   = (后面还有一段指向标准库源码的 help/note，这里省略)
```

**编译器在说什么**："`RefCell<i32>` cannot be shared between threads safely"，标出 `Sync` 不满足。

**常见的错误直觉**：把单线程里用的 `Rc<RefCell<T>>` 原样换成 `Arc<RefCell<T>>`。

**地道修法**：多线程里的"共享可变"配方是 `Arc<Mutex<T>>`（或读多写少用 `Arc<RwLock<T>>`、简单计数器用 `Atomic*`）。

出错的代码：

```rust,compile_fail,E0277
use std::cell::RefCell;
use std::sync::Arc;
use std::thread;

pub fn demo() {
    let c = Arc::new(RefCell::new(0));
    let c2 = Arc::clone(&c);
    let h = thread::spawn(move || {
        *c2.borrow_mut() += 1;
    });
    h.join().unwrap();
}

fn main() {}
```

修好之后：

```rust
use std::sync::{Arc, Mutex};
use std::thread;

pub fn demo() {
    let c = Arc::new(Mutex::new(0));
    let c2 = Arc::clone(&c);
    let h = thread::spawn(move || {
        *c2.lock().unwrap() += 1;
    });
    h.join().unwrap();
}

fn main() {}
```

示例文件：[`errors/e0277_refcell_not_sync.rs`](../errors/e0277_refcell_not_sync.rs) ｜ 修复版：[`errors/fixed/e0277_refcell_not_sync.rs`](../errors/fixed/e0277_refcell_not_sync.rs)

### E0373 闭包可能比它借用的变量活得更久

**一句话**：线程闭包默认借用环境，但线程可能比当前函数活得久。 **常见触发**：`thread::spawn(|| println!("{v:?}"))`，v 是局部变量。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0373]: closure may outlive the current function, but it borrows `v`, which is owned by the current function
  --> errors/e0373_closure_may_outlive.rs:17:27
   |
17 |     let h = thread::spawn(|| println!("{v:?}"));
   |                           ^^            - `v` is borrowed here
   |                           |
   |                           may outlive borrowed value `v`
   |
note: function requires argument type to outlive `'static`
  --> errors/e0373_closure_may_outlive.rs:17:13
   |
17 |     let h = thread::spawn(|| println!("{v:?}"));
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: to force the closure to take ownership of `v` (and any other referenced variables), use the `move` keyword
   |
17 |     let h = thread::spawn(move || println!("{v:?}"));
   |                           ++++
```

**编译器在说什么**："closure may outlive the current function, but it borrows `v`, which is owned by the current function"，note: "function requires argument type to outlive `'static`"，help: "to force the closure to take ownership of `v` (and any other referenced variables), use the `move` keyword"。

**常见的错误直觉**：以为闭包里写的变量名会自动"跟着走"。

**地道修法**：加 `move`。需要多个线程共享就 clone `Arc`（见 E0277 Rc 一节）。想在线程里借用局部变量用 `std::thread::scope`。

出错的代码：

```rust,compile_fail,E0373
use std::thread;

pub fn demo() {
    let v = vec![1, 2, 3];
    let h = thread::spawn(|| println!("{v:?}"));
    h.join().unwrap();
}

fn main() {}
```

修好之后：

```rust
use std::thread;

pub fn demo() {
    let v = vec![1, 2, 3];
    let h = thread::spawn(move || println!("{v:?}"));
    h.join().unwrap();
}

fn main() {}
```

示例文件：[`errors/e0373_closure_may_outlive.rs`](../errors/e0373_closure_may_outlive.rs) ｜ 修复版：[`errors/fixed/e0373_closure_may_outlive.rs`](../errors/fixed/e0373_closure_may_outlive.rs)

### E0382 移进线程闭包后又在原线程使用

**一句话**：`move` 闭包拿走了变量，外面就不能再用。 **常见触发**：`thread::spawn(move || ..v..); v.len()`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0382]: borrow of moved value: `v`
  --> errors/e0382_thread_move.rs:18:20
   |
16 |     let v = vec![1, 2, 3];
   |         - move occurs because `v` has type `Vec<i32>`, which does not implement the `Copy` trait
17 |     let h = thread::spawn(move || println!("{v:?}"));
   |                           -------            - variable moved due to use in closure
   |                           |
   |                           value moved into closure here
18 |     println!("{}", v.len());
   |                    ^ value borrowed here after move
   |
help: consider cloning the value before moving it into the closure
   |
17 ~     let value = v.clone();
18 ~     let h = thread::spawn(move || println!("{value:?}"));
   |
```

**编译器在说什么**："borrow of moved value: `v`"，label 指出 `value moved into closure here`。

**常见的错误直觉**：以为线程和主线程能"共享"同一个变量。

**地道修法**：给线程一份 clone；需要共享同一份数据就用 `Arc`；需要线程把结果交回来就用 `join()` 的返回值或 channel。

出错的代码：

```rust,compile_fail,E0382
use std::thread;

pub fn demo() {
    let v = vec![1, 2, 3];
    let h = thread::spawn(move || println!("{v:?}"));
    println!("{}", v.len());
    h.join().unwrap();
}

fn main() {}
```

修好之后：

```rust
use std::thread;

pub fn demo() {
    let v = vec![1, 2, 3];
    let v2 = v.clone();
    let h = thread::spawn(move || println!("{v2:?}"));
    println!("{}", v.len());
    h.join().unwrap();
}

fn main() {}
```

示例文件：[`errors/e0382_thread_move.rs`](../errors/e0382_thread_move.rs) ｜ 修复版：[`errors/fixed/e0382_thread_move.rs`](../errors/fixed/e0382_thread_move.rs)

### E0521 借来的数据逃出了函数

**一句话**：把函数参数里的引用送进了可能活得更久的线程。 **常见触发**：`fn f(data: &[i32]) { thread::spawn(move || use(data)); }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0521]: borrowed data escapes outside of function
  --> errors/e0521_borrowed_data_escapes.rs:16:5
   |
15 | pub fn demo(data: &[i32]) {
   |             ----  - let's call the lifetime of this reference `'1`
   |             |
   |             `data` is a reference that is only valid in the function body
16 |     thread::spawn(move || println!("{data:?}"));
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |     |
   |     `data` escapes the function body here
   |     argument requires that `'1` must outlive `'static`
```

**编译器在说什么**："borrowed data escapes outside of function"，指出 `data` 的生命周期 `'1` 必须满足 `'static`。

**常见的错误直觉**：以为加了 `move` 就万事大吉。

**地道修法**：拷贝出自己的一份 `let owned = data.to_vec();` 再 move；或 `thread::scope(|s| { s.spawn(|| ..); })` 允许借用。

出错的代码：

```rust,compile_fail,E0521
use std::thread;

pub fn demo(data: &[i32]) {
    thread::spawn(move || println!("{data:?}"));
}

fn main() {}
```

修好之后：

```rust
use std::thread;

pub fn demo(data: &[i32]) {
    let owned = data.to_vec();
    thread::spawn(move || println!("{owned:?}"));
}

fn main() {}
```

示例文件：[`errors/e0521_borrowed_data_escapes.rs`](../errors/e0521_borrowed_data_escapes.rs) ｜ 修复版：[`errors/fixed/e0521_borrowed_data_escapes.rs`](../errors/fixed/e0521_borrowed_data_escapes.rs)

### E0594 不能通过 Arc 修改内部数据

**一句话**：`Arc<T>` 只给共享引用，不给可变访问。 **常见触发**：`let a = Arc::new(0); *a += 1;`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0594]: cannot assign to data in an `Arc`
  --> errors/e0594_assign_through_arc.rs:17:5
   |
17 |     *a += 1;
   |     ^^^^^^^ cannot assign
   |
   = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Arc<i32>`
```

**编译器在说什么**："cannot assign to data in an `Arc`"，note 说明 "trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Arc<i32>`"。

**常见的错误直觉**：Java/Go 里共享对象随便改。

**地道修法**：内部可变性：`Arc<Mutex<i32>>`、`Arc<AtomicI32>`。

出错的代码：

```rust,compile_fail,E0594
use std::sync::Arc;

pub fn demo() {
    let a = Arc::new(0);
    *a += 1;
}

fn main() {}
```

修好之后：

```rust
use std::sync::{Arc, Mutex};

pub fn demo() {
    let a = Arc::new(Mutex::new(0));
    *a.lock().unwrap() += 1;
}

fn main() {}
```

示例文件：[`errors/e0594_assign_through_arc.rs`](../errors/e0594_assign_through_arc.rs) ｜ 修复版：[`errors/fixed/e0594_assign_through_arc.rs`](../errors/fixed/e0594_assign_through_arc.rs)

### E0728 在非 async 函数里使用 .await

**一句话**：`.await` 只能出现在 `async fn` 或 `async` 块里。 **常见触发**：`fn run() -> i32 { fetch().await }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0728]: `await` is only allowed inside `async` functions and blocks
  --> errors/e0728_await_outside_async.rs:18:13
   |
17 | pub fn run() -> i32 {
   | ------------------- this is not `async`
18 |     fetch().await
   |             ^^^^^ only allowed inside `async` functions and blocks
```

**编译器在说什么**："`await` is only allowed inside `async` functions and blocks"，并用 label 指出外层的 `fn` 不是 async。

**常见的错误直觉**：在同步的 `main` 里直接调用异步函数。

**地道修法**：把调用链一路改成 async，最顶层用运行时（如 tokio 的 `#[tokio::main]`）驱动。见 ch17。

出错的代码：

```rust,compile_fail,E0728
pub async fn fetch() -> i32 {
    1
}

pub fn run() -> i32 {
    fetch().await
}

fn main() {}
```

修好之后：

```rust
pub async fn fetch() -> i32 {
    1
}

pub async fn run() -> i32 {
    fetch().await
}

fn main() {}
```

> 🧠 对比：JS 的 `await` 同样只能在 `async function` 里；区别是 Rust 的 Future 默认惰性，不 await/poll 就根本不会执行。

示例文件：[`errors/e0728_await_outside_async.rs`](../errors/e0728_await_outside_async.rs) ｜ 修复版：[`errors/fixed/e0728_await_outside_async.rs`](../errors/fixed/e0728_await_outside_async.rs)

### E0733 async 函数递归需要装箱

**一句话**：递归的 async fn 生成的 Future 大小会无限膨胀。 **常见触发**：`async fn fact(n) { n * fact(n - 1).await }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0733]: recursion in an async fn requires boxing
  --> errors/e0733_async_recursion.rs:13:1
   |
13 | pub async fn fact(n: u64) -> u64 {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
...
17 |         n * fact(n - 1).await
   |             ----------------- recursive call here
   |
   = note: a recursive `async fn` call must introduce indirection such as `Box::pin` to avoid an infinitely sized future
```

**编译器在说什么**："recursion in an async fn requires boxing"，help 明确建议在递归调用处用 `Box::pin`。

**常见的错误直觉**：同步函数能递归，async 也应该可以。

**地道修法**：`Box::pin(fact(n - 1)).await`（Rust 1.77 起的标准写法）；旧代码里常见 `async-recursion` crate。

出错的代码：

```rust,compile_fail,E0733
pub async fn fact(n: u64) -> u64 {
    if n == 0 {
        1
    } else {
        n * fact(n - 1).await
    }
}

fn main() {}
```

修好之后：

```rust
pub async fn fact(n: u64) -> u64 {
    if n == 0 {
        1
    } else {
        n * Box::pin(fact(n - 1)).await
    }
}

fn main() {}
```

示例文件：[`errors/e0733_async_recursion.rs`](../errors/e0733_async_recursion.rs) ｜ 修复版：[`errors/fixed/e0733_async_recursion.rs`](../errors/fixed/e0733_async_recursion.rs)

## 分类：宏与语法

宏错误和语法错误经常**没有错误码**，只有一句话。语法错误的位置常常指在「问题发生之后」，要往上一行找。

### E0425 内联格式参数引用了不存在的变量

**一句话**：`{name}` 会在当前作用域里找变量 name。 **常见触发**：`println!("{nme}")`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0425]: cannot find value `nme` in this scope
  --> errors/e0425_format_inline_unknown_ident.rs:15:22
   |
15 |     println!("hello {nme}");
   |                      ^^^
   |
help: a local variable with a similar name exists
   |
15 |     println!("hello {name}");
   |                       +
```

**编译器在说什么**："cannot find value `nme` in this scope"，label 指在格式字符串里的 `{nme}`。

**常见的错误直觉**：以为 `{}` 里能写任意表达式（只能写标识符，表达式要作为参数）。

**地道修法**：修正拼写；表达式写成 `println!("{}", a + b)`。

出错的代码：

```rust,compile_fail,E0425
pub fn demo() {
    let name = "rust";
    println!("hello {nme}");
}

fn main() {}
```

修好之后：

```rust
pub fn demo() {
    let name = "rust";
    println!("hello {name}");
}

fn main() {}
```

示例文件：[`errors/e0425_format_inline_unknown_ident.rs`](../errors/e0425_format_inline_unknown_ident.rs) ｜ 修复版：[`errors/fixed/e0425_format_inline_unknown_ident.rs`](../errors/fixed/e0425_format_inline_unknown_ident.rs)

### 无错误码 缺少分号

**一句话**：语句之间需要分号。 **常见触发**：`let a = 1 let b = 2;`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error: expected `;`, found keyword `let`
  --> errors/msg_expected_semicolon.rs:14:14
   |
14 |     let a = 1
   |              ^ help: add `;` here
15 |     let b = 2;
   |     --- unexpected token
```

**编译器在说什么**："expected `;`, found keyword `let`"，label 指在 `1` 之后。语法错误会先于类型检查出现，修完才能看到后面的错误。

**常见的错误直觉**：报错位置在下一行，就去下一行找问题。

**地道修法**：往上一行行尾看。

出错的代码：

```rust,compile_fail
pub fn f() -> i32 {
    let a = 1
    let b = 2;
    a + b
}

fn main() {}
```

修好之后：

```rust
pub fn f() -> i32 {
    let a = 1;
    let b = 2;
    a + b
}

fn main() {}
```

示例文件：[`errors/msg_expected_semicolon.rs`](../errors/msg_expected_semicolon.rs) ｜ 修复版：[`errors/fixed/msg_expected_semicolon.rs`](../errors/fixed/msg_expected_semicolon.rs)

### 无错误码 格式化字符串的占位符比参数多

**一句话**：`{}` 的个数必须与参数个数一致。 **常见触发**：`println!("{} {}", 1)`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error: 2 positional arguments in format string, but there is 1 argument
  --> errors/msg_format_missing_arg.rs:14:15
   |
14 |     println!("{} {}", 1);
   |               ^^ ^^   -
```

**编译器在说什么**："2 positional arguments in format string, but there is 1 argument"。这类宏错误没有 E 开头的错误码。

**常见的错误直觉**：来自 printf。

**地道修法**：补参数；现代写法优先用内联变量 `println!("{a} {b}")`。

出错的代码：

```rust,compile_fail
pub fn demo() {
    println!("{} {}", 1);
}

fn main() {}
```

修好之后：

```rust
pub fn demo() {
    println!("{} {}", 1, 2);
}

fn main() {}
```

示例文件：[`errors/msg_format_missing_arg.rs`](../errors/msg_format_missing_arg.rs) ｜ 修复版：[`errors/fixed/msg_format_missing_arg.rs`](../errors/fixed/msg_format_missing_arg.rs)

### 无错误码 println! 的第一个参数必须是字符串字面量

**一句话**：格式字符串要在编译期检查，不能是变量。 **常见触发**：`println!(s)`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error: format argument must be a string literal
  --> errors/msg_format_not_literal.rs:14:14
   |
14 |     println!(s);
   |              ^
   |
help: you might be missing a string literal to format with
   |
14 |     println!("{}", s);
   |              +++++
```

**编译器在说什么**："format argument must be a string literal"，help: "you might be missing a string literal to format with"，补丁是 `println!("{}", s)`。

**常见的错误直觉**：来自 Python 的 `print(s)`。

**地道修法**：`println!("{s}")` 或 `print!("{}", s)`。

出错的代码：

```rust,compile_fail
pub fn demo(s: &str) {
    println!(s);
}

fn main() {}
```

修好之后：

```rust
pub fn demo(s: &str) {
    println!("{s}");
}

fn main() {}
```

示例文件：[`errors/msg_format_not_literal.rs`](../errors/msg_format_not_literal.rs) ｜ 修复版：[`errors/fixed/msg_format_not_literal.rs`](../errors/fixed/msg_format_not_literal.rs)

### 无错误码 把关键字当变量名

**一句话**：`type`、`match`、`fn` 等是保留字。 **常见触发**：`let type = 1;`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error: expected identifier, found keyword `type`
  --> errors/msg_keyword_as_identifier.rs:14:9
   |
14 |     let type = 1;
   |         ^^^^ expected identifier, found keyword
   |
help: escape `type` to use it as an identifier
   |
14 |     let r#type = 1;
   |         ++
```

**编译器在说什么**："expected identifier, found keyword `type`"，help: "escape `type` to use it as an identifier"。

**常见的错误直觉**：JSON/其他语言里 `type` 是个常用字段名。

**地道修法**：换名字（`kind`、`ty`），或用 `r#type`；serde 里用 `#[serde(rename = "type")]`。

出错的代码：

```rust,compile_fail
pub fn f() -> i32 {
    let type = 1;
    0
}

fn main() {}
```

修好之后：

```rust
pub fn f() -> i32 {
    let kind = 1;
    kind + 1
}

fn main() {}
```

示例文件：[`errors/msg_keyword_as_identifier.rs`](../errors/msg_keyword_as_identifier.rs) ｜ 修复版：[`errors/fixed/msg_keyword_as_identifier.rs`](../errors/fixed/msg_keyword_as_identifier.rs)

### 无错误码 宏调用与所有规则都不匹配

**一句话**：`macro_rules!` 的每一条规则都像一个 match 分支，传入的 token 不匹配就报错。 **常见触发**：`add!(1)`，规则要求两个参数。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error: unexpected end of macro invocation
  --> errors/msg_macro_no_rules_matched.rs:20:11
   |
13 | macro_rules! add {
   | ---------------- when calling this macro
...
20 |     add!(1)
   |           ^ missing tokens in macro arguments
   |
note: while trying to match `,`
  --> errors/msg_macro_no_rules_matched.rs:14:13
   |
14 |     ($a:expr, $b:expr) => {
   |             ^
```

**编译器在说什么**："unexpected end of macro invocation"，并标出 "missing tokens in macro arguments" 和宏定义位置。

**常见的错误直觉**：把宏当函数，以为缺的参数会自动补。

**地道修法**：补全参数；想支持可选参数，就多写一条规则。

出错的代码：

```rust,compile_fail
macro_rules! add {
    ($a:expr, $b:expr) => {
        $a + $b
    };
}

pub fn demo() -> i32 {
    add!(1)
}

fn main() {}
```

修好之后：

```rust
macro_rules! add {
    ($a:expr, $b:expr) => {
        $a + $b
    };
}

pub fn demo() -> i32 {
    add!(1, 2)
}

fn main() {}
```

示例文件：[`errors/msg_macro_no_rules_matched.rs`](../errors/msg_macro_no_rules_matched.rs) ｜ 修复版：[`errors/fixed/msg_macro_no_rules_matched.rs`](../errors/fixed/msg_macro_no_rules_matched.rs)

### 无错误码 找不到这个宏

**一句话**：宏名拼错、没导入，或 `macro_rules!` 写在使用之后。 **常见触发**：用了 `my_macro!()` 却没有定义。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error: cannot find macro `my_macro` in this scope
  --> errors/msg_macro_not_found.rs:14:5
   |
14 |     my_macro!()
   |     ^^^^^^^^
   |
   = help: have you added the `#[macro_use]` on the module/import?
```

**编译器在说什么**："cannot find macro `my_macro` in this scope"，有时附带 "have you added the `#[macro_use]` on the module/import?"。

**常见的错误直觉**：以为宏和函数一样可以在文件任意位置先用后定义。

**地道修法**：调整顺序；跨模块共享用 `#[macro_export]` 或 `pub(crate) use my_macro;`。

出错的代码：

```rust,compile_fail
pub fn demo() -> i32 {
    my_macro!()
}

fn main() {}
```

修好之后：

```rust
macro_rules! my_macro {
    () => {
        1
    };
}

pub fn demo() -> i32 {
    my_macro!()
}

fn main() {}
```

示例文件：[`errors/msg_macro_not_found.rs`](../errors/msg_macro_not_found.rs) ｜ 修复版：[`errors/fixed/msg_macro_not_found.rs`](../errors/fixed/msg_macro_not_found.rs)

### 无错误码 括号没有闭合

**一句话**：`{`、`(`、`[` 数量不匹配。 **常见触发**：函数少写一个 `}`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error: this file contains an unclosed delimiter
  --> errors/msg_unclosed_delimiter.rs:26:3
   |
13 | pub fn f() -> i32 {
   |                   - unclosed delimiter
...
26 | }
   |  ^
```

**编译器在说什么**："this file contains an unclosed delimiter"，标出未闭合的 `{` 的位置——往往比错误行靠前很多。

**常见的错误直觉**：盯着报错的最后一行找问题。

**地道修法**：看 label 标出的"未闭合的那个括号"；`rustfmt` 和编辑器的括号高亮能快速定位。

出错的代码：

```rust,compile_fail
pub fn f() -> i32 {
    if true {
        1
    } else {
        2
    }
```

修好之后：

```rust
pub fn f() -> i32 {
    if true { 1 } else { 2 }
}

fn main() {}
```

示例文件：[`errors/msg_unclosed_delimiter.rs`](../errors/msg_unclosed_delimiter.rs) ｜ 修复版：[`errors/fixed/msg_unclosed_delimiter.rs`](../errors/fixed/msg_unclosed_delimiter.rs)

## 分类：unsafe 与 2024 版新规

2024 版把几个 unsafe 相关的 lint 提升为默认 deny 或要求更显式的写法。下面的 `msg_` 展示都是 2024 版才有的硬错误。

### E0133 在安全代码里调用 unsafe 函数

**一句话**：调用 `unsafe fn` 必须包在 `unsafe { }` 里。 **常见触发**：`dangerous()`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0133]: call to unsafe function `dangerous` is unsafe and requires unsafe block
  --> errors/e0133_call_unsafe_fn.rs:18:5
   |
18 |     dangerous()
   |     ^^^^^^^^^^^ call to unsafe function
   |
   = note: consult the function's documentation for information on how to avoid undefined behavior
```

**编译器在说什么**："call to unsafe function `dangerous` is unsafe and requires unsafe block"，note 提示 "consult the function's documentation for information on how to avoid undefined behavior"。

**常见的错误直觉**：想"关掉编译器检查"。

**地道修法**：尽量让 unsafe 代码封装进一个安全的 API；先读该函数文档里的 Safety 一节。

出错的代码：

```rust,compile_fail,E0133
pub unsafe fn dangerous() -> i32 {
    1
}

pub fn demo() -> i32 {
    dangerous()
}

fn main() {}
```

修好之后：

```rust
/// # Safety
/// 无前置条件。
pub unsafe fn dangerous() -> i32 {
    1
}

pub fn demo() -> i32 {
    // SAFETY: dangerous 没有任何前置条件。
    unsafe { dangerous() }
}

fn main() {}
```

示例文件：[`errors/e0133_call_unsafe_fn.rs`](../errors/e0133_call_unsafe_fn.rs) ｜ 修复版：[`errors/fixed/e0133_call_unsafe_fn.rs`](../errors/fixed/e0133_call_unsafe_fn.rs)

### E0133 解引用裸指针

**一句话**：创建裸指针是安全的，解引用必须 unsafe。 **常见触发**：`*p`，p 是 `*const i32`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0133]: dereference of raw pointer is unsafe and requires unsafe block
  --> errors/e0133_deref_raw_pointer.rs:14:5
   |
14 |     *p
   |     ^^ dereference of raw pointer
   |
   = note: raw pointers may be null, dangling or unaligned; they can violate aliasing rules and cause data races: all of these are undefined behavior
```

**编译器在说什么**："dereference of raw pointer is unsafe and requires unsafe block"。

**常见的错误直觉**：从 C 里把指针习惯带来。

**地道修法**：99% 的情况用引用 `&T`/`&mut T` 就够了；写 FFI、底层数据结构时才需要裸指针。

出错的代码：

```rust,compile_fail,E0133
pub fn read(p: *const i32) -> i32 {
    *p
}

fn main() {}
```

修好之后：

```rust
/// # Safety
/// `p` 必须非空、对齐且指向有效的 i32。
pub unsafe fn read(p: *const i32) -> i32 {
    // SAFETY: 由调用者保证，见上方 Safety 文档。
    unsafe { *p }
}

fn main() {}
```

示例文件：[`errors/e0133_deref_raw_pointer.rs`](../errors/e0133_deref_raw_pointer.rs) ｜ 修复版：[`errors/fixed/e0133_deref_raw_pointer.rs`](../errors/fixed/e0133_deref_raw_pointer.rs)

### E0133 访问 static mut

**一句话**：可变全局变量的每次读写都是 unsafe。 **常见触发**：`COUNTER += 1;`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0133]: use of mutable static is unsafe and requires unsafe block
  --> errors/e0133_static_mut.rs:16:5
   |
16 |     COUNTER += 1;
   |     ^^^^^^^ use of mutable static
   |
   = note: mutable statics can be mutated by multiple threads: aliasing violations or data races will cause undefined behavior
```

**编译器在说什么**："use of mutable static is unsafe and requires unsafe block"，note: "mutable statics can be mutated by multiple threads: aliasing violations or data races will cause undefined behavior"。

**常见的错误直觉**：来自 C 的全局计数器。

**地道修法**：全局计数器用 `static COUNTER: AtomicU32`；全局可变数据用 `static X: Mutex<T>`（`Mutex::new` 是 const fn）。

出错的代码：

```rust,compile_fail,E0133
static mut COUNTER: u32 = 0;

pub fn bump() {
    COUNTER += 1;
}

fn main() {}
```

修好之后：

```rust
use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);

pub fn bump() {
    COUNTER.fetch_add(1, Ordering::Relaxed);
}

fn main() {}
```

示例文件：[`errors/e0133_static_mut.rs`](../errors/e0133_static_mut.rs) ｜ 修复版：[`errors/fixed/e0133_static_mut.rs`](../errors/fixed/e0133_static_mut.rs)

### E0199 对安全 trait 写了 unsafe impl

**一句话**：普通 trait 不需要也不允许 `unsafe impl`。 **常见触发**：`unsafe impl Foo for S {}`，Foo 是普通 trait。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0199]: implementing the trait `Foo` is not unsafe
  --> errors/e0199_unsafe_impl_of_safe_trait.rs:17:1
   |
17 | unsafe impl Foo for S {}
   | ^^^^^^^^^^^^^^^^^^^^^
   |
help: remove `unsafe` from this trait implementation
   |
17 - unsafe impl Foo for S {}
17 + impl Foo for S {}
   |
```

**编译器在说什么**："implementing the trait `Foo` is not unsafe"。

**常见的错误直觉**：看到别处有 unsafe impl（如 Send/Sync）就照抄。

**地道修法**：去掉 `unsafe`。

出错的代码：

```rust,compile_fail,E0199
pub trait Foo {}

pub struct S;

unsafe impl Foo for S {}

fn main() {}
```

修好之后：

```rust
pub trait Foo {}

pub struct S;

impl Foo for S {}

fn main() {}
```

示例文件：[`errors/e0199_unsafe_impl_of_safe_trait.rs`](../errors/e0199_unsafe_impl_of_safe_trait.rs) ｜ 修复版：[`errors/fixed/e0199_unsafe_impl_of_safe_trait.rs`](../errors/fixed/e0199_unsafe_impl_of_safe_trait.rs)

### E0200 unsafe trait 必须用 unsafe impl 实现

**一句话**：声明为 `unsafe trait` 的契约，实现者必须亲自担保。 **常见触发**：`impl Zeroable for S {}`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error[E0200]: the trait `Zeroable` requires an `unsafe impl` declaration
  --> errors/e0200_unsafe_trait_needs_unsafe_impl.rs:17:1
   |
17 | impl Zeroable for S {}
   | ^^^^^^^^^^^^^^^^^^^
   |
   = note: the trait `Zeroable` enforces invariants that the compiler can't check. Review the trait documentation and make sure this implementation upholds those invariants before adding the `unsafe` keyword
help: add `unsafe` to this trait implementation
   |
17 | unsafe impl Zeroable for S {}
   | ++++++
```

**编译器在说什么**："the trait `Zeroable` requires an `unsafe impl` declaration"。

**常见的错误直觉**：以为 unsafe 只用于调用函数。

**地道修法**：确认不变量真的成立再写 `unsafe impl`，并在上面用 `// SAFETY:` 注释写明理由。

出错的代码：

```rust,compile_fail,E0200
pub unsafe trait Zeroable {}

pub struct S;

impl Zeroable for S {}

fn main() {}
```

修好之后：

```rust
pub unsafe trait Zeroable {}

pub struct S;

// SAFETY: S 没有字段，全零就是合法值。
unsafe impl Zeroable for S {}

fn main() {}
```

示例文件：[`errors/e0200_unsafe_trait_needs_unsafe_impl.rs`](../errors/e0200_unsafe_trait_needs_unsafe_impl.rs) ｜ 修复版：[`errors/fixed/e0200_unsafe_trait_needs_unsafe_impl.rs`](../errors/fixed/e0200_unsafe_trait_needs_unsafe_impl.rs)

### unsafe_op_in_unsafe_fn unsafe fn 的函数体不再自动是 unsafe 块

**一句话**：2024 版起，`unsafe fn` 里的 unsafe 操作也要显式写 `unsafe { }`。 **常见触发**：`pub unsafe fn f(p: *const i32) -> i32 { *p }`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning[E0133]: dereference of raw pointer is unsafe and requires unsafe block
  --> errors/lint_unsafe_op_in_unsafe_fn.rs:14:5
   |
14 |     *p
   |     ^^ dereference of raw pointer
   |
   = note: raw pointers may be null, dangling or unaligned; they can violate aliasing rules and cause data races: all of these are undefined behavior
note: an unsafe function restricts its caller, but its body is safe by default
  --> errors/lint_unsafe_op_in_unsafe_fn.rs:13:1
   |
13 | pub unsafe fn read(p: *const i32) -> i32 {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = note: for more information, see <https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-op-in-unsafe-fn.html>
   = note: `#[warn(unsafe_op_in_unsafe_fn)]` (part of `#[warn(rust_2024_compatibility)]`) on by default
```

**编译器在说什么**："warning[E0133]: dereference of raw pointer is unsafe and requires unsafe block"，note 里 `#[warn(unsafe_op_in_unsafe_fn)]` on by default。2021 版里没有这条警告。

**常见的错误直觉**：unsafe fn 整个函数体都是 unsafe 的（旧规则）。

**地道修法**：缩小 unsafe 块的范围并写 `// SAFETY:`。

触发警告的代码：

```rust
pub unsafe fn read(p: *const i32) -> i32 {
    *p
}

fn main() {}
```

修好之后：

```rust
pub unsafe fn read(p: *const i32) -> i32 {
    // SAFETY: 调用者保证 p 有效。
    unsafe { *p }
}

fn main() {}
```

示例文件：[`errors/lint_unsafe_op_in_unsafe_fn.rs`](../errors/lint_unsafe_op_in_unsafe_fn.rs) ｜ 修复版：[`errors/fixed/lint_unsafe_op_in_unsafe_fn.rs`](../errors/fixed/lint_unsafe_op_in_unsafe_fn.rs)

### 无错误码 2024 版对 static mut 创建引用是硬错误

**一句话**：对 `static mut` 调用方法会隐式创建 `&mut`，2024 版起这条 lint 默认 deny。 **常见触发**：`unsafe { V.push(1); }`，V 是 static mut Vec。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error: creating a mutable reference to mutable static
  --> errors/msg_static_mut_refs.rs:17:9
   |
17 |         V.push(1);
   |         ^^^^^^^^^ mutable reference to mutable static
   |
   = note: mutable references to mutable statics are dangerous; it's undefined behavior if any other pointer to the static is used or if any other reference is created for the static while the mutable reference lives
   = note: for more information, see <https://doc.rust-lang.org/edition-guide/rust-2024/static-mut-references.html>
   = note: `#[deny(static_mut_refs)]` (part of `#[deny(rust_2024_compatibility)]`) on by default
```

**编译器在说什么**："creating a mutable reference to mutable static"，note: "`#[deny(static_mut_refs)]` (part of `#[deny(rust_2024_compatibility)]`) on by default"，并指向 edition guide 的 static-mut-references 一页。

**常见的错误直觉**：以为包了 unsafe 就万事大吉。

**地道修法**：`Mutex`、`RwLock`、`OnceLock`、`Atomic*`；真的要 static mut 就用 `&raw mut V` 取裸指针。

出错的代码：

```rust,compile_fail
static mut V: Vec<i32> = Vec::new();

pub fn add() {
    unsafe {
        V.push(1);
    }
}

fn main() {}
```

修好之后：

```rust
use std::sync::Mutex;

static V: Mutex<Vec<i32>> = Mutex::new(Vec::new());

pub fn add() {
    V.lock().unwrap().push(1);
}

fn main() {}
```

示例文件：[`errors/msg_static_mut_refs.rs`](../errors/msg_static_mut_refs.rs) ｜ 修复版：[`errors/fixed/msg_static_mut_refs.rs`](../errors/fixed/msg_static_mut_refs.rs)

### 无错误码 2024 版 no_mangle 属性必须写成 unsafe(...)

**一句话**：`#[no_mangle]` 可能造成符号冲突，被标成 unsafe 属性。 **常见触发**：`#[no_mangle] pub extern "C" fn f() {}`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error: unsafe attribute used without unsafe
  --> errors/msg_unsafe_attribute.rs:13:3
   |
13 | #[no_mangle]
   |   ^^^^^^^^^ usage of unsafe attribute
   |
help: wrap the attribute in `unsafe(...)`
   |
13 | #[unsafe(no_mangle)]
   |   +++++++         +
```

**编译器在说什么**："unsafe attribute used without unsafe"，help 建议 `#[unsafe(no_mangle)]`。

**常见的错误直觉**：抄旧教程。

**地道修法**：`#[unsafe(no_mangle)]`。

出错的代码：

```rust,compile_fail
#[no_mangle]
pub extern "C" fn exported() {}

fn main() {}
```

修好之后：

```rust
#[unsafe(no_mangle)]
pub extern "C" fn exported() {}

fn main() {}
```

示例文件：[`errors/msg_unsafe_attribute.rs`](../errors/msg_unsafe_attribute.rs) ｜ 修复版：[`errors/fixed/msg_unsafe_attribute.rs`](../errors/fixed/msg_unsafe_attribute.rs)

### 无错误码 2024 版 extern 块必须写 unsafe

**一句话**：`extern "C" { }` 改为 `unsafe extern "C" { }`。 **常见触发**：`extern "C" { pub fn abs(x: i32) -> i32; }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error: extern blocks must be unsafe
  --> errors/msg_unsafe_extern_block.rs:13:1
   |
13 | / extern "C" {
14 | |     pub fn abs(x: i32) -> i32;
15 | | }
   | |_^
```

**编译器在说什么**："extern blocks must be unsafe"。

**常见的错误直觉**：抄旧版本教程里的 FFI 示例。

**地道修法**：在块前加 `unsafe`，每个函数按实际情况标注 `safe fn`（调用不需要 unsafe）或 `unsafe fn`。

出错的代码：

```rust,compile_fail
extern "C" {
    pub fn abs(x: i32) -> i32;
}

fn main() {}
```

修好之后：

```rust
unsafe extern "C" {
    pub safe fn abs(x: i32) -> i32;
}

fn main() {}
```

示例文件：[`errors/msg_unsafe_extern_block.rs`](../errors/msg_unsafe_extern_block.rs) ｜ 修复版：[`errors/fixed/msg_unsafe_extern_block.rs`](../errors/fixed/msg_unsafe_extern_block.rs)

## 分类：lint 与 clippy 警告

lint 是编译通过但值得你注意的警告。`rustc` 自带的 lint 在 `cargo build` 时就会出现，clippy 的 lint 要 `cargo clippy`。

### clippy::clone_on_copy 对 Copy 类型调用 clone

**一句话**：Copy 类型直接用值即可。 **常见触发**：`x.clone()`，x 是 i32。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: using `clone` on type `i32` which implements the `Copy` trait
  --> errors/lint_clippy_clone_on_copy.rs:14:5
   |
14 |     x.clone()
   |     ^^^^^^^^^ help: try removing the `clone` call: `x`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#clone_on_copy
   = note: `#[warn(clippy::clone_on_copy)]` on by default
```

**编译器在说什么**："using `clone` on type `i32` which implements the `Copy` trait"。

**常见的错误直觉**：习惯性地加 clone。

**地道修法**：删掉 `.clone()`。

触发警告的代码：

```rust
pub fn f(x: i32) -> i32 {
    x.clone()
}

fn main() {}
```

修好之后：

```rust
pub fn f(x: i32) -> i32 {
    x
}

fn main() {}
```

示例文件：[`errors/lint_clippy_clone_on_copy.rs`](../errors/lint_clippy_clone_on_copy.rs) ｜ 修复版：[`errors/fixed/lint_clippy_clone_on_copy.rs`](../errors/fixed/lint_clippy_clone_on_copy.rs)

### clippy::comparison_to_empty 与空字符串比较

**一句话**：`s == ""` 应该写 `s.is_empty()`。 **常见触发**：`s == ""`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: comparison to empty slice
  --> errors/lint_clippy_comparison_to_empty.rs:14:5
   |
14 |     s == ""
   |     ^^^^^^^ help: using `is_empty` is clearer and more explicit: `s.is_empty()`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#comparison_to_empty
   = note: `#[warn(clippy::comparison_to_empty)]` on by default
```

**编译器在说什么**："comparison to empty slice"，help 建议 `s.is_empty()`。

**常见的错误直觉**：来自 Python/JS。

**地道修法**：用 is_empty。

触发警告的代码：

```rust
pub fn blank(s: &str) -> bool {
    s == ""
}

fn main() {}
```

修好之后：

```rust
pub fn blank(s: &str) -> bool {
    s.is_empty()
}

fn main() {}
```

示例文件：[`errors/lint_clippy_comparison_to_empty.rs`](../errors/lint_clippy_comparison_to_empty.rs) ｜ 修复版：[`errors/fixed/lint_clippy_comparison_to_empty.rs`](../errors/fixed/lint_clippy_comparison_to_empty.rs)

### clippy::len_zero 用 len() == 0 判断空

**一句话**：请用 `is_empty()`。 **常见触发**：`v.len() == 0`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: length comparison to zero
  --> errors/lint_clippy_len_zero.rs:14:5
   |
14 |     v.len() == 0
   |     ^^^^^^^^^^^^ help: using `is_empty` is clearer and more explicit: `v.is_empty()`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#len_zero
   = note: `#[warn(clippy::len_zero)]` on by default
```

**编译器在说什么**："length comparison to zero"，help 给出 `v.is_empty()`。

**常见的错误直觉**：来自 C 的 `size == 0`。

**地道修法**：用 `is_empty()`。

触发警告的代码：

```rust
pub fn empty(v: &[i32]) -> bool {
    v.len() == 0
}

fn main() {}
```

修好之后：

```rust
pub fn empty(v: &[i32]) -> bool {
    v.is_empty()
}

fn main() {}
```

示例文件：[`errors/lint_clippy_len_zero.rs`](../errors/lint_clippy_len_zero.rs) ｜ 修复版：[`errors/fixed/lint_clippy_len_zero.rs`](../errors/fixed/lint_clippy_len_zero.rs)

### clippy::let_and_return 先 let 再立刻返回

**一句话**：`let x = expr; x` 可以直接写 `expr`。 **常见触发**：`let r = a + 1; r`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: returning the result of a `let` binding from a block
  --> errors/lint_clippy_let_and_return.rs:15:5
   |
14 |     let r = a + 1;
   |     -------------- unnecessary `let` binding
15 |     r
   |     ^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#let_and_return
   = note: `#[warn(clippy::let_and_return)]` on by default
help: return the expression directly
   |
14 ~     
15 ~     a + 1
   |
```

**编译器在说什么**："returning the result of a `let` binding from a block"。

**常见的错误直觉**：为了调试方便加了中间变量。

**地道修法**：直接写表达式；如果变量名有解释作用，则保留并在 clippy 里允许。

触发警告的代码：

```rust
pub fn f(a: i32) -> i32 {
    let r = a + 1;
    r
}

fn main() {}
```

修好之后：

```rust
pub fn f(a: i32) -> i32 {
    a + 1
}

fn main() {}
```

示例文件：[`errors/lint_clippy_let_and_return.rs`](../errors/lint_clippy_let_and_return.rs) ｜ 修复版：[`errors/fixed/lint_clippy_let_and_return.rs`](../errors/fixed/lint_clippy_let_and_return.rs)

### clippy::manual_map 手写了 Option::map

**一句话**：`match o { Some(x) => Some(f(x)), None => None }` 就是 `o.map(f)`。 **常见触发**：上面那个 match。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: manual implementation of `Option::map`
  --> errors/lint_clippy_manual_map.rs:14:5
   |
14 | /     match o {
15 | |         Some(x) => Some(x + 1),
16 | |         None => None,
17 | |     }
   | |_____^ help: try: `o.map(|x| x + 1)`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#manual_map
   = note: `#[warn(clippy::manual_map)]` on by default
```

**编译器在说什么**："manual implementation of `Option::map`"。

**常见的错误直觉**：习惯 match。

**地道修法**：用组合子；逻辑复杂时 match 反而更清楚，别硬套。

触发警告的代码：

```rust
pub fn inc(o: Option<i32>) -> Option<i32> {
    match o {
        Some(x) => Some(x + 1),
        None => None,
    }
}

fn main() {}
```

修好之后：

```rust
pub fn inc(o: Option<i32>) -> Option<i32> {
    o.map(|x| x + 1)
}

fn main() {}
```

示例文件：[`errors/lint_clippy_manual_map.rs`](../errors/lint_clippy_manual_map.rs) ｜ 修复版：[`errors/fixed/lint_clippy_manual_map.rs`](../errors/fixed/lint_clippy_manual_map.rs)

### clippy::manual_range_contains 手写区间判断

**一句话**：`x >= 1 && x <= 10` 可以写成 `(1..=10).contains(&x)`。 **常见触发**：上面那个条件。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: manual `RangeInclusive::contains` implementation
  --> errors/lint_clippy_manual_range_contains.rs:14:5
   |
14 |     x >= 1 && x <= 10
   |     ^^^^^^^^^^^^^^^^^ help: use: `(1..=10).contains(&x)`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#manual_range_contains
   = note: `#[warn(clippy::manual_range_contains)]` on by default
```

**编译器在说什么**："manual `RangeInclusive::contains` implementation"。

**常见的错误直觉**：来自 C。

**地道修法**：用区间的 `contains`。

触发警告的代码：

```rust
pub fn in_range(x: i32) -> bool {
    x >= 1 && x <= 10
}

fn main() {}
```

修好之后：

```rust
pub fn in_range(x: i32) -> bool {
    (1..=10).contains(&x)
}

fn main() {}
```

示例文件：[`errors/lint_clippy_manual_range_contains.rs`](../errors/lint_clippy_manual_range_contains.rs) ｜ 修复版：[`errors/fixed/lint_clippy_manual_range_contains.rs`](../errors/fixed/lint_clippy_manual_range_contains.rs)

### clippy::map_clone 用 map 手写了 cloned

**一句话**：`.map(|x| x.clone())` 等价于 `.cloned()`。 **常见触发**：`v.iter().map(|s| s.clone())`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: you are using an explicit closure for cloning elements
  --> errors/lint_clippy_map_clone.rs:14:5
   |
14 | /     v.iter()
15 | |         .map(|s| s.clone())
   | |___________________________^ help: consider calling the dedicated `cloned` method: `v.iter().cloned()`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#map_clone
   = note: `#[warn(clippy::map_clone)]` on by default
```

**编译器在说什么**："you are using an explicit closure for cloning elements"。

**常见的错误直觉**：不知道有 cloned。

**地道修法**：`.cloned()`。

触发警告的代码：

```rust
pub fn numbered(v: &[String]) -> Vec<String> {
    v.iter()
        .map(|s| s.clone())
        .enumerate()
        .map(|(i, s)| format!("{i}:{s}"))
        .collect()
}

fn main() {}
```

修好之后：

```rust
pub fn numbered(v: &[String]) -> Vec<String> {
    v.iter()
        .cloned()
        .enumerate()
        .map(|(i, s)| format!("{i}:{s}"))
        .collect()
}

fn main() {}
```

示例文件：[`errors/lint_clippy_map_clone.rs`](../errors/lint_clippy_map_clone.rs) ｜ 修复版：[`errors/fixed/lint_clippy_map_clone.rs`](../errors/fixed/lint_clippy_map_clone.rs)

### clippy::needless_bool if 条件返回 true/false

**一句话**：`if c { true } else { false }` 就是 `c`。 **常见触发**：上面那个 if。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: this if-then-else expression returns a bool literal
  --> errors/lint_clippy_needless_bool.rs:14:5
   |
14 |     if x > 1 { true } else { false }
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ help: you can reduce it to: `x > 1`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#needless_bool
   = note: `#[warn(clippy::needless_bool)]` on by default
```

**编译器在说什么**："this if-then-else expression returns a bool literal"，help 给出 `x > 1`。

**常见的错误直觉**：来自没有表达式的语言。

**地道修法**：直接返回条件。

触发警告的代码：

```rust
pub fn big(x: i32) -> bool {
    if x > 1 { true } else { false }
}

fn main() {}
```

修好之后：

```rust
pub fn big(x: i32) -> bool {
    x > 1
}

fn main() {}
```

示例文件：[`errors/lint_clippy_needless_bool.rs`](../errors/lint_clippy_needless_bool.rs) ｜ 修复版：[`errors/fixed/lint_clippy_needless_bool.rs`](../errors/fixed/lint_clippy_needless_bool.rs)

### clippy::needless_borrow 多余的借用

**一句话**：本身已经是引用，再加一个 `&` 会被编译器自动解引用回去。 **常见触发**：`g(&s)`，s 已经是 `&str`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: this expression creates a reference which is immediately dereferenced by the compiler
  --> errors/lint_clippy_needless_borrow.rs:18:7
   |
18 |     g(&s)
   |       ^^ help: change this to: `s`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#needless_borrow
   = note: `#[warn(clippy::needless_borrow)]` on by default
```

**编译器在说什么**："this expression creates a reference which is immediately dereferenced by the compiler"。

**常见的错误直觉**：在借用错误面前"多加一个 & 试试"。

**地道修法**：去掉。

触发警告的代码：

```rust
fn g(s: &str) -> usize {
    s.len()
}

pub fn f(s: &str) -> usize {
    g(&s)
}

fn main() {}
```

修好之后：

```rust
fn g(s: &str) -> usize {
    s.len()
}

pub fn f(s: &str) -> usize {
    g(s)
}

fn main() {}
```

示例文件：[`errors/lint_clippy_needless_borrow.rs`](../errors/lint_clippy_needless_borrow.rs) ｜ 修复版：[`errors/fixed/lint_clippy_needless_borrow.rs`](../errors/fixed/lint_clippy_needless_borrow.rs)

### clippy::needless_lifetimes 可以省略的生命周期标注

**一句话**：能被省略规则推断出来的生命周期不需要手写。 **常见触发**：`fn f<'a>(x: &'a str) -> &'a str`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: the following explicit lifetimes could be elided: 'a
  --> errors/lint_clippy_needless_lifetimes.rs:13:14
   |
13 | pub fn first<'a>(x: &'a str) -> &'a str {
   |              ^^      ^^          ^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#needless_lifetimes
   = note: `#[warn(clippy::needless_lifetimes)]` on by default
help: elide the lifetimes
   |
13 - pub fn first<'a>(x: &'a str) -> &'a str {
13 + pub fn first(x: &str) -> &str {
   |
```

**编译器在说什么**："the following explicit lifetimes could be elided: 'a"。

**常见的错误直觉**：看到引用就加 `'a`。

**地道修法**：删除；多个引用参数、方法返回值借自某一个参数时才需要手写。

触发警告的代码：

```rust
pub fn first<'a>(x: &'a str) -> &'a str {
    &x[..1]
}

fn main() {}
```

修好之后：

```rust
pub fn first(x: &str) -> &str {
    &x[..1]
}

fn main() {}
```

示例文件：[`errors/lint_clippy_needless_lifetimes.rs`](../errors/lint_clippy_needless_lifetimes.rs) ｜ 修复版：[`errors/fixed/lint_clippy_needless_lifetimes.rs`](../errors/fixed/lint_clippy_needless_lifetimes.rs)

### clippy::needless_range_loop 用下标遍历，其实直接遍历元素即可

**一句话**：`for i in 0..v.len()` 只用来取 `v[i]`。 **常见触发**：`for i in 0..v.len() { s += v[i]; }`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: the loop variable `i` is only used to index `v`
  --> errors/lint_clippy_needless_range_loop.rs:15:14
   |
15 |     for i in 0..v.len() {
   |              ^^^^^^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#needless_range_loop
   = note: `#[warn(clippy::needless_range_loop)]` on by default
help: consider using an iterator
   |
15 -     for i in 0..v.len() {
15 +     for <item> in &v {
   |
```

**编译器在说什么**："the loop variable `i` is only used to index `v`"，help 给出 "consider using an iterator"。

**常见的错误直觉**：来自 C 风格的 for。

**地道修法**：需要下标时用 `for (i, x) in v.iter().enumerate()`。

触发警告的代码：

```rust
pub fn total(v: &[i32]) -> i32 {
    let mut s = 0;
    for i in 0..v.len() {
        s += v[i];
    }
    s
}

fn main() {}
```

修好之后：

```rust
pub fn total(v: &[i32]) -> i32 {
    let mut s = 0;
    for x in v {
        s += *x;
    }
    s
}

fn main() {}
```

示例文件：[`errors/lint_clippy_needless_range_loop.rs`](../errors/lint_clippy_needless_range_loop.rs) ｜ 修复版：[`errors/fixed/lint_clippy_needless_range_loop.rs`](../errors/fixed/lint_clippy_needless_range_loop.rs)

### clippy::needless_return 函数末尾多余的 return

**一句话**：Rust 函数最后一个表达式就是返回值。 **常见触发**：`fn f() -> i32 { return 1; }`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: unneeded `return` statement
  --> errors/lint_clippy_needless_return.rs:14:5
   |
14 |     return 1;
   |     ^^^^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#needless_return
   = note: `#[warn(clippy::needless_return)]` on by default
help: remove `return`
   |
14 -     return 1;
14 +     1
   |
```

**编译器在说什么**："unneeded `return` statement"。

**常见的错误直觉**：来自 C/Java。

**地道修法**：末尾写 `1`；提前退出才写 `return`。

触发警告的代码：

```rust
pub fn f() -> i32 {
    return 1;
}

fn main() {}
```

修好之后：

```rust
pub fn f() -> i32 {
    1
}

fn main() {}
```

示例文件：[`errors/lint_clippy_needless_return.rs`](../errors/lint_clippy_needless_return.rs) ｜ 修复版：[`errors/fixed/lint_clippy_needless_return.rs`](../errors/fixed/lint_clippy_needless_return.rs)

### clippy::new_without_default 有无参 new() 却没有 Default

**一句话**：标准库约定：无参构造应同时实现 `Default`。 **常见触发**：`impl S { pub fn new() -> S }`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: you should consider adding a `Default` implementation for `S`
  --> errors/lint_clippy_new_without_default.rs:18:5
   |
18 | /     pub fn new() -> S {
19 | |         S { n: 0 }
20 | |     }
   | |_____^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#new_without_default
   = note: `#[warn(clippy::new_without_default)]` on by default
help: try adding this
   |
17 + impl Default for S {
18 +     fn default() -> Self {
19 +         Self::new()
20 +     }
21 + }
   |
```

**编译器在说什么**："you should consider adding a `Default` implementation for `S`"。

**常见的错误直觉**：只写 new。

**地道修法**：derive Default；有特殊初始值时手写 impl，并让 new 调用它（或反过来）。

触发警告的代码：

```rust
pub struct S {
    pub n: i32,
}

impl S {
    pub fn new() -> S {
        S { n: 0 }
    }
}

fn main() {}
```

修好之后：

```rust
#[derive(Default)]
pub struct S {
    pub n: i32,
}

impl S {
    pub fn new() -> S {
        S::default()
    }
}

fn main() {}
```

示例文件：[`errors/lint_clippy_new_without_default.rs`](../errors/lint_clippy_new_without_default.rs) ｜ 修复版：[`errors/fixed/lint_clippy_new_without_default.rs`](../errors/fixed/lint_clippy_new_without_default.rs)

### clippy::ptr_arg 参数用了 &Vec<T> / &String

**一句话**：函数只读时，参数应该是 `&[T]` / `&str`。 **常见触发**：`fn len(v: &Vec<i32>)`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: writing `&Vec` instead of `&[_]` involves a new object where a slice will do
  --> errors/lint_clippy_ptr_arg.rs:13:17
   |
13 | pub fn count(v: &Vec<i32>) -> usize {
   |                 ^^^^^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#ptr_arg
   = note: `#[warn(clippy::ptr_arg)]` on by default
help: change this to
   |
13 - pub fn count(v: &Vec<i32>) -> usize {
13 + pub fn count(v: &[i32]) -> usize {
   |
```

**编译器在说什么**："writing `&Vec` instead of `&[_]` involves a new object where a slice will do"。

**常见的错误直觉**：以为类型写得越具体越好。

**地道修法**：只读用切片；需要 push 才用 `&mut Vec<T>`；字符串用 `&str`，路径用 `&Path`。

触发警告的代码：

```rust
pub fn count(v: &Vec<i32>) -> usize {
    v.len()
}

fn main() {}
```

修好之后：

```rust
pub fn count(v: &[i32]) -> usize {
    v.len()
}

fn main() {}
```

示例文件：[`errors/lint_clippy_ptr_arg.rs`](../errors/lint_clippy_ptr_arg.rs) ｜ 修复版：[`errors/fixed/lint_clippy_ptr_arg.rs`](../errors/fixed/lint_clippy_ptr_arg.rs)

### clippy::redundant_clone 多余的 clone

**一句话**：克隆后原值再也没有被使用，直接移动即可。 **常见触发**：`let t = s.clone();`，s 之后不再使用。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: redundant clone
  --> errors/lint_clippy_redundant_clone.rs:17:14
   |
17 |     let t = s.clone();
   |              ^^^^^^^^ help: remove this
   |
note: this value is dropped without further use
  --> errors/lint_clippy_redundant_clone.rs:17:13
   |
17 |     let t = s.clone();
   |             ^
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#redundant_clone
note: the lint level is defined here
  --> errors/lint_clippy_redundant_clone.rs:13:9
   |
13 | #![warn(clippy::redundant_clone)]
   |         ^^^^^^^^^^^^^^^^^^^^^^^
```

**编译器在说什么**："redundant clone"，note 指出 "this value is dropped without further use"。这条 lint 目前属于 nursery 组，文件开头用 `#![warn(clippy::redundant_clone)]` 打开。

**常见的错误直觉**：为了让编译器闭嘴而到处 clone。

**地道修法**：去掉 clone；先理解借用错误再决定是否 clone，不要"报错就 clone"。

触发警告的代码：

```rust
#![warn(clippy::redundant_clone)]

pub fn f() -> usize {
    let s = String::from("abc");
    let t = s.clone();
    t.len()
}

fn main() {}
```

修好之后：

```rust
#![warn(clippy::redundant_clone)]

pub fn f() -> usize {
    let s = String::from("abc");
    s.len()
}

fn main() {}
```

示例文件：[`errors/lint_clippy_redundant_clone.rs`](../errors/lint_clippy_redundant_clone.rs) ｜ 修复版：[`errors/fixed/lint_clippy_redundant_clone.rs`](../errors/fixed/lint_clippy_redundant_clone.rs)

### clippy::redundant_closure 多余的闭包

**一句话**：`|x| f(x)` 就是 `f`。 **常见触发**：`.map(|x| double(x))`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: redundant closure
  --> errors/lint_clippy_redundant_closure.rs:18:16
   |
18 |     (0..3).map(|x| double(x)).collect()
   |                ^^^^^^^^^^^^^ help: replace the closure with the function itself: `double`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#redundant_closure
   = note: `#[warn(clippy::redundant_closure)]` on by default
```

**编译器在说什么**："redundant closure"，help 给出 `double`。

**常见的错误直觉**：来自 JS 的箭头函数习惯。

**地道修法**：直接传函数名（或 `Type::method`）。

触发警告的代码：

```rust
fn double(x: i32) -> i32 {
    x * 2
}

pub fn f() -> Vec<i32> {
    (0..3).map(|x| double(x)).collect()
}

fn main() {}
```

修好之后：

```rust
fn double(x: i32) -> i32 {
    x * 2
}

pub fn f() -> Vec<i32> {
    (0..3).map(double).collect()
}

fn main() {}
```

示例文件：[`errors/lint_clippy_redundant_closure.rs`](../errors/lint_clippy_redundant_closure.rs) ｜ 修复版：[`errors/fixed/lint_clippy_redundant_closure.rs`](../errors/fixed/lint_clippy_redundant_closure.rs)

### clippy::redundant_field_names 字段名与变量名相同却写了两遍

**一句话**：`P { x: x }` 可以简写成 `P { x }`。 **常见触发**：上面那个初始化。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: redundant field names in struct initialization
  --> errors/lint_clippy_redundant_field_names.rs:18:9
   |
18 |     P { x: x }
   |         ^^^^ help: replace it with: `x`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#redundant_field_names
   = note: `#[warn(clippy::redundant_field_names)]` on by default
```

**编译器在说什么**："redundant field names in struct initialization"。

**常见的错误直觉**：来自 JS 早期没有简写的写法。

**地道修法**：简写。

触发警告的代码：

```rust
pub struct P {
    pub x: i32,
}

pub fn make(x: i32) -> P {
    P { x: x }
}

fn main() {}
```

修好之后：

```rust
pub struct P {
    pub x: i32,
}

pub fn make(x: i32) -> P {
    P { x }
}

fn main() {}
```

示例文件：[`errors/lint_clippy_redundant_field_names.rs`](../errors/lint_clippy_redundant_field_names.rs) ｜ 修复版：[`errors/fixed/lint_clippy_redundant_field_names.rs`](../errors/fixed/lint_clippy_redundant_field_names.rs)

### clippy::single_match 只关心一个分支的 match

**一句话**：只匹配一种情况，其余什么都不做，用 `if let` 更简洁。 **常见触发**：`match o { Some(x) => .., _ => () }`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: you seem to be trying to use `match` for destructuring a single pattern. Consider using `if let`
  --> errors/lint_clippy_single_match.rs:14:5
   |
14 | /     match o {
15 | |         Some(x) => println!("{x}"),
16 | |         _ => (),
17 | |     }
   | |_____^ help: try: `if let Some(x) = o { println!("{x}") }`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#single_match
   = note: `#[warn(clippy::single_match)]` on by default
```

**编译器在说什么**："you seem to be trying to use `match` for destructuring a single pattern. Consider using `if let`"。

**常见的错误直觉**：习惯了 match。

**地道修法**：`if let`；需要 else 分支时也可以 `if let ... else`。

触发警告的代码：

```rust
pub fn show(o: Option<i32>) {
    match o {
        Some(x) => println!("{x}"),
        _ => (),
    }
}

fn main() {}
```

修好之后：

```rust
pub fn show(o: Option<i32>) {
    if let Some(x) = o {
        println!("{x}");
    }
}

fn main() {}
```

示例文件：[`errors/lint_clippy_single_match.rs`](../errors/lint_clippy_single_match.rs) ｜ 修复版：[`errors/fixed/lint_clippy_single_match.rs`](../errors/fixed/lint_clippy_single_match.rs)

### clippy::unwrap_or_default 用 unwrap_or_else(T::new) 代替 unwrap_or_default

**一句话**：默认值就是 `Default::default()`。 **常见触发**：`o.unwrap_or_else(String::new)`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: use of `unwrap_or_else` to construct default value
  --> errors/lint_clippy_unwrap_or_default.rs:14:7
   |
14 |     o.unwrap_or_else(String::new)
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^ help: try: `unwrap_or_default()`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#unwrap_or_default
   = note: `#[warn(clippy::unwrap_or_default)]` on by default
```

**编译器在说什么**："use of `unwrap_or_else` to construct default value"。

**常见的错误直觉**：不知道 `unwrap_or_default`。

**地道修法**：`unwrap_or_default()`。

触发警告的代码：

```rust
pub fn name(o: Option<String>) -> String {
    o.unwrap_or_else(String::new)
}

fn main() {}
```

修好之后：

```rust
pub fn name(o: Option<String>) -> String {
    o.unwrap_or_default()
}

fn main() {}
```

示例文件：[`errors/lint_clippy_unwrap_or_default.rs`](../errors/lint_clippy_unwrap_or_default.rs) ｜ 修复版：[`errors/fixed/lint_clippy_unwrap_or_default.rs`](../errors/fixed/lint_clippy_unwrap_or_default.rs)

### clippy::useless_vec 用 vec! 创建了其实可以是数组的东西

**一句话**：大小固定且不需要增长时，数组 `[..]` 就够，不用堆分配。 **常见触发**：`let v = vec![1, 2, 3]; v.iter().sum()`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: useless use of `vec!`
  --> errors/lint_clippy_useless_vec.rs:14:13
   |
14 |     let v = vec![1, 2, 3];
   |             ^^^^^^^^^^^^^ help: you can use an array directly: `[1, 2, 3]`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.97.0/index.html#useless_vec
   = note: `#[warn(clippy::useless_vec)]` on by default
```

**编译器在说什么**："useless use of `vec!`"，help 建议改成数组。

**常见的错误直觉**：以为集合都得用 Vec。

**地道修法**：只读/定长用数组或切片；要增删才用 Vec。

触发警告的代码：

```rust
pub fn f() -> i32 {
    let v = vec![1, 2, 3];
    v.iter().sum()
}

fn main() {}
```

修好之后：

```rust
pub fn f() -> i32 {
    let v = [1, 2, 3];
    v.iter().sum()
}

fn main() {}
```

示例文件：[`errors/lint_clippy_useless_vec.rs`](../errors/lint_clippy_useless_vec.rs) ｜ 修复版：[`errors/fixed/lint_clippy_useless_vec.rs`](../errors/fixed/lint_clippy_useless_vec.rs)

### dead_code 函数/字段从未被使用

**一句话**：私有项没有任何地方用到它。 **常见触发**：`fn helper() {}` 没有人调用。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: function `helper` is never used
  --> errors/lint_dead_code.rs:13:4
   |
13 | fn helper() {}
   |    ^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default
```

**编译器在说什么**："function `helper` is never used"，note 说明 `#[warn(dead_code)]` on by default。

**常见的错误直觉**：留着以后可能用。

**地道修法**：删掉（版本控制里找得回来）；确实暂时需要时用 `#[allow(dead_code)]` 并写明原因；测试辅助代码放在 `#[cfg(test)]` 下。

触发警告的代码：

```rust
fn helper() {}

fn main() {}
```

修好之后：

```rust
pub fn helper() {}

fn main() {}
```

示例文件：[`errors/lint_dead_code.rs`](../errors/lint_dead_code.rs) ｜ 修复版：[`errors/fixed/lint_dead_code.rs`](../errors/fixed/lint_dead_code.rs)

### dropping_copy_types 对 Copy 类型调用 drop

**一句话**：Copy 类型的 drop 只是销毁一份拷贝，什么也不会发生。 **常见触发**：`drop(n)`，n 是 i32。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: calls to `std::mem::drop` with a value that implements `Copy` does nothing
  --> errors/lint_dropping_copy_types.rs:15:5
   |
15 |     drop(n);
   |     ^^^^^-^
   |          |
   |          argument has type `i32`
   |
   = note: `#[warn(dropping_copy_types)]` on by default
help: use `let _ = ...` to ignore the expression or result
   |
15 -     drop(n);
15 +     let _ = n;
   |
```

**编译器在说什么**："calls to `std::mem::drop` with a value that implements `Copy` does nothing"。

**常见的错误直觉**：想"释放"一个变量。

**地道修法**：删掉；想缩短借用范围，用花括号限定作用域。

触发警告的代码：

```rust
pub fn f() {
    let n = 5;
    drop(n);
}

fn main() {}
```

修好之后：

```rust
pub fn f() {
    let n = 5;
    println!("{n}");
}

fn main() {}
```

示例文件：[`errors/lint_dropping_copy_types.rs`](../errors/lint_dropping_copy_types.rs) ｜ 修复版：[`errors/fixed/lint_dropping_copy_types.rs`](../errors/fixed/lint_dropping_copy_types.rs)

### mismatched_lifetime_syntaxes 生命周期写法前后不一致

**一句话**：参数里用了省略的引用，返回类型里隐藏了生命周期，读者看不出关联。 **常见触发**：`fn f(s: &str) -> std::str::Chars`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: hiding a lifetime that's elided elsewhere is confusing
  --> errors/lint_mismatched_lifetime_syntaxes.rs:13:17
   |
13 | pub fn chars(s: &str) -> std::str::Chars {
   |                 ^^^^     ^^^^^^^^^^^^^^^ the same lifetime is hidden here
   |                 |
   |                 the lifetime is elided here
   |
   = help: the same lifetime is referred to in inconsistent ways, making the signature confusing
   = note: `#[warn(mismatched_lifetime_syntaxes)]` on by default
help: use `'_` for type paths
   |
13 | pub fn chars(s: &str) -> std::str::Chars<'_> {
   |                                         ++++
```

**编译器在说什么**："hiding a lifetime that's elided elsewhere is confusing"，help 建议 `Chars<'_>`。

**常见的错误直觉**：省略规则能编译，就省到底。

**地道修法**：在返回类型里补 `<'_>`。

触发警告的代码：

```rust
pub fn chars(s: &str) -> std::str::Chars {
    s.chars()
}

fn main() {}
```

修好之后：

```rust
pub fn chars(s: &str) -> std::str::Chars<'_> {
    s.chars()
}

fn main() {}
```

示例文件：[`errors/lint_mismatched_lifetime_syntaxes.rs`](../errors/lint_mismatched_lifetime_syntaxes.rs) ｜ 修复版：[`errors/fixed/lint_mismatched_lifetime_syntaxes.rs`](../errors/fixed/lint_mismatched_lifetime_syntaxes.rs)

### non_camel_case_types 类型名不是 UpperCamelCase

**一句话**：结构体、枚举、trait 的名字应当 UpperCamelCase。 **常见触发**：`struct my_type;`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: type `my_type` should have an upper camel case name
  --> errors/lint_non_camel_case_types.rs:13:12
   |
13 | pub struct my_type;
   |            ^^^^^^^ help: convert the identifier to upper camel case: `MyType`
   |
   = note: `#[warn(non_camel_case_types)]` (part of `#[warn(nonstandard_style)]`) on by default
```

**编译器在说什么**："type `my_type` should have an upper camel case name"。

**常见的错误直觉**：来自 C 的 `my_type_t`。

**地道修法**：改名。

触发警告的代码：

```rust
pub struct my_type;

fn main() {}
```

修好之后：

```rust
pub struct MyType;

fn main() {}
```

示例文件：[`errors/lint_non_camel_case_types.rs`](../errors/lint_non_camel_case_types.rs) ｜ 修复版：[`errors/fixed/lint_non_camel_case_types.rs`](../errors/fixed/lint_non_camel_case_types.rs)

### non_snake_case 函数/变量名不是 snake_case

**一句话**：Rust 的约定：函数、变量、模块用 snake_case。 **常见触发**：`fn MyFunc()`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: function `MyFunc` should have a snake case name
  --> errors/lint_non_snake_case.rs:13:8
   |
13 | pub fn MyFunc() {}
   |        ^^^^^^ help: convert the identifier to snake case: `my_func`
   |
   = note: `#[warn(non_snake_case)]` (part of `#[warn(nonstandard_style)]`) on by default
```

**编译器在说什么**："function `MyFunc` should have a snake case name"，help 给出建议名字。

**常见的错误直觉**：来自 Java/Swift 的 camelCase。

**地道修法**：用 `cargo clippy`/`rust-analyzer` 的重命名一键改掉。

触发警告的代码：

```rust
pub fn MyFunc() {}

fn main() {}
```

修好之后：

```rust
pub fn my_func() {}

fn main() {}
```

示例文件：[`errors/lint_non_snake_case.rs`](../errors/lint_non_snake_case.rs) ｜ 修复版：[`errors/fixed/lint_non_snake_case.rs`](../errors/fixed/lint_non_snake_case.rs)

### 无错误码 字面量超出类型范围

**一句话**：deny 级 lint：`256` 装不进 u8。 **常见触发**：`fn f() -> u8 { 256 }`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error: literal out of range for `u8`
  --> errors/lint_overflowing_literals.rs:14:5
   |
14 |     256
   |     ^^^
   |
   = note: the literal `256` does not fit into the type `u8` whose range is `0..=255`
   = note: `#[deny(overflowing_literals)]` on by default
```

**编译器在说什么**："literal out of range for `u8`"，note: "the literal `256` does not fit into the type `u8` whose range is `0..=255`"。没有错误码，因为它是 lint。

**常见的错误直觉**：以为会自动回绕。

**地道修法**：换成 `u16`；确实要回绕用 `wrapping_*`、`as`。

出错的代码：

```rust,compile_fail
pub fn f() -> u8 {
    256
}

fn main() {}
```

修好之后：

```rust
pub fn f() -> u16 {
    256
}

fn main() {}
```

示例文件：[`errors/lint_overflowing_literals.rs`](../errors/lint_overflowing_literals.rs) ｜ 修复版：[`errors/fixed/lint_overflowing_literals.rs`](../errors/fixed/lint_overflowing_literals.rs)

### 无错误码 编译期就能确定会越界

**一句话**：deny 级 lint：对定长数组用常量下标越界。 **常见触发**：`let a = [1, 2, 3]; a[5]`。

真实报错（本机 rustc 1.97.1 实测，行号是示例文件里的行号）：

```text
error: this operation will panic at runtime
  --> errors/lint_unconditional_panic.rs:15:5
   |
15 |     a[5]
   |     ^^^^ index out of bounds: the length is 3 but the index is 5
   |
   = note: `#[deny(unconditional_panic)]` on by default
```

**编译器在说什么**："this operation will panic at runtime"，label 写着 "index out of bounds: the length is 3 but the index is 5"。

**常见的错误直觉**：以为越界只会在运行时报。

**地道修法**：修正下标；下标来自运行时数据时，用 `a.get(i)` 并处理 None。

出错的代码：

```rust,compile_fail
pub fn f() -> i32 {
    let a = [1, 2, 3];
    a[5]
}

fn main() {}
```

修好之后：

```rust
pub fn f() -> i32 {
    let a = [1, 2, 3];
    a[2]
}

fn main() {}
```

示例文件：[`errors/lint_unconditional_panic.rs`](../errors/lint_unconditional_panic.rs) ｜ 修复版：[`errors/fixed/lint_unconditional_panic.rs`](../errors/fixed/lint_unconditional_panic.rs)

### unreachable_code 永远执行不到的代码

**一句话**：`return`/`panic!`/`break` 之后的语句不会执行。 **常见触发**：`return 1; println!("never");`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: unreachable statement
  --> errors/lint_unreachable_code.rs:15:5
   |
14 |     return 1;
   |     -------- any code following this expression is unreachable
15 |     println!("never");
   |     ^^^^^^^^^^^^^^^^^ unreachable statement
   |
   = note: `#[warn(unreachable_code)]` (part of `#[warn(unused)]`) on by default
```

**编译器在说什么**："unreachable statement"，label 指出是 `return` 导致后面不可达。

**常见的错误直觉**：调试时留下的残留代码。

**地道修法**：删除，或把 return 挪到后面。

触发警告的代码：

```rust
pub fn f() -> i32 {
    return 1;
    println!("never");
}

fn main() {}
```

修好之后：

```rust
pub fn f() -> i32 {
    println!("once");
    1
}

fn main() {}
```

示例文件：[`errors/lint_unreachable_code.rs`](../errors/lint_unreachable_code.rs) ｜ 修复版：[`errors/fixed/lint_unreachable_code.rs`](../errors/fixed/lint_unreachable_code.rs)

### unused_assignments 赋的值从未被读取

**一句话**：变量被赋值后，在被读取之前又被覆盖。 **常见触发**：`let mut x = 1; x = 2; x`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: value assigned to `x` is never read
  --> errors/lint_unused_assignments.rs:14:17
   |
14 |     let mut x = 1;
   |                 ^ this value is reassigned later and never used
15 |     x = 2;
   |     ----- `x` is overwritten here before the previous value is read
   |
   = note: `#[warn(unused_assignments)]` (part of `#[warn(unused)]`) on by default
```

**编译器在说什么**："value assigned to `x` is never read"，label: "this value is reassigned later and never used"，另一处 label 指出 `x` is overwritten here before the previous value is read。

**常见的错误直觉**：先给个初始值。

**地道修法**：直接用最终值初始化；或检查是不是少写了 `+=`。

触发警告的代码：

```rust
pub fn f() -> i32 {
    let mut x = 1;
    x = 2;
    x
}

fn main() {}
```

修好之后：

```rust
pub fn f() -> i32 {
    let x = 2;
    x
}

fn main() {}
```

示例文件：[`errors/lint_unused_assignments.rs`](../errors/lint_unused_assignments.rs) ｜ 修复版：[`errors/fixed/lint_unused_assignments.rs`](../errors/fixed/lint_unused_assignments.rs)

### unused_imports 导入了但没有使用

**一句话**：`use` 的名字没有被用到。 **常见触发**：`use std::collections::HashMap;` 但没用。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: unused import: `std::collections::HashMap`
  --> errors/lint_unused_imports.rs:13:5
   |
13 | use std::collections::HashMap;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default
```

**编译器在说什么**："unused import: `std::collections::HashMap`"。

**常见的错误直觉**：先 use 好，之后要用。

**地道修法**：删除；`cargo fix --allow-dirty` 可以批量清理；`rustfmt` 不会帮你删。

触发警告的代码：

```rust
use std::collections::HashMap;

pub fn f() -> i32 {
    1
}

fn main() {}
```

修好之后：

```rust
pub fn f() -> i32 {
    1
}

fn main() {}
```

示例文件：[`errors/lint_unused_imports.rs`](../errors/lint_unused_imports.rs) ｜ 修复版：[`errors/fixed/lint_unused_imports.rs`](../errors/fixed/lint_unused_imports.rs)

### unused_must_use 忽略了必须处理的返回值（Result）

**一句话**：`Result` 被标记为 `#[must_use]`，丢掉它会收到警告。 **常见触发**：`"5".parse::<i32>();`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: unused `Result` that must be used
  --> errors/lint_unused_must_use.rs:14:5
   |
14 |     "5".parse::<i32>();
   |     ^^^^^^^^^^^^^^^^^^
   |
   = note: this `Result` may be an `Err` variant, which should be handled
   = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: use `let _ = ...` to ignore the resulting value
   |
14 |     let _ = "5".parse::<i32>();
   |     +++++++
```

**编译器在说什么**："unused `Result` that must be used"，note 提示 "this `Result` may be an `Err` variant, which should be handled"。

**常见的错误直觉**：从 Java 习惯了"不 catch 就是没事"。

**地道修法**：处理它；真的无所谓时写 `let _ = f();` 明确表示"我知道，我不在乎"。

触发警告的代码：

```rust
pub fn demo() {
    "5".parse::<i32>();
}

fn main() {}
```

修好之后：

```rust
pub fn demo() -> i32 {
    "5".parse::<i32>().unwrap_or(0)
}

fn main() {}
```

示例文件：[`errors/lint_unused_must_use.rs`](../errors/lint_unused_must_use.rs) ｜ 修复版：[`errors/fixed/lint_unused_must_use.rs`](../errors/fixed/lint_unused_must_use.rs)

### unused_must_use 调用了 async 函数却没有 .await

**一句话**：Future 是惰性的，不 await 就不会运行。 **常见触发**：`async fn b() { a(); }`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: unused implementer of `Future` that must be used
  --> errors/lint_unused_must_use_future.rs:16:5
   |
16 |     a();
   |     ^^^
   |
   = note: futures do nothing unless you `.await` or poll them
   = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
```

**编译器在说什么**："unused implementer of `Future` that must be used"，note: "futures do nothing unless you `.await` or poll them"。

**常见的错误直觉**：JS 里不 await 也会立即开始执行（Promise 是急切的）；Rust 的 Future 是惰性的。

**地道修法**：加 `.await`；要并发就 `join!`/`spawn`。

触发警告的代码：

```rust
pub async fn a() {}

pub async fn b() {
    a();
}

fn main() {}
```

修好之后：

```rust
pub async fn a() {}

pub async fn b() {
    a().await;
}

fn main() {}
```

示例文件：[`errors/lint_unused_must_use_future.rs`](../errors/lint_unused_must_use_future.rs) ｜ 修复版：[`errors/fixed/lint_unused_must_use_future.rs`](../errors/fixed/lint_unused_must_use_future.rs)

### unused_mut 声明了 mut 却没有修改

**一句话**：变量标成了可变，但从未被修改。 **常见触发**：`let mut x = 5;` 之后只读。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: variable does not need to be mutable
  --> errors/lint_unused_mut.rs:14:9
   |
14 |     let mut x = 5;
   |         ----^
   |         |
   |         help: remove this `mut`
   |
   = note: `#[warn(unused_mut)]` (part of `#[warn(unused)]`) on by default
```

**编译器在说什么**："variable does not need to be mutable"，help 建议删除 `mut`。

**常见的错误直觉**：先写 mut，省得以后再改。

**地道修法**：删掉 `mut`。

触发警告的代码：

```rust
pub fn f() -> i32 {
    let mut x = 5;
    x + 1
}

fn main() {}
```

修好之后：

```rust
pub fn f() -> i32 {
    let x = 5;
    x + 1
}

fn main() {}
```

示例文件：[`errors/lint_unused_mut.rs`](../errors/lint_unused_mut.rs) ｜ 修复版：[`errors/fixed/lint_unused_mut.rs`](../errors/fixed/lint_unused_mut.rs)

### unused_parens 多余的括号

**一句话**：`if (cond)` 的括号在 Rust 里是多余的。 **常见触发**：`if (x > 1) { }`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: unnecessary parentheses around `if` condition
  --> errors/lint_unused_parens.rs:14:8
   |
14 |     if (x > 1) { 1 } else { 0 }
   |        ^     ^
   |
   = note: `#[warn(unused_parens)]` (part of `#[warn(unused)]`) on by default
help: remove these parentheses
   |
14 -     if (x > 1) { 1 } else { 0 }
14 +     if x > 1 { 1 } else { 0 }
   |
```

**编译器在说什么**："unnecessary parentheses around `if` condition"。

**常见的错误直觉**：来自 C/Java。

**地道修法**：去掉括号。

触发警告的代码：

```rust
pub fn f(x: i32) -> i32 {
    if (x > 1) { 1 } else { 0 }
}

fn main() {}
```

修好之后：

```rust
pub fn f(x: i32) -> i32 {
    if x > 1 { 1 } else { 0 }
}

fn main() {}
```

示例文件：[`errors/lint_unused_parens.rs`](../errors/lint_unused_parens.rs) ｜ 修复版：[`errors/fixed/lint_unused_parens.rs`](../errors/fixed/lint_unused_parens.rs)

### unused_variables 变量从未被使用

**一句话**：声明了变量但没有读取过。 **常见触发**：`let doubled = a * 2; a`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: unused variable: `doubled`
  --> errors/lint_unused_variables.rs:14:9
   |
14 |     let doubled = a * 2;
   |         ^^^^^^^ help: if this is intentional, prefix it with an underscore: `_doubled`
   |
   = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default
```

**编译器在说什么**："unused variable: `doubled`"，help 建议 "if this is intentional, prefix it with an underscore: `_doubled`"。

**常见的错误直觉**：先写着以后再用。

**地道修法**：真的有意忽略就加下划线前缀；单个 `_` 会立即丢弃值，`_name` 会保留到作用域结束（影响 Drop 时机）。

触发警告的代码：

```rust
pub fn f(a: i32) -> i32 {
    let doubled = a * 2;
    a
}

fn main() {}
```

修好之后：

```rust
pub fn f(a: i32) -> i32 {
    let doubled = a * 2;
    doubled
}

fn main() {}
```

示例文件：[`errors/lint_unused_variables.rs`](../errors/lint_unused_variables.rs) ｜ 修复版：[`errors/fixed/lint_unused_variables.rs`](../errors/fixed/lint_unused_variables.rs)

### while_true 用 while true 代替 loop

**一句话**：无限循环请写 `loop`。 **常见触发**：`while true { .. }`。

真实输出（节选，`rustc`/`clippy-driver` 实测）：

```text
warning: denote infinite loops with `loop { ... }`
  --> errors/lint_while_true.rs:15:5
   |
15 |     while true {
   |     ^^^^^^^^^^ help: use `loop`
   |
   = note: `#[warn(while_true)]` on by default
```

**编译器在说什么**："denote infinite loops with `loop { ... }`"。

**常见的错误直觉**：来自 C 的 `while (1)`。

**地道修法**：用 `loop`。

触发警告的代码：

```rust
pub fn f() -> i32 {
    let mut n = 0;
    while true {
        n += 1;
        if n > 3 {
            break;
        }
    }
    n
}

fn main() {}
```

修好之后：

```rust
pub fn f() -> i32 {
    let mut n = 0;
    loop {
        n += 1;
        if n > 3 {
            break;
        }
    }
    n
}

fn main() {}
```

示例文件：[`errors/lint_while_true.rs`](../errors/lint_while_true.rs) ｜ 修复版：[`errors/fixed/lint_while_true.rs`](../errors/fixed/lint_while_true.rs)

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
| --- | --- | --- |
| 看懂一条报错 | 主 span `^`、次要 span `-`、`help`、`note` | [一条诊断的解剖](#一条诊断的解剖) |
| 查某个错误码的官方解释 | `rustc --explain E0382` | [`rustc --explain` 与错误码索引](#rustc---explain-与错误码索引) |
| 一次只修一个错误 | 从上往下，改一个编一次 | [修错的顺序](#修错的顺序从上往下改一个编一次) |
| 决定要不要照抄 `help` | 机械的（`mut`、分号、`move`）可以抄，`clone` 要先想 | [该不该相信 help](#该不该相信-help) |
| 值被移走后还想用 | 借用 `&`、`clone`、重新设计所有权 | [E0382 值被移动后再使用](#e0382-值被移动后再使用) |
| 遍历时修改集合 | 先收集再改、`retain` | [E0502 遍历时修改同一个集合](#e0502-遍历时修改同一个集合) |
| 返回引用 | 加生命周期，或返回拥有所有权的值 | [E0106 返回引用却没有说明借自哪个参数](#e0106-返回引用却没有说明借自哪个参数) |
| 线程里用局部变量 | `move` + `Arc` / `thread::scope` | [E0373 闭包可能比它借用的变量活得更久](#e0373-闭包可能比它借用的变量活得更久) |
| 给外部类型实现外部 trait | newtype / 扩展 trait | [E0117 孤儿规则](#e0117-孤儿规则不能给外部类型实现外部-trait) |
| 在 `match` 里兜底 | `_ =>`（会让以后新增的变体悄悄通过） | [E0004 match 没有覆盖所有变体](#e0004-match-没有覆盖所有变体) |
| 想了解 clippy 在说什么 | `cargo clippy`，链接到 clippy lint 列表 | [lint 与 clippy 警告](#分类lint-与-clippy-警告) |

## 常见编译错误

本章本身就是错误字典。下面是日常里**最高频**的 35 条，各自的完整展品见上面的分类章节。

| 错误码 | 最小触发 | 修法 | 展品 |
| --- | --- | --- | --- |
| `E0004` | 4 个变体只写了 3 个分支 | 补分支，或加 `_ => ..` 兜底 | [match 没有覆盖所有变体](#e0004-match-没有覆盖所有变体) |
| `E0046` | `impl Shape for Sq` 只写了 `area`，漏了 `name` | 补上缺的方法（或在 trait 里给默认实现） | [impl 漏掉了 trait 的必需方法](#e0046-impl-漏掉了-trait-的必需方法) |
| `E0106` | `fn longest(a: &str, b: &str) -> &str` | 加生命周期参数 `<'a>` 并标在参数和返回值上 | [返回引用却没有说明借自哪个参数](#e0106-返回引用却没有说明借自哪个参数) |
| `E0117` | `impl Display for Vec<i32>` | 用 newtype 包一层 | [孤儿规则：不能给外部类型实现外部 trait](#e0117-孤儿规则不能给外部类型实现外部-trait) |
| `E0277` | `println!("{}", p)` | 实现 `fmt::Display`，或改用 `{:?}` 并 `#[derive(Debug)]` | [结构体没有实现 Display 就用 {} 打印](#e0277-结构体没有实现-display-就用--打印) |
| `E0277` | `fn at(v: &[i32], i: i32) -> i32 { v[i] }` | 参数直接用 `usize`，或 `i as usize` | [用 i32 做下标](#e0277-用-i32-做下标) |
| `E0277` | `fn show<T>(x: T) { println!("{x}"); }` | `T: std::fmt::Display` | [泛型函数缺少 trait 约束](#e0277-泛型函数缺少-trait-约束) |
| `E0277` | 在 `fn main()` 或 `fn demo()` 里 `let n: i32 = s.parse()?;` | 把函数返回类型改成 `Result<(), E>`，或改用 `match`/`unwrap` | [在返回 () 的函数里使用 ?](#e0277-在返回--的函数里使用-) |
| `E0277` | `let rc = Rc::new(1); thread::spawn(move \|\| println!("{rc}"));` | 把 `Rc` 换成 `Arc` | [Rc 不能跨线程发送](#e0277-rc-不能跨线程发送) |
| `E0277` | `s[0]` | `s.chars().nth(0)`、`s.as_bytes()[0]` 或切片 `&s[0..1]` | [用整数下标取字符串里的字符](#e0277-用整数下标取字符串里的字符) |
| `E0282` | `let v = Vec::new();` 之后没有任何线索 | 标注类型 `Vec<i32>`，或 `Vec::<i32>::new()` | [编译器无法推断类型](#e0282-编译器无法推断类型) |
| `E0283` | `let v = (0..3).collect();` | `let v: Vec<_> = ...` 或 `collect::<Vec<_>>()` | [collect 不知道要收集成什么](#e0283-collect-不知道要收集成什么) |
| `E0308` | `if c { 1 } else { "no" }` | 统一类型，或用 enum/Option 表达"两种可能" | [if / else 两个分支类型不一致](#e0308-if--else-两个分支类型不一致) |
| `E0308` | `fn add(a: i32, b: i32) -> i32 { a + b; }` | 去掉最后一个表达式后面的分号 | [末尾多了一个分号，函数返回了 ()](#e0308-末尾多了一个分号函数返回了-) |
| `E0308` | `greet("bob")`，而参数是 `String` | `.to_string()` / `String::from` / `.into()`，或把参数改成 `&str` | [需要 String 却给了 &str](#e0308-需要-string-却给了-str) |
| `E0373` | `thread::spawn(\|\| println!("{v:?}"))`，v 是局部变量 | 闭包前加 `move` | [闭包可能比它借用的变量活得更久](#e0373-闭包可能比它借用的变量活得更久) |
| `E0382` | `let t = s;` 之后继续用 `s` | `.clone()`，或改成借用 `&s` | [值被移动后再使用](#e0382-值被移动后再使用) |
| `E0384` | `let x = 1; x = 2;` | 声明时加 `mut`，或用 shadowing（再写一次 `let`） | [给不可变变量重复赋值](#e0384-给不可变变量重复赋值) |
| `E0425` | `cout + 1`，其实想写 `count` | 修正拼写/作用域 | [找不到这个变量或函数](#e0425-找不到这个变量或函数) |
| `E0432` | `use std::collections::HashMapp;` | 纠正路径/拼写 | [use 的路径不存在](#e0432-use-的路径不存在) |
| `E0433` | 没写 `use std::collections::HashMap` 就 `HashMap::new()` | 补上 use，或写全路径 | [路径的第一段无法解析](#e0433-路径的第一段无法解析) |
| `E0499` | `let r1 = &mut s; let r2 = &mut s;` 且 r1 之后还要用 | 缩短借用范围，让 r1 用完再借 r2 | [同时存在两个可变借用](#e0499-同时存在两个可变借用) |
| `E0502` | `let first = &v[0]; v.push(4); use(first)` | 先拷贝出值，或让引用在 push 之前用完 | [持有引用时修改了集合](#e0502-持有引用时修改了集合) |
| `E0502` | `for x in &v { v.push(..) }` | 先收集要改的内容，循环后统一修改；或 `retain`/`drain` | [遍历时修改同一个集合](#e0502-遍历时修改同一个集合) |
| `E0507` | `fn name(&self) -> String { self.name }` | 返回 `&str`，或 `.clone()` | [不能从引用里把值搬出来](#e0507-不能从引用里把值搬出来) |
| `E0515` | `fn f(s: &str) -> &str { let owned = s.to_uppercase(); &owned[..1] }` | 返回拥有所有权的值（`String`） | [返回了指向局部变量的引用](#e0515-返回了指向局部变量的引用) |
| `E0596` | `let v = Vec::new(); v.push(1);` | 声明处加 `mut` | [对不可变变量调用了需要 &mut 的方法](#e0596-对不可变变量调用了需要-mut-的方法) |
| `E0597` | `let r; { let x = 5; r = &x; } println!("{r}");` | 把被借用的变量声明放到外层 | [被借用的值在内层作用域里就销毁了](#e0597-被借用的值在内层作用域里就销毁了) |
| `E0599` | 对 `Vec<u8>` 调 `write_all`，却没有 `use std::io::Write` | `use std::io::Write;` | [方法来自一个没有引入作用域的 trait](#e0599-方法来自一个没有引入作用域的-trait) |
| `E0603` | `m::secret()`，而 secret 没有 pub | 在定义处加 `pub`（或 `pub(crate)`） | [访问了私有的函数/类型](#e0603-访问了私有的函数类型) |
| `E0728` | `fn run() -> i32 { fetch().await }` | 把外层函数也改成 `async fn` | [在非 async 函数里使用 .await](#e0728-在非-async-函数里使用-await) |
| `E0746` | `fn make() -> dyn Animal` | `Box<dyn Animal>` 或 `impl Animal` | [函数不能直接返回 dyn Trait](#e0746-函数不能直接返回-dyn-trait) |
| `clippy::needless_range_loop` | `for i in 0..v.len() { s += v[i]; }` | `for x in v` / `v.iter()` | [用下标遍历，其实直接遍历元素即可](#clippyneedless_range_loop-用下标遍历其实直接遍历元素即可) |
| `clippy::ptr_arg` | `fn len(v: &Vec<i32>)` | `&[i32]`、`&str`、`&Path` | [参数用了 &Vec<T> / &String](#clippyptr_arg-参数用了-vect--string) |
| `unused_must_use` | `"5".parse::<i32>();` | `?`、`unwrap`、`match`，或有意忽略时写 `let _ = ..` | [忽略了必须处理的返回值（Result）](#unused_must_use-忽略了必须处理的返回值result) |

## 动手实验

1. 跑一遍全部自检：`bash tools/check_errors.sh`。看表格里每一行的 `BROKEN` 和 `FIXED` 列是不是都是 `ok`。
2. 随便挑一个展品，比如 `errors/e0382_use_after_move.rs`：先 `rustc --edition 2024 --crate-type lib --out-dir /tmp errors/e0382_use_after_move.rs` 看真实报错，再 `diff -u errors/e0382_use_after_move.rs errors/fixed/e0382_use_after_move.rs` 看改了什么。
3. 把任意一个修复版 `errors/fixed/*.rs` 改坏（比如删掉 `mut`），自己预测会得到哪个错误码，再编译验证。
4. 在 `errors/e0502_push_while_borrowed.rs` 里把 `first` 的类型换成 `String`（`vec!["a".to_string()]`），看看修法"拷贝出值"还能不能用，需要换成哪一档办法（决策树第 3 档）。
5. 自己写一个会触发 E0505 的程序，再用 `rustc --explain E0505` 对照官方示例。
6. 运行 `bash tools/check_errors.sh clippy`，再试着对一个你自己的小程序运行 `cargo clippy`，挑一条警告对照 [Clippy lint 列表](https://rust-lang.github.io/rust-clippy/master/index.html) 读它的说明。

## 自测题

**1. 为什么 `let t = s;` 之后不能再用 `s`（`s` 是 `String`），而 `let b = a;`（`a` 是 `i32`）之后可以？**

<details>
<summary>答案</summary>

`String` 拥有堆内存，赋值是"移动"（所有权转移），旧变量作废（E0382）。`i32` 实现了 `Copy`，赋值是按位拷贝，两个变量各有一份。
</details>

**2. `for x in v { .. }` 之后再用 `v` 会报什么错？怎么改？**

<details>
<summary>答案</summary>

E0382。`for x in v` 会调用 `v.into_iter()` 把 `v` 按值消耗掉。改成 `for x in &v`（只读）或 `for x in &mut v`（修改元素）。
</details>

**3. E0499 和 E0502 有什么区别？**

<details>
<summary>答案</summary>

E0499：同时存在两个 `&mut`。E0502：已经有不可变借用 `&`，又来了可变借用 `&mut`（或反过来）。两者都违反"要么多个读，要么一个写"。
</details>

**4. 一次编译出了五个错误，应该先修哪个？为什么？**

<details>
<summary>答案</summary>

先修最上面的第一个，然后重新编译。同一个原因可能产生多条报错（缺一个 `use` 就同时有 E0425 和 E0433）；同一个函数里的类型错误/名字错误还会让这个函数的借用检查根本不运行，修掉后才会出现新的借用错误。
</details>

**5. `thread::spawn(|| println!("{v:?}"))` 报 E0373，加了 `move` 之后为什么就好了？如果 `v` 是函数参数 `&[i32]`，加 `move` 为什么还不行？**

<details>
<summary>答案</summary>

没有 `move` 时闭包借用 `v`，而线程可能比当前函数活得更久。`move` 让闭包拥有 `v`。如果 `v` 本身就是一个引用参数，move 进去的仍然是引用，它的生命周期不是 `'static`，会得到 E0521；要先 `to_vec()`/`clone()` 出自己的数据，或用 `thread::scope`。
</details>

**6. 为什么 `impl std::fmt::Display for Vec<i32>` 被拒绝？有哪些办法？**

<details>
<summary>答案</summary>

孤儿规则（E0117）：trait 和类型至少有一个要定义在当前 crate。办法：newtype（`struct Wrapper(Vec<i32>)`）并为它实现 Display；或者定义自己的 trait 再为 `Vec<i32>` 实现。
</details>

**7. `Rc<RefCell<T>>` 能让多线程共享并修改数据吗？应该换成什么？**

<details>
<summary>答案</summary>

不能。`Rc` 不是 `Send`（E0277），`RefCell` 不是 `Sync`（E0277）。多线程用 `Arc<Mutex<T>>`（或 `Arc<RwLock<T>>`、`Atomic*`）。
</details>

**8. 为什么 `let a = [1, 2, 3]; a[5]` 在 `cargo check` 下没报错，在 `cargo build` 下报错？**

<details>
<summary>答案</summary>

`unconditional_panic` 是 deny 级 lint，在代码生成前后的 MIR 阶段才触发；`cargo check` 只生成元数据，所以看不到。（本章实测。）所以提交前要跑一遍 `cargo build` 或 `cargo clippy`，不要只依赖 `cargo check`。
</details>

**9. `let a = &mut v[0]; let b = &mut v[1];` 为什么报 E0499？怎么改？**

<details>
<summary>答案</summary>

`v[0]` 展开成 `IndexMut::index_mut(&mut v, 0)`，借用的是整个 `v`，借用检查器不知道下标的具体值。用 `split_at_mut` 拆成两段不相交的切片，或者交换用 `v.swap(0, 1)`。
</details>

**10. `T: 'static` 是不是说 `T` 必须是 `static` 变量？**

<details>
<summary>答案</summary>

不是。它的意思是"T 里不含任何非 `'static` 的引用"。`String`、`i32`、`Vec<u8>` 都满足；`&'a str`（`'a` 不是 `'static`）不满足。
</details>

## 关键词索引

按字母顺序；错误码、lint 名和没有错误码的 `msg_*` 展品文件名也在里面。

- `--explain` → [见此节](#rustc---explain-与错误码索引)
- `?` 运算符 → [见此节](#e0277-在返回--的函数里使用-)
- `Arc` → [见此节](#e0277-rc-不能跨线程发送)
- `Box::pin` → [见此节](#e0733-async-函数递归需要装箱)
- `cargo check` → [见此节](#cargo-check-循环)
- `cargo clippy` → [见此节](#cargo-check-循环)
- `Cell / RefCell` → [见此节](#借用检查器生存指南)
- `clippy::clone_on_copy` → [见此节](#clippyclone_on_copy-对-copy-类型调用-clone)
- `clippy::comparison_to_empty` → [见此节](#clippycomparison_to_empty-与空字符串比较)
- `clippy::len_zero` → [见此节](#clippylen_zero-用-len--0-判断空)
- `clippy::let_and_return` → [见此节](#clippylet_and_return-先-let-再立刻返回)
- `clippy::manual_map` → [见此节](#clippymanual_map-手写了-optionmap)
- `clippy::manual_range_contains` → [见此节](#clippymanual_range_contains-手写区间判断)
- `clippy::map_clone` → [见此节](#clippymap_clone-用-map-手写了-cloned)
- `clippy::needless_bool` → [见此节](#clippyneedless_bool-if-条件返回-truefalse)
- `clippy::needless_borrow` → [见此节](#clippyneedless_borrow-多余的借用)
- `clippy::needless_lifetimes` → [见此节](#clippyneedless_lifetimes-可以省略的生命周期标注)
- `clippy::needless_range_loop` → [见此节](#clippyneedless_range_loop-用下标遍历其实直接遍历元素即可)
- `clippy::needless_return` → [见此节](#clippyneedless_return-函数末尾多余的-return)
- `clippy::new_without_default` → [见此节](#clippynew_without_default-有无参-new-却没有-default)
- `clippy::ptr_arg` → [见此节](#clippyptr_arg-参数用了-vect--string)
- `clippy::redundant_clone` → [见此节](#clippyredundant_clone-多余的-clone)
- `clippy::redundant_closure` → [见此节](#clippyredundant_closure-多余的闭包)
- `clippy::redundant_field_names` → [见此节](#clippyredundant_field_names-字段名与变量名相同却写了两遍)
- `clippy::single_match` → [见此节](#clippysingle_match-只关心一个分支的-match)
- `clippy::unwrap_or_default` → [见此节](#clippyunwrap_or_default-用-unwrap_or_elsetnew-代替-unwrap_or_default)
- `clippy::useless_vec` → [见此节](#clippyuseless_vec-用-vec-创建了其实可以是数组的东西)
- `Copy（derive）` → [见此节](#e0204-含非-copy-字段的类型不能-derive-copy)
- `dead_code` → [见此节](#dead_code-函数字段从未被使用)
- `Default（derive）` → [见此节](#e0063-构造结构体时漏了字段)
- `Display / Debug` → [见此节](#e0277-结构体没有实现-display-就用--打印)
- `Drop` → [见此节](#e0040-手动调用了-drop-方法)
- `dropping_copy_types` → [见此节](#dropping_copy_types-对-copy-类型调用-drop)
- `E0004` → [见此节](#e0004-match-没有覆盖所有变体)
- `E0004` → [见此节](#e0004-对整数-match-却没有兜底)
- `E0005` → [见此节](#e0005-let-里用了可能匹配失败的模式)
- `E0015` → [见此节](#e0015-在常量里调用了非-const-函数)
- `E0023` → [见此节](#e0023-元组变体的模式字段数量不对)
- `E0026` → [见此节](#e0026-模式里引用了不存在的字段)
- `E0027` → [见此节](#e0027-结构体模式没有写全字段)
- `E0038` → [见此节](#e0038-trait-不能做成-trait-objectdyn-不兼容)
- `E0040` → [见此节](#e0040-手动调用了-drop-方法)
- `E0046` → [见此节](#e0046-impl-漏掉了-trait-的必需方法)
- `E0053` → [见此节](#e0053-impl-里方法签名和-trait-声明不一致)
- `E0061` → [见此节](#e0061-函数调用的参数个数不对)
- `E0063` → [见此节](#e0063-构造结构体时漏了字段)
- `E0080` → [见此节](#e0080-常量求值失败)
- `E0106` → [见此节](#e0106-返回引用却没有说明借自哪个参数)
- `E0106` → [见此节](#e0106-结构体里的引用字段没有生命周期)
- `E0107` → [见此节](#e0107-泛型参数个数不对)
- `E0116` → [见此节](#e0116-不能给外部类型写固有-impl)
- `E0117` → [见此节](#e0117-孤儿规则不能给外部类型实现外部-trait)
- `E0119` → [见此节](#e0119-两个-impl-重叠)
- `E0133` → [见此节](#e0133-在安全代码里调用-unsafe-函数)
- `E0133` → [见此节](#e0133-解引用裸指针)
- `E0133` → [见此节](#e0133-访问-static-mut)
- `E0170` → [见此节](#e0170-模式里的名字和枚举变体同名却被当成了变量绑定)
- `E0191` → [见此节](#e0191-dyn-trait-缺少关联类型)
- `E0199` → [见此节](#e0199-对安全-trait-写了-unsafe-impl)
- `E0200` → [见此节](#e0200-unsafe-trait-必须用-unsafe-impl-实现)
- `E0201` → [见此节](#e0201-trait-impl-里重复定义了同一个方法)
- `E0204` → [见此节](#e0204-含非-copy-字段的类型不能-derive-copy)
- `E0207` → [见此节](#e0207-impl-的泛型参数没有被用到)
- `E0225` → [见此节](#e0225-dyn-里不能同时放两个普通-trait)
- `E0252` → [见此节](#e0252-两个-use-引入了同一个名字)
- `E0255` → [见此节](#e0255-导入的名字与本地定义冲突)
- `E0261` → [见此节](#e0261-使用了没有声明的生命周期)
- `E0262` → [见此节](#e0262-生命周期参数起了保留名字)
- `E0277` → [见此节](#e0277-在返回--的函数里使用-)
- `E0277` → [见此节](#e0277-在返回-result-的函数里对-option-使用-)
- `E0277` → [见此节](#e0277-用-i32-做下标)
- `E0277` → [见此节](#e0277-用整数下标取字符串里的字符)
- `E0277` → [见此节](#e0277-结构体没有实现-display-就用--打印)
- `E0277` → [见此节](#e0277-没有-derivedebug-就用--打印)
- `E0277` → [见此节](#e0277-把大小未知的类型放在栈上)
- `E0277` → [见此节](#e0277-整数和浮点数不能直接相加)
- `E0277` → [见此节](#e0277-for-循环里放了一个不是迭代器的东西)
- `E0277` → [见此节](#e0277-对-f64-调用-sort)
- `E0277` → [见此节](#e0277-collect-的目标集合与元素类型对不上)
- `E0277` → [见此节](#e0277-泛型函数缺少-trait-约束)
- `E0277` → [见此节](#e0277-derive-的前提每个字段也要实现该-trait)
- `E0277` → [见此节](#e0277-rc-不能跨线程发送)
- `E0277` → [见此节](#e0277-refcell-不能被多线程共享)
- `E0282` → [见此节](#e0282-编译器无法推断类型)
- `E0283` → [见此节](#e0283-collect-不知道要收集成什么)
- `E0284` → [见此节](#e0284-parse-不知道要解析成什么)
- `E0308` → [见此节](#e0308-if--else-两个分支类型不一致)
- `E0308` → [见此节](#e0308-末尾多了一个分号函数返回了-)
- `E0308` → [见此节](#e0308-需要-string-却给了-str)
- `E0308` → [见此节](#e0308-不同整数类型之间不会隐式转换)
- `E0308` → [见此节](#e0308-把-optiont-当成-t-用)
- `E0308` → [见此节](#e0308-泛型函数里返回了具体类型)
- `E0310` → [见此节](#e0310-泛型参数-t-可能活得不够久)
- `E0369` → [见此节](#e0369-自定义类型不能直接用--等运算符)
- `E0369` → [见此节](#e0369-泛型-t-不能直接相加)
- `E0373` → [见此节](#e0373-闭包可能比它借用的变量活得更久)
- `E0381` → [见此节](#e0381-使用了可能未初始化的变量)
- `E0382` → [见此节](#e0382-值被移动后再使用)
- `E0382` → [见此节](#e0382-在循环里把值移走)
- `E0382` → [见此节](#e0382-for-循环吃掉了集合)
- `E0382` → [见此节](#e0382-match-把内部的值移走了)
- `E0382` → [见此节](#e0382-移进线程闭包后又在原线程使用)
- `E0384` → [见此节](#e0384-给不可变变量重复赋值)
- `E0392` → [见此节](#e0392-类型参数没有被使用)
- `E0403` → [见此节](#e0403-泛型参数重名)
- `E0404` → [见此节](#e0404-impl--for-后面的名字不是-trait)
- `E0405` → [见此节](#e0405-找不到这个-trait)
- `E0407` → [见此节](#e0407-impl-里写了-trait-里没有的方法)
- `E0408` → [见此节](#e0408--连接的模式里绑定的变量不一致)
- `E0416` → [见此节](#e0416-同一个模式里同一个名字绑定了两次)
- `E0423` → [见此节](#e0423-把有名字段的结构体当函数或值使用)
- `E0424` → [见此节](#e0424-关联函数里使用了-self)
- `E0425` → [见此节](#e0425-找不到这个类型名)
- `E0425` → [见此节](#e0425-找不到这个变量或函数)
- `E0425` → [见此节](#e0425-内联格式参数引用了不存在的变量)
- `E0426` → [见此节](#e0426-breakcontinue-的标签不存在)
- `E0428` → [见此节](#e0428-同一个作用域里重复定义同名项)
- `E0432` → [见此节](#e0432-use-的路径不存在)
- `E0433` → [见此节](#e0433-路径的第一段无法解析)
- `E0434` → [见此节](#e0434-内部-fn-不能捕获外层变量)
- `E0435` → [见此节](#e0435-数组长度必须是编译期常量)
- `E0437` → [见此节](#e0437-impl-里多写了关联类型)
- `E0438` → [见此节](#e0438-impl-里多写了关联常量)
- `E0449` → [见此节](#e0449-trait-impl-里的方法不能写-pub)
- `E0451` → [见此节](#e0451-构造结构体时用到了私有字段)
- `E0499` → [见此节](#e0499-同时存在两个可变借用)
- `E0499` → [见此节](#e0499-同时可变借用-vec-的两个元素)
- `E0502` → [见此节](#e0502-持有引用时修改了集合)
- `E0502` → [见此节](#e0502-遍历时修改同一个集合)
- `E0502` → [见此节](#e0502-持有-hashmap-里的引用时又插入)
- `E0502` → [见此节](#e0502-遍历-self-的字段时调用-mut-self-方法)
- `E0505` → [见此节](#e0505-借用还活着时移走了值)
- `E0506` → [见此节](#e0506-给正被借用的变量赋值)
- `E0507` → [见此节](#e0507-不能从引用里把值搬出来)
- `E0507` → [见此节](#e0507-不能从-vec-下标里搬走元素)
- `E0509` → [见此节](#e0509-不能从实现了-drop-的值里搬出字段)
- `E0515` → [见此节](#e0515-返回了指向局部变量的引用)
- `E0521` → [见此节](#e0521-借来的数据逃出了函数)
- `E0525` → [见此节](#e0525-闭包只能调用一次却被要求可以多次调用)
- `E0583` → [见此节](#e0583-mod-声明找不到对应文件)
- `E0586` → [见此节](#e0586-闭区间--缺少右端点)
- `E0592` → [见此节](#e0592-固有方法重复定义)
- `E0593` → [见此节](#e0593-闭包参数个数与调用方期望的不一致)
- `E0594` → [见此节](#e0594-通过--引用给字段赋值)
- `E0594` → [见此节](#e0594-闭包里修改了没有-mut-的变量)
- `E0594` → [见此节](#e0594-不能通过-arc-修改内部数据)
- `E0596` → [见此节](#e0596-对不可变变量调用了需要-mut-的方法)
- `E0596` → [见此节](#e0596-通过--引用参数修改数据)
- `E0596` → [见此节](#e0596-在-self-方法里修改字段)
- `E0597` → [见此节](#e0597-被借用的值在内层作用域里就销毁了)
- `E0599` → [见此节](#e0599-类型上没有这个方法)
- `E0599` → [见此节](#e0599-方法来自一个没有引入作用域的-trait)
- `E0599` → [见此节](#e0599-枚举里没有这个变体)
- `E0599` → [见此节](#e0599-方法存在但泛型参数不满足它的约束)
- `E0599` → [见此节](#e0599-泛型-t-上没有这个方法)
- `E0603` → [见此节](#e0603-访问了私有的函数类型)
- `E0604` → [见此节](#e0604-只有-u8-可以用-as-转成-char)
- `E0605` → [见此节](#e0605-非法的-as-转换)
- `E0609` → [见此节](#e0609-结构体没有这个字段)
- `E0614` → [见此节](#e0614-对不是指针的值解引用)
- `E0616` → [见此节](#e0616-读取了私有字段)
- `E0618` → [见此节](#e0618-把不是函数的东西当函数调用)
- `E0621` → [见此节](#e0621-参数需要显式生命周期)
- `E0624` → [见此节](#e0624-调用了私有方法)
- `E0658` → [见此节](#e0658-使用了尚未稳定的特性)
- `E0689` → [见此节](#e0689-对类型未定的数字字面量调用方法)
- `E0716` → [见此节](#e0716-临时值在语句结束时就被丢弃了)
- `E0728` → [见此节](#e0728-在非-async-函数里使用-await)
- `E0733` → [见此节](#e0733-async-函数递归需要装箱)
- `E0746` → [见此节](#e0746-函数不能直接返回-dyn-trait)
- `E0782` → [见此节](#e0782-trait-当类型用时必须写-dyn)
- `entry API` → [见此节](#借用检查器生存指南)
- `FnOnce / FnMut / Fn` → [见此节](#e0525-闭包只能调用一次却被要求可以多次调用)
- `help（诊断里的）` → [见此节](#该不该相信-help)
- `let-else` → [见此节](#e0005-let-里用了可能匹配失败的模式)
- `lint_overflowing_literals` → [见此节](#无错误码-字面量超出类型范围)
- `lint_unconditional_panic` → [见此节](#无错误码-编译期就能确定会越界)
- `mem::take / Option::take` → [见此节](#借用检查器生存指南)
- `mismatched_lifetime_syntaxes` → [见此节](#mismatched_lifetime_syntaxes-生命周期写法前后不一致)
- `move（闭包）` → [见此节](#e0373-闭包可能比它借用的变量活得更久)
- `msg_expected_semicolon` → [见此节](#无错误码-缺少分号)
- `msg_format_missing_arg` → [见此节](#无错误码-格式化字符串的占位符比参数多)
- `msg_format_not_literal` → [见此节](#无错误码-println-的第一个参数必须是字符串字面量)
- `msg_keyword_as_identifier` → [见此节](#无错误码-把关键字当变量名)
- `msg_lifetime_may_not_live_long_enough` → [见此节](#无错误码-lifetime-may-not-live-long-enough)
- `msg_macro_no_rules_matched` → [见此节](#无错误码-宏调用与所有规则都不匹配)
- `msg_macro_not_found` → [见此节](#无错误码-找不到这个宏)
- `msg_static_mut_refs` → [见此节](#无错误码-2024-版对-static-mut-创建引用是硬错误)
- `msg_unclosed_delimiter` → [见此节](#无错误码-括号没有闭合)
- `msg_unsafe_attribute` → [见此节](#无错误码-2024-版-no_mangle-属性必须写成-unsafe)
- `msg_unsafe_extern_block` → [见此节](#无错误码-2024-版-extern-块必须写-unsafe)
- `Mutex` → [见此节](#e0277-refcell-不能被多线程共享)
- `newtype` → [见此节](#e0117-孤儿规则不能给外部类型实现外部-trait)
- `NLL（借用在最后一次使用处结束）` → [见此节](#借用检查器生存指南)
- `non_camel_case_types` → [见此节](#non_camel_case_types-类型名不是-uppercamelcase)
- `non_snake_case` → [见此节](#non_snake_case-函数变量名不是-snake_case)
- `PhantomData` → [见此节](#e0392-类型参数没有被使用)
- `primary span / 主位置` → [见此节](#一条诊断的解剖)
- `Rc` → [见此节](#e0277-rc-不能跨线程发送)
- `retain` → [见此节](#e0502-遍历时修改同一个集合)
- `Send / Sync` → [见此节](#e0277-rc-不能跨线程发送)
- `split_at_mut` → [见此节](#e0499-同时可变借用-vec-的两个元素)
- `thread::scope` → [见此节](#借用检查器生存指南)
- `turbofish ::<>` → [见此节](#e0283-collect-不知道要收集成什么)
- `unreachable_code` → [见此节](#unreachable_code-永远执行不到的代码)
- `unsafe impl` → [见此节](#e0200-unsafe-trait-必须用-unsafe-impl-实现)
- `unsafe_op_in_unsafe_fn` → [见此节](#unsafe_op_in_unsafe_fn-unsafe-fn-的函数体不再自动是-unsafe-块)
- `unused_assignments` → [见此节](#unused_assignments-赋的值从未被读取)
- `unused_imports` → [见此节](#unused_imports-导入了但没有使用)
- `unused_must_use` → [见此节](#unused_must_use-忽略了必须处理的返回值result)
- `unused_must_use` → [见此节](#unused_must_use-调用了-async-函数却没有-await)
- `unused_mut` → [见此节](#unused_mut-声明了-mut-却没有修改)
- `unused_parens` → [见此节](#unused_parens-多余的括号)
- `unused_variables` → [见此节](#unused_variables-变量从未被使用)
- `use ... as（别名）` → [见此节](#e0252-两个-use-引入了同一个名字)
- `where Self: Sized（dyn 兼容）` → [见此节](#e0038-trait-不能做成-trait-objectdyn-不兼容)
- `while_true` → [见此节](#while_true-用-while-true-代替-loop)

## 扩展阅读

官方：

- [Rust 错误码索引](https://doc.rust-lang.org/error_codes/error-index.html)：每个错误码的长解释和示例，与 `rustc --explain` 内容相同
- [The Book：理解所有权](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)
- [The Book：泛型、trait 与生命周期](https://doc.rust-lang.org/book/ch10-00-generics.html)
- [rustc 手册：lint 列表](https://doc.rust-lang.org/rustc/lints/listing/index.html)
- [Edition Guide：Rust 2024](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)：`unsafe extern`、`unsafe(no_mangle)`、`static_mut_refs`、`unsafe_op_in_unsafe_fn` 的来历
- [Clippy lint 列表](https://rust-lang.github.io/rust-clippy/master/index.html)

社区：

- [Common Rust Lifetime Misconceptions](https://github.com/pretzelhammer/rust-blog/blob/master/posts/common-rust-lifetime-misconceptions.md)（pretzelhammer）：把生命周期的常见误解逐条拆开
- [Learn Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/)：用链表一路踩遍所有权与借用的坑
- [Rustlings](https://github.com/rust-lang/rustlings)：给你一堆会报错的小程序，让你自己修（和本章的思路相反，可以互补）
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
