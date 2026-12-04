# x02 · 标准库导览：按任务查模块（Std Tour）

> 对应官方：[std 文档](https://doc.rust-lang.org/std/) ｜ [prelude 模块](https://doc.rust-lang.org/std/prelude/index.html)
>
> 配套演示（每组末尾列出对应的 bin）：`cargo run -p lab --bin s01_fmt_traits` 到 `s24_error_ffi_panic`
>
> 难度：入门到进阶　阅读方式：当字典查，先找任务，再找模块

这一章回答一个问题：**我要做某件事，标准库里哪个模块负责？**

版本说明：本机是 `rustc 1.97.1`。本章所有 Rust 代码块都用 `rustdoc --edition 2024 --test` 验证能编译。标注 `(1.xx+)` 的 API 表示它的稳定化版本。`compile_fail` 块是故意写错的例子，后面附的是 rustc 的真实输出。

## 本章你会学到

- 按"要做什么"找模块：查找、转换、排序、去重、拼接、格式化、读写文件、时间、并发、内存
- 36 个常用模块（`Option` 到 `error`）的签名表、一句话用途和短示例
- 2021 与 2024 两个 edition 的 prelude（预导入）差别，以及它怎么影响你的代码
- 每组里最容易踩的坑：2024 下 `env::set_var` 变成 `unsafe`，`Display` 里 `write!` 会忽略外层宽度，`SystemTime` 可能倒退

## 怎么读这一章

- 十组任务，每组内按模块排列。每个模块固定三块：**签名表**、**用途**、**示例**。
- 签名为了紧凑省略了 `pub`、生命周期和部分 `where` 子句。要精确的约束，去看官方文档。
- 示例不依赖外部文件，是完整可编译的代码块。它们只演示 API 的最小用法，不是完整程序。

---

## 0. 预导入（Prelude）

编译器会在每个模块开头自动引入一组名字，所以写 `Vec::new()`、`Some(1)` 时不需要 `use`。这组名字叫 **prelude（预导入）**。它由 edition 决定：2021 与 2024 的内容基本相同，2024 多出 `Future` 和 `IntoFuture`。

| 类别 | 名字 | 2021 | 2024 |
|---|---|:---:|:---:|
| 值与错误 | `Option`、`Some`、`None`、`Result`、`Ok`、`Err` | ✓ | ✓ |
| 容器与字符串 | `Box`、`Vec`、`String`、`ToString`、`ToOwned` | ✓ | ✓ |
| 标记 trait | `Copy`、`Send`、`Sized`、`Sync`、`Unpin` | ✓ | ✓ |
| 比较与默认值 | `Clone`、`Default`、`Eq`、`PartialEq`、`Ord`、`PartialOrd` | ✓ | ✓ |
| 调用与析构 | `Fn`、`FnMut`、`FnOnce`、`Drop`、`AsyncFn`、`AsyncFnMut`、`AsyncFnOnce` | ✓ | ✓ |
| 转换 | `From`、`Into`、`AsRef`、`AsMut` | ✓ | ✓ |
| 迭代 | `Iterator`、`IntoIterator`、`Extend`、`DoubleEndedIterator`、`ExactSizeIterator` | ✓ | ✓ |
| 函数 | `drop`、`size_of`、`size_of_val`、`align_of`、`align_of_val` | ✓ | ✓ |
| 2021 起新增 | `TryFrom`、`TryInto`、`FromIterator` | ✓ | ✓ |
| 2024 新增 | `Future`、`IntoFuture` | ✗ | ✓ |

派生宏（`#[derive(Debug, Hash, ...)]`）和常用宏（`println!`、`format!`、`vec!`、`write!`、`assert_eq!`、`matches!`、`dbg!`、`todo!` 等）也在 prelude 中。

> 💡 小知识：prelude 里只放最常用的名字。`HashMap`、`Rc`、`Path` 这类都要自己 `use`。判断一个名字在不在 prelude，最快的办法是写代码看编译器报不报 `cannot find`。

```rust
// 2024 下，下面这些都不需要 use
let v: Vec<i32> = Vec::new();
let small = u8::try_from(3i32); // TryFrom：2021 起在 prelude 中
assert!(small.is_ok() && v.is_empty());

fn needs_future<F: Future>(_f: F) {} // Future：只有 2024 在 prelude 中
needs_future(async {});
```

同一个 `Future` 约束在 2021 下会失败。`edition2021` 标注让 rustdoc 用 2021 编译这个块：

```rust,compile_fail,edition2021,E0405
fn assert_future<F: Future>(_f: F) {}
```

```text
error[E0405]: cannot find trait `Future` in this scope
 --> fut.rs:1:21
  |
1 | fn assert_future<F: Future>(_f: F) {}
  |                     ^^^^^^ not found in this scope
  |
help: consider importing this trait
  |
1 + use std::future::Future;
  |

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0405`.
```

> ⚠️ 坑：2021 下写 `F: Future` 不加 `use`，会报 `E0405`。在 2021 代码里加上 `use std::future::Future;` 后，两个 edition 都能编译。

> ⚠️ 坑：`env::set_var` 与 `env::remove_var` 在 2024 中是 `unsafe fn`，因为多线程下修改环境变量不安全。见下面 `env` 一节。

---

## 1. 查找（Lookup）

> 演示：`s02_option_result_methods`、`s03_string_str`、`s05_collections_maps`

### Option（可选值）

用途：表示"可能没有值"。用 `map`、`and_then`、`unwrap_or` 代替层层 `if let`。

| 签名 | 作用 |
|---|---|
| `fn is_some(&self) -> bool` | 有值为 `true`；`is_some_and(f)` 是 1.70+ |
| `fn map<U, F: FnOnce(T) -> U>(self, f: F) -> Option<U>` | 有值则变换 |
| `fn and_then<U, F: FnOnce(T) -> Option<U>>(self, f: F) -> Option<U>` | 有值则调用返回 `Option` 的函数 |
| `fn unwrap_or(self, default: T) -> T` | 没值时用默认值 |
| `fn ok_or<E>(self, err: E) -> Result<T, E>` | 转成 `Result`，没值时用 `err` |
| `fn as_ref(&self) -> Option<&T>` | 借用内部值，不移动 |
| `fn take(&mut self) -> Option<T>` | 取出值，原位置留下 `None` |
| `fn get_or_insert_with<F: FnOnce() -> T>(&mut self, f: F) -> &mut T` | 没值时先写入再返回可变借用 |

```rust
let names = ["ann", "bob"];
let len = names.iter().find(|s| s.starts_with('b')).map(|s| s.len());
assert_eq!(len, Some(3));
let none: Option<&str> = None;
assert_eq!(none.unwrap_or("anon"), "anon");
let mut slot: Option<i32> = None;
*slot.get_or_insert_with(|| 5) += 1;
assert_eq!(slot, Some(6));
```

### Result（可恢复的错误）

用途：表示"成功或失败"。用 `map_err`、`ok`、`?` 把错误一路传下去。

| 签名 | 作用 |
|---|---|
| `fn is_ok(&self) -> bool` | 成功为 `true` |
| `fn map<U, F: FnOnce(T) -> U>(self, op: F) -> Result<U, E>` | 变换成功值 |
| `fn map_err<F, O: FnOnce(E) -> F>(self, op: O) -> Result<T, F>` | 变换错误值 |
| `fn ok(self) -> Option<T>` | 丢弃错误，转成 `Option` |
| `fn unwrap_or_else<F: FnOnce(E) -> T>(self, op: F) -> T` | 失败时由闭包算出替代值 |
| `fn and_then<U, F: FnOnce(T) -> Result<U, E>>(self, op: F) -> Result<U, E>` | 成功则继续下一步 |
| `fn expect(self, msg: &str) -> T` | 失败时 panic，并带上 `msg` |

```rust
let n: Result<i32, String> = "42".parse::<i32>().map_err(|e| e.to_string());
assert_eq!(n, Ok(42));
let bad = "x".parse::<i32>().ok();
assert_eq!(bad, None);
let fallback = "x".parse::<i32>().unwrap_or_else(|_| -1);
assert_eq!(fallback, -1);
```

### str（字符串切片）

用途：在 `&str` 上查找、切分、去前缀。`String` 通过 `Deref` 也能直接调用这些方法。

| 签名 | 作用 |
|---|---|
| `fn find<P: Pattern>(&self, pat: P) -> Option<usize>` | 第一次出现的字节位置 |
| `fn contains<P: Pattern>(&self, pat: P) -> bool` | 是否包含 |
| `fn split_once<P: Pattern>(&self, delim: P) -> Option<(&str, &str)>` | 按第一个分隔符切成两段（1.52+） |
| `fn strip_prefix<P: Pattern>(&self, prefix: P) -> Option<&str>` | 去掉前缀，没有则 `None`（1.45+） |
| `fn char_indices(&self) -> CharIndices<'_>` | 遍历 `(字节位置, 字符)` |
| `fn trim(&self) -> &str` | 去掉两端空白 |

```rust
let line = "key=value=x";
assert_eq!(line.find('='), Some(3));
assert_eq!(line.split_once('='), Some(("key", "value=x")));
assert_eq!(line.strip_prefix("key="), Some("value=x"));
assert_eq!("中文".find('文'), Some(3));
```

> ⚠️ 坑：`find` 返回的是字节位置，不是第几个字符。一个中文字占 3 个字节，所以 `"中文".find('文')` 是 `Some(3)`。要取第 n 个字符，用 `chars().nth(n)`。

### HashMap（哈希表）

用途：按键查值，平均 O(1)。遍历顺序不固定。

| 签名 | 作用 |
|---|---|
| `fn insert(&mut self, k: K, v: V) -> Option<V>` | 插入，返回被覆盖的旧值 |
| `fn get<Q: ?Sized>(&self, k: &Q) -> Option<&V>` | 按键借用取值（`K: Borrow<Q>`） |
| `fn get_mut<Q: ?Sized>(&mut self, k: &Q) -> Option<&mut V>` | 按键取可变借用 |
| `fn contains_key<Q: ?Sized>(&self, k: &Q) -> bool` | 是否有这个键 |
| `fn entry(&mut self, key: K) -> Entry<'_, K, V>` | 查找或插入，配合 `or_insert`、`or_default` |
| `fn remove<Q: ?Sized>(&mut self, k: &Q) -> Option<V>` | 删除并返回值 |

```rust
use std::collections::HashMap;

let mut counts: HashMap<String, u32> = HashMap::new();
for w in "a b a".split_whitespace() {
    *counts.entry(w.to_string()).or_insert(0) += 1;
}
assert_eq!(counts.get("a"), Some(&2));
assert!(!counts.contains_key("z"));
```

> ⚠️ 坑：`HashMap` 每次运行的遍历顺序都可能不同。要稳定输出就用 `BTreeMap`，或者先收集再排序。

### BTreeMap（有序映射）

用途：键有序，能按区间查询。键的比较用 `Ord`，不用 `Hash`。

| 签名 | 作用 |
|---|---|
| `fn insert(&mut self, k: K, v: V) -> Option<V>` | 插入，返回旧值 |
| `fn get<Q: ?Sized>(&self, k: &Q) -> Option<&V>` | 按键取值 |
| `fn range<R: RangeBounds<K>>(&self, range: R) -> Range<'_, K, V>` | 按序遍历键落在区间内的条目 |
| `fn first_key_value(&self) -> Option<(&K, &V)>` | 最小键（1.66+） |
| `fn last_key_value(&self) -> Option<(&K, &V)>` | 最大键（1.66+） |

```rust
use std::collections::BTreeMap;

let mut m = BTreeMap::new();
for (k, v) in [(3, "c"), (1, "a"), (2, "b")] {
    m.insert(k, v);
}
let from_two: Vec<i32> = m.range(2..).map(|(k, _)| *k).collect();
assert_eq!(from_two, vec![2, 3]);
assert_eq!(m.first_key_value(), Some((&1, &"a")));
```

### hash（哈希）

用途：让类型能当 `HashMap` 的键。`DefaultHasher` 可以手动算哈希值。

| 签名 | 作用 |
|---|---|
| `trait Hash { fn hash<H: Hasher>(&self, state: &mut H); }` | 把自身写进 hasher |
| `trait Hasher { fn finish(&self) -> u64; fn write(&mut self, bytes: &[u8]); }` | 累积输入，取出结果 |
| `struct DefaultHasher` | 默认实现，`new()` 的结果固定（1.76+ 在 `std::hash` 中） |

```rust
use std::hash::{DefaultHasher, Hash, Hasher};

fn hash_of<T: Hash>(v: &T) -> u64 {
    let mut s = DefaultHasher::new();
    v.hash(&mut s);
    s.finish()
}
assert_eq!(hash_of(&"rust"), hash_of(&"rust"));
```

> ⚠️ 坑：`DefaultHasher` 的算法不保证在不同 Rust 版本之间稳定。不要把它的结果存进文件或跨版本比较。

---

## 2. 转换（Conversion）

> 演示：`s08_char_and_parse`、`s19_hash_any`、`s22_num_types`

### convert（类型转换 trait）

用途：`From`/`Into` 做不会失败的转换，`TryFrom`/`TryInto` 做可能失败的转换，`AsRef` 做廉价借用。

| 签名 | 作用 |
|---|---|
| `trait From<T> { fn from(value: T) -> Self; }` | 不会失败的转换；实现它会自动得到 `Into` |
| `trait Into<T> { fn into(self) -> T; }` | `From` 的反向，通常只写 `From` |
| `trait TryFrom<T> { type Error; fn try_from(value: T) -> Result<Self, Self::Error>; }` | 可能失败的转换 |
| `trait AsRef<T: ?Sized> { fn as_ref(&self) -> &T; }` | 廉价地借用成另一种类型 |

```rust
let n = u8::try_from(300i32);
assert!(n.is_err());
let ok: u8 = u8::try_from(200i32).unwrap();
assert_eq!(ok, 200);
let s: String = "hi".into();
assert_eq!(s, "hi");
fn len_of<S: AsRef<str>>(s: S) -> usize {
    s.as_ref().len()
}
assert_eq!(len_of("abc") + len_of(String::from("de")), 5);
```

### num（数字类型）

用途：解析字符串、控制溢出行为、做进制和字节序转换。

| 签名 | 作用 |
|---|---|
| `fn from_str_radix(src: &str, radix: u32) -> Result<Self, ParseIntError>` | 按进制解析整数（整数类型的关联函数） |
| `fn checked_add(self, rhs: Self) -> Option<Self>` | 溢出时返回 `None` |
| `fn wrapping_add(self, rhs: Self) -> Self` | 溢出时回绕 |
| `fn saturating_add(self, rhs: Self) -> Self` | 溢出时停在最大值或最小值 |
| `fn to_le_bytes(self) -> [u8; N]` | 转成小端序字节数组 |
| `fn parse<F: FromStr>(&self) -> Result<F, F::Err>`（`str` 的方法） | 按目标类型解析字符串 |
| `struct NonZero<T>` | 保证非零的整数（1.79+） |

```rust
assert_eq!(i32::from_str_radix("ff", 16), Ok(255));
assert_eq!("3.5".parse::<f64>(), Ok(3.5));
assert_eq!(250u8.checked_add(10), None);
assert_eq!(250u8.wrapping_add(10), 4);
assert_eq!(250u8.saturating_add(10), 255);
assert_eq!(0x0102u16.to_le_bytes(), [0x02, 0x01]);
```

> ⚠️ 坑：`parse` 不会自动去掉空白。`" 42".parse::<i32>()` 会失败，先调用 `trim()`。

### char（字符）

用途：处理 Unicode 字符。`char` 是一个 Unicode 标量值，占 4 个字节，和 `u8` 不同。

| 签名 | 作用 |
|---|---|
| `fn to_digit(self, radix: u32) -> Option<u32>` | 数字字符转数值 |
| `fn from_digit(num: u32, radix: u32) -> Option<char>` | 数值转数字字符（关联函数） |
| `fn from_u32(i: u32) -> Option<char>` | 码点转 `char`，非法码点返回 `None` |
| `fn len_utf8(self) -> usize` | UTF-8 编码占几个字节 |
| `fn is_alphabetic(self) -> bool` | 是否为字母（Unicode 规则） |
| `fn to_ascii_uppercase(&self) -> char` | 只转换 ASCII 字母 |

```rust
assert_eq!('7'.to_digit(10), Some(7));
assert_eq!(char::from_digit(11, 16), Some('b'));
assert_eq!(char::from_u32(0x4e2d), Some('中'));
assert_eq!('中'.len_utf8(), 3);
assert_eq!('a'.to_ascii_uppercase(), 'A');
```

### borrow（借用与 Cow）

用途：`Cow` 只读时借用、需要修改时才拥有。`Borrow` 让 `HashMap<String, _>::get` 能直接传 `&str`。

| 签名 | 作用 |
|---|---|
| `trait Borrow<Borrowed: ?Sized> { fn borrow(&self) -> &Borrowed; }` | 把值当作另一类型借用（查找键时用） |
| `trait ToOwned { type Owned; fn to_owned(&self) -> Self::Owned; }` | `&str` 到 `String`，`&[T]` 到 `Vec<T>` |
| `enum Cow<'a, B: ?Sized + ToOwned> { Borrowed(&'a B), Owned(B::Owned) }` | 借用或拥有二选一 |
| `fn to_mut(&mut self) -> &mut B::Owned` | 需要修改时，必要才克隆 |
| `fn into_owned(self) -> B::Owned` | 取得拥有的值 |

```rust
use std::borrow::Cow;

fn normalize(s: &str) -> Cow<'_, str> {
    if s.contains(' ') { Cow::Owned(s.replace(' ', "_")) } else { Cow::Borrowed(s) }
}
assert!(matches!(normalize("a"), Cow::Borrowed(_)));
assert_eq!(normalize("a b"), "a_b");
```

### any（运行时类型信息）

用途：把 `dyn Any` 还原成具体类型。

| 签名 | 作用 |
|---|---|
| `trait Any: 'static { fn type_id(&self) -> TypeId; }` | 所有 `'static` 类型都实现它 |
| `impl dyn Any { fn downcast_ref<T: Any>(&self) -> Option<&T> }` | 类型匹配则借用为 `&T` |
| `fn type_name<T: ?Sized>() -> &'static str` | 类型名，只用于日志和调试 |

```rust
use std::any::Any;

let b: Box<dyn Any> = Box::new(42i32);
assert_eq!(b.downcast_ref::<i32>(), Some(&42));
assert!(b.downcast_ref::<String>().is_none());
```

> ⚠️ 坑：`type_name` 的输出格式不保证稳定，别用它做逻辑判断。

---

## 3. 排序（Sorting）

> 演示：`s16_cmp_ordering`、`s04_vec_slice_array`、`s10_slice_array_methods`、`s06_collections_sets_deque_heap`

### cmp（比较）

用途：定义排序规则。`Ord` 是全序，`PartialOrd` 允许"不可比"（返回 `None`）。

| 签名 | 作用 |
|---|---|
| `trait Ord: Eq + PartialOrd { fn cmp(&self, other: &Self) -> Ordering; }` | 全序比较；排序和 `BTreeMap` 的键都依赖它 |
| `trait PartialOrd<Rhs = Self>: PartialEq<Rhs> { fn partial_cmp(&self, other: &Rhs) -> Option<Ordering>; }` | 不可比时返回 `None` |
| `enum Ordering { Less, Equal, Greater }` | `cmp` 的结果；`then`、`then_with`、`reverse` 可组合 |
| `fn min<T: Ord>(a: T, b: T) -> T` / `fn max<T: Ord>(a: T, b: T) -> T` | 取较小或较大的值 |
| `struct Reverse<T>(pub T)` | 反转比较方向，用于降序或最小堆 |

```rust
use std::cmp::{Ordering, Reverse};

let mut v = vec![3, 1, 2];
v.sort_by_key(|&x| Reverse(x));
assert_eq!(v, [3, 2, 1]);
assert_eq!(1.5f64.partial_cmp(&0.5), Some(Ordering::Greater));
assert_eq!(f64::NAN.partial_cmp(&1.0), None);
assert_eq!(std::cmp::max("a", "b"), "b");
```

> ⚠️ 坑：`f64` 只实现了 `PartialOrd`，因为 `NaN` 与任何数都不可比。要给 `f64` 排序，用 `sort_by(|a, b| a.total_cmp(b))`（1.62+）。直接 `partial_cmp(..).unwrap()` 遇到 `NaN` 会 panic。

### slice（切片）

用途：`[T]`、`Vec<T>` 和数组共用的排序、二分查找方法。

| 签名 | 作用 |
|---|---|
| `fn sort(&mut self) where T: Ord` | 稳定排序，相等元素保持原顺序 |
| `fn sort_unstable(&mut self) where T: Ord` | 不稳定排序，通常更快 |
| `fn sort_by<F: FnMut(&T, &T) -> Ordering>(&mut self, compare: F)` | 按比较闭包排序 |
| `fn sort_by_key<K: Ord, F: FnMut(&T) -> K>(&mut self, f: F)` | 按键排序 |
| `fn binary_search(&self, x: &T) -> Result<usize, usize>` | 二分查找；`Err` 给出插入位置 |
| `fn is_sorted(&self) -> bool where T: PartialOrd` | 是否已经有序（1.82+） |

```rust
let mut words = vec!["pear", "fig", "apple"];
words.sort_by(|a, b| a.len().cmp(&b.len()).then(a.cmp(b)));
assert_eq!(words, ["fig", "pear", "apple"]);

let sorted = [1, 3, 5, 7];
assert_eq!(sorted.binary_search(&5), Ok(2));
assert_eq!(sorted.binary_search(&4), Err(2));
assert!(sorted.is_sorted());
```

> ⚠️ 坑：`binary_search` 要求切片已经按同一规则排好序。对未排序的切片，它不会报错，只会给出没有意义的结果。

### BinaryHeap（二叉堆）

用途：优先队列。每次 `pop` 取出最大值，最小堆用 `Reverse` 包一层。

| 签名 | 作用 |
|---|---|
| `fn push(&mut self, item: T)` | 插入 |
| `fn pop(&mut self) -> Option<T>` | 取出最大值 |
| `fn peek(&self) -> Option<&T>` | 查看最大值，不取出 |
| `fn into_sorted_vec(self) -> Vec<T>` | 消耗堆，返回升序 `Vec` |

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

let mut h = BinaryHeap::new();
for x in [5, 1, 8] {
    h.push(Reverse(x));
}
assert_eq!(h.pop(), Some(Reverse(1)));
assert_eq!(h.peek(), Some(&Reverse(5)));
```

---

## 4. 去重（Deduplication）

> 演示：`s06_collections_sets_deque_heap`、`s04_vec_slice_array`

### HashSet / BTreeSet（集合）

用途：元素不重复。`HashSet` 无序、按哈希查找；`BTreeSet` 按 `Ord` 有序。两者都能做交集、并集和差集。

| 签名 | 作用 |
|---|---|
| `fn insert(&mut self, value: T) -> bool` | 插入；已存在则返回 `false` |
| `fn contains<Q: ?Sized>(&self, value: &Q) -> bool` | 是否包含 |
| `fn intersection<'a>(&'a self, other: &'a Self) -> Intersection<'a, T, S>` | 交集（惰性迭代器） |
| `fn union<'a>(&'a self, other: &'a Self) -> Union<'a, T, S>` | 并集 |
| `fn difference<'a>(&'a self, other: &'a Self) -> Difference<'a, T, S>` | 差集：在 `self` 中、不在 `other` 中 |
| `fn first(&self) -> Option<&T>`（仅 `BTreeSet`） | 最小元素（1.66+） |

```rust
use std::collections::{BTreeSet, HashSet};

let a: HashSet<i32> = [1, 2, 3].into();
let b: HashSet<i32> = [2, 3, 4].into();
let mut both: Vec<i32> = a.intersection(&b).copied().collect();
both.sort();
assert_eq!(both, [2, 3]);

let s: BTreeSet<&str> = ["b", "a", "b"].into_iter().collect();
assert_eq!(s.len(), 2);
assert_eq!(s.first(), Some(&"a"));
```

### Vec（动态数组）

用途：最常用的可增长序列。去重有两种：相邻重复用 `dedup`，任意位置的重复用 `retain` 配合 `HashSet`。

| 签名 | 作用 |
|---|---|
| `fn dedup(&mut self) where T: PartialEq` | 删除相邻的重复元素（只比较相邻） |
| `fn dedup_by_key<K: PartialEq, F: FnMut(&mut T) -> K>(&mut self, key: F)` | 按键判断相邻重复 |
| `fn retain<F: FnMut(&T) -> bool>(&mut self, f: F)` | 原地保留满足条件的元素 |
| `fn retain_mut<F: FnMut(&mut T) -> bool>(&mut self, f: F)` | 同上，闭包可修改元素（1.61+） |

```rust
use std::collections::HashSet;

let mut v = vec![1, 1, 2, 3, 3, 3, 1];
v.dedup();
assert_eq!(v, [1, 2, 3, 1]);

let mut seen = HashSet::new();
let mut w = vec![1, 1, 2, 3, 1];
w.retain(|x| seen.insert(*x));
assert_eq!(w, [1, 2, 3]);
```

> 💡 小知识：`HashSet::insert` 返回 `bool`。`retain(|x| seen.insert(*x))` 保留第一次出现的元素，并保持原顺序。`dedup` 不会处理不相邻的重复，所以 `[1, 2, 1]` 不会变。

> ⚠️ 坑：`dedup` 只删相邻重复。要全局去重，先排序再 `dedup`，或者用上面的 `retain` 写法。

---

## 5. 拼接（Building）

> 演示：`s03_string_str`、`s04_vec_slice_array`、`s07_iter_constructors_and_adapters`、`s06_collections_sets_deque_heap`

### String（可增长的 UTF-8 字符串）

用途：拥有的字符串，能追加和拼接。拼接有三种常用写法：`push_str`、`+`、`[&str]::join`。

| 签名 | 作用 |
|---|---|
| `fn push_str(&mut self, string: &str)` | 追加字符串切片 |
| `fn push(&mut self, ch: char)` | 追加一个字符 |
| `impl Add<&str> for String`（`s + "x"`） | 消耗左边的 `String`，追加右边的 `&str` |
| `fn insert_str(&mut self, idx: usize, string: &str)` | 在字节位置插入，`idx` 必须是字符边界 |
| `fn with_capacity(capacity: usize) -> String` | 预分配容量，减少扩容 |
| `fn join(&self, sep: &str) -> String`（`[&str]` 的方法） | 用分隔符连接切片 |
| `fn repeat(&self, n: usize) -> String`（`str` 的方法） | 重复 `n` 次（1.16+） |

```rust
let mut s = String::from("ab");
s.push('c');
s.push_str("de");
let t = s + "!";
assert_eq!(t, "abcde!");
assert_eq!(["a", "b", "c"].join("-"), "a-b-c");
assert_eq!("ha".repeat(2), "haha");
```

> ⚠️ 坑：`s + &t` 会移动左边的 `s`，之后不能再用它。右边必须是 `&str`，`String + String` 编译不过。要保留原值，用 `format!("{s}{t}")`。

### array（定长数组）

用途：长度是类型的一部分，放在栈上。`[T; N]` 与切片 `[T]` 之间可以自动借用。

| 签名 | 作用 |
|---|---|
| `fn map<U, F: FnMut(T) -> U>(self, f: F) -> [U; N]` | 逐个变换，生成新数组（1.55+） |
| `fn from_fn<T, const N: usize, F: FnMut(usize) -> T>(cb: F) -> [T; N]`（`std::array::from_fn`） | 用下标生成数组（1.63+） |
| `fn as_slice(&self) -> &[T]` | 转成切片（1.57+） |
| `impl<T, const N: usize> IntoIterator for [T; N]` | 按值迭代；2021 起 `arr.into_iter()` 按值迭代 |

```rust
let squares: [usize; 4] = std::array::from_fn(|i| i * i);
assert_eq!(squares, [0, 1, 4, 9]);
assert_eq!([1, 2].map(|x| x * 10), [10, 20]);
assert_eq!(squares.as_slice().len(), 4);
```

### iter（迭代器）

用途：惰性的数据流水线。`zip`、`chain` 组合数据，`collect` 收集结果，`find`、`position`、`any` 查找元素。

| 签名 | 作用 |
|---|---|
| `trait Iterator { type Item; fn next(&mut self) -> Option<Self::Item>; }` | 核心 trait，其余方法都基于 `next` |
| `fn zip<U: IntoIterator>(self, other: U) -> Zip<Self, U::IntoIter>` | 逐对配对，较短的一方结束时停止 |
| `fn chain<U: IntoIterator<Item = Self::Item>>(self, other: U) -> Chain<Self, U::IntoIter>` | 首尾相接 |
| `fn flat_map<U: IntoIterator, F: FnMut(Self::Item) -> U>(self, f: F) -> FlatMap<Self, U, F>` | 映射后展开一层 |
| `fn collect<B: FromIterator<Self::Item>>(self) -> B` | 收集到 `Vec`、`String`、`HashMap` 等 |
| `fn find<P: FnMut(&Self::Item) -> bool>(&mut self, predicate: P) -> Option<Self::Item>` | 第一个满足条件的元素 |
| `fn position<P: FnMut(Self::Item) -> bool>(&mut self, predicate: P) -> Option<usize>` | 第一个满足条件的下标 |
| `fn any<F: FnMut(Self::Item) -> bool>(&mut self, f: F) -> bool` | 是否存在满足条件的元素 |
| `fn sum<S: Sum<Self::Item>>(self) -> S` | 求和 |

```rust
let names = ["a", "b"];
let ids = [1, 2];
let pairs: Vec<String> = names.iter().zip(ids).map(|(n, i)| format!("{n}{i}")).collect();
assert_eq!(pairs, ["a1", "b2"]);

let all: Vec<i32> = [1].into_iter().chain(2..=3).collect();
assert_eq!(all, [1, 2, 3]);
assert_eq!(all.iter().position(|&x| x == 3), Some(2));
```

> ⚠️ 坑：迭代器是惰性的。`map`、`filter` 本身什么都不做，直到 `collect`、`for` 或 `sum` 消费它。

### VecDeque（双端队列）

用途：两端都能高效地 `push` 和 `pop`，适合做队列。

| 签名 | 作用 |
|---|---|
| `fn push_back(&mut self, value: T)` | 从尾部加入 |
| `fn push_front(&mut self, value: T)` | 从头部加入 |
| `fn pop_front(&mut self) -> Option<T>` | 从头部取出 |
| `fn pop_back(&mut self) -> Option<T>` | 从尾部取出 |
| `fn front(&self) -> Option<&T>` / `fn back(&self) -> Option<&T>` | 查看两端，不取出 |

```rust
use std::collections::VecDeque;

let mut q = VecDeque::from([2, 3]);
q.push_front(1);
q.push_back(4);
assert_eq!(q.pop_front(), Some(1));
assert_eq!(q.back(), Some(&4));
```

---

## 6. 格式化（Formatting）

> 演示：`s01_fmt_traits`、`s09_fmt_write`、`s24_error_ffi_panic`

### fmt（格式化）

用途：`Display`（`{}`）给用户看，`Debug`（`{:?}`）给开发者看。`format!` 生成 `String`，`write!` 写进任意实现了写入接口的目标。

| 签名 | 作用 |
|---|---|
| `trait Display { fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result; }` | `{}` 使用；实现后自动得到 `to_string()` |
| `trait Debug { fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result; }` | `{:?}` 使用，通常用 `#[derive(Debug)]` |
| `fn pad(&mut self, s: &str) -> fmt::Result`（`Formatter`） | 按外层的宽度和对齐输出字符串 |
| `fn write_str(&mut self, data: &str) -> fmt::Result`（`Formatter`） | 原样写入，忽略外层宽度 |
| `format!(..) -> String` | 格式化成新的 `String` |
| `write!(dst, ..)` | 写入 `Formatter`、`String`（需要 `fmt::Write`）或 `io::Write` |

常用格式说明符：`{:>8}` 右对齐到宽 8，`{:<4}` 左对齐，`{:08b}` 二进制补零到 8 位，`{:>6.2}` 保留两位小数，`{:#?}` 美化的 `Debug`，`{name}` 直接引用同名变量。

```rust
use std::fmt;

struct Tag;
impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad("tag")
    }
}
assert_eq!(format!("[{:>5}]", Tag), "[  tag]");
assert_eq!(format!("{:>6.2}|{:<4}|{:08b}", 3.14159, "ab", 5u8), "  3.14|ab  |00000101");
```

> ⚠️ 坑：在 `Display` 里写 `write!(f, "{}", self.0)` 会忽略外层的 `{:>5}` 宽度，因为 `write!` 生成的是新的格式化参数。要让宽度生效，改用 `f.pad(..)`。

### error（错误 trait）

用途：统一的错误接口。自定义错误实现 `Error`（它要求同时实现 `Debug` 和 `Display`），再用 `Box<dyn Error>` 接住不同来源的错误。

| 签名 | 作用 |
|---|---|
| `trait Error: Debug + Display { fn source(&self) -> Option<&(dyn Error + 'static)> { None } }` | 返回底层原因，形成错误链 |
| `impl<E: Error> From<E> for Box<dyn Error>` | 任何 `Error` 都能经 `?` 转成 `Box<dyn Error>` |

```rust
use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct Oops;

impl fmt::Display for Oops {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("oops")
    }
}
impl Error for Oops {}

fn run(s: &str) -> Result<i32, Box<dyn Error>> {
    let n: i32 = s.parse()?;
    if n < 0 {
        return Err(Box::new(Oops));
    }
    Ok(n)
}
assert_eq!(run("7").unwrap(), 7);
assert_eq!(run("-1").unwrap_err().to_string(), "oops");
assert!(run("x").is_err());
```

---

## 7. 读写文件（Files and I/O）

> 演示：`s11_fs_io_tempdir`、`s12_path`、`s13_env`、`s14_process_command`、`s21_stdin_nonblocking`

### io（输入输出）

用途：`Read`、`Write`、`BufRead` 是所有 IO 的通用接口。文件、标准输入输出、网络和内存缓冲都实现它们。

| 签名 | 作用 |
|---|---|
| `trait Read { fn read_to_string(&mut self, buf: &mut String) -> io::Result<usize>; }` | 把剩余内容全部读进 `String`（字节版是 `read_to_end`） |
| `trait Write { fn write_all(&mut self, buf: &[u8]) -> io::Result<()>; fn flush(&mut self) -> io::Result<()>; }` | 写完全部字节；`flush` 把缓冲推出去 |
| `trait BufRead { fn lines(self) -> Lines<Self>; }` | 按行迭代，每项是 `io::Result<String>` |
| `struct BufReader<R>` / `struct BufWriter<W>` | 加一层缓冲，减少系统调用 |
| `struct Cursor<T>` | 把内存里的字节当文件读写，测试时很方便 |
| `type Result<T> = Result<T, io::Error>`（`io::Result`） | IO 函数的统一返回类型 |

```rust
use std::io::{BufRead, Cursor, Write};

let mut buf: Vec<u8> = Vec::new();
buf.write_all(b"ab\ncd\n").unwrap();
let lines: Vec<String> = Cursor::new(buf).lines().map(|l| l.unwrap()).collect();
assert_eq!(lines, ["ab", "cd"]);
```

> ⚠️ 坑：`Read` 和 `Write` 的方法必须先 `use` 进作用域才能调用。报 "no method named `write_all`" 时，先检查有没有 `use std::io::Write`。

### fs（文件系统）

用途：读写整个文件、创建和删除文件与目录。

| 签名 | 作用 |
|---|---|
| `fn read_to_string<P: AsRef<Path>>(path: P) -> io::Result<String>` | 读整个文本文件 |
| `fn write<P: AsRef<Path>, C: AsRef<[u8]>>(path: P, contents: C) -> io::Result<()>` | 覆盖写入整个文件 |
| `fn create_dir_all<P: AsRef<Path>>(path: P) -> io::Result<()>` | 递归创建目录，已存在不报错 |
| `fn remove_file<P: AsRef<Path>>(path: P) -> io::Result<()>` | 删除文件 |
| `File::open(path)` / `File::create(path)` | 只读打开；创建或截断后写入 |
| `struct OpenOptions` | 精细控制 `read`、`write`、`append`、`create` |
| `fn read_dir<P: AsRef<Path>>(path: P) -> io::Result<ReadDir>` | 遍历目录项 |

```rust
use std::fs;

let p = std::env::temp_dir().join("x02_std_tour_fs_demo.txt");
fs::write(&p, "hello").unwrap();
assert_eq!(fs::read_to_string(&p).unwrap(), "hello");
fs::remove_file(&p).unwrap();
```

> ⚠️ 坑：`fs::write` 会截断已有文件。要追加，用 `OpenOptions::new().append(true).create(true).open(path)`。

### path（路径）

用途：跨平台地拼接、拆解路径。`Path` 是借用的路径（类似 `&str`），`PathBuf` 是拥有的路径（类似 `String`）。

| 签名 | 作用 |
|---|---|
| `fn new<S: AsRef<OsStr>>(s: &S) -> &Path`（`Path::new`） | 借用一个字符串作为路径 |
| `fn join<P: AsRef<Path>>(&self, path: P) -> PathBuf` | 拼接成新路径 |
| `fn extension(&self) -> Option<&OsStr>` | 扩展名，不含点 |
| `fn file_name(&self) -> Option<&OsStr>` | 最后一段 |
| `fn parent(&self) -> Option<&Path>` | 父目录 |
| `fn with_extension<S: AsRef<OsStr>>(&self, extension: S) -> PathBuf` | 换一个扩展名，返回新路径 |
| `fn display(&self) -> Display<'_>` | 用于打印；无法显示的字符会被替换 |

```rust
use std::path::{Path, PathBuf};

let p = Path::new("data/logs/app.txt");
assert_eq!(p.extension().and_then(|e| e.to_str()), Some("txt"));
assert_eq!(p.parent(), Some(Path::new("data/logs")));
let q: PathBuf = Path::new("data").join("a.md");
assert_eq!(q.with_extension("html"), PathBuf::from("data/a.html"));
```

> ⚠️ 坑：`display()` 只用于打印。不要把它的结果当作路径字符串存储或比较，因为它可能替换掉非 UTF-8 的字符。

### env（环境）

用途：读取命令行参数和环境变量。

| 签名 | 作用 |
|---|---|
| `fn args() -> Args` | 命令行参数迭代器，第一项是程序路径 |
| `fn var<K: AsRef<OsStr>>(key: K) -> Result<String, VarError>` | 读环境变量，未设置或非 UTF-8 时返回错误 |
| `fn var_os<K: AsRef<OsStr>>(key: K) -> Option<OsString>` | 读环境变量，不检查 UTF-8 |
| `fn set_var<K: AsRef<OsStr>, V: AsRef<OsStr>>(key: K, value: V)` | 设置环境变量；2024 中是 `unsafe fn` |
| `fn current_dir() -> io::Result<PathBuf>` | 当前工作目录 |
| `fn temp_dir() -> PathBuf` | 系统临时目录 |

```rust
use std::env;

assert!(env::var("X02_SURELY_UNSET_VAR").is_err());
unsafe { env::set_var("X02_DEMO", "1") };
assert_eq!(env::var("X02_DEMO").unwrap(), "1");
assert!(env::args().count() >= 1);
```

> ⚠️ 坑：2024 edition 中 `env::set_var` 和 `env::remove_var` 是 `unsafe fn`。多线程里有人同时读环境变量时，修改它会导致未定义行为，所以必须写在 `unsafe` 块里，并且在启动线程之前设置好。

### process（进程）

用途：启动外部程序、读取它的输出，并设置进程退出码。

| 签名 | 作用 |
|---|---|
| `Command::new(program).arg(a).output()` | 运行外部程序，等它结束并收集输出 |
| `fn output(&mut self) -> io::Result<Output>` | 返回 `status`、`stdout`、`stderr` |
| `fn spawn(&mut self) -> io::Result<Child>` | 启动后立即返回，不等待结束 |
| `fn exit(code: i32) -> !` | 立即结束进程，不运行当前栈上的 `Drop` |
| `struct ExitCode` / `impl From<u8> for ExitCode` | 作为 `main` 的返回值设置退出码 |

```rust
use std::process::{Command, ExitCode};

let out = Command::new("echo").arg("hi").output().unwrap();
assert!(out.status.success());
assert_eq!(String::from_utf8_lossy(&out.stdout), "hi\n");
let _code = ExitCode::from(2);
```

> ⚠️ 坑：`process::exit` 不运行 `Drop`。`BufWriter` 里还没 `flush` 的数据会因此丢失，要在调用 `exit` 前手动 `flush`。

---

## 8. 时间（Time）

> 演示：`s15_time`

### time（时间）

用途：测耗时用 `Instant`，它单调递增，不会倒退。需要日期和墙上时间时用 `SystemTime`。

| 签名 | 作用 |
|---|---|
| `Duration::from_millis(ms: u64) -> Duration` | 构造时长；`as_secs`、`subsec_millis` 取值 |
| `Instant::now() -> Instant` | 单调时钟的当前时刻 |
| `fn elapsed(&self) -> Duration`（`Instant`） | 距离创建时过去了多久 |
| `SystemTime::now() -> SystemTime` | 系统墙上时间，可能被校正 |
| `fn duration_since(&self, earlier: SystemTime) -> Result<Duration, SystemTimeError>` | 与更早时刻的差 |
| `const UNIX_EPOCH: SystemTime` | 1970-01-01 00:00:00 UTC |

```rust
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

let d = Duration::from_millis(1500);
assert_eq!(d.as_secs(), 1);
assert_eq!(d.subsec_millis(), 500);
let start = Instant::now();
let _elapsed = start.elapsed();
let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
assert!(since_epoch.as_secs() > 0);
```

> ⚠️ 坑：`SystemTime` 可能因为时钟校正而倒退，此时 `duration_since` 返回 `Err`。测量耗时只用 `Instant`。

---

## 9. 并发（Concurrency）

> 演示：`s20_rc_cell_sync`

### thread（线程）

用途：创建操作系统线程。`scope` 允许线程借用外部数据，并在作用域结束时全部 join。

| 签名 | 作用 |
|---|---|
| `fn spawn<F, T>(f: F) -> JoinHandle<T> where F: FnOnce() -> T + Send + 'static, T: Send + 'static` | 启动新线程 |
| `fn join(self) -> Result<T, Box<dyn Any + Send>>`（`JoinHandle`） | 等待结束并取回返回值；线程 panic 时返回 `Err` |
| `fn scope<'env, F, T>(f: F) -> T`（`thread::scope`） | 作用域线程，可借用栈上的数据，结束时自动 join |
| `fn sleep(dur: Duration)` | 让当前线程睡眠 |

```rust
use std::thread;

let v = vec![1, 2, 3];
let total = thread::scope(|s| {
    let h = s.spawn(|| v.iter().sum::<i32>());
    h.join().unwrap()
});
assert_eq!(total, 6);
```

> ⚠️ 坑：`thread::spawn` 要求闭包拥有它用到的数据（`'static`）。借用栈上的变量会编译失败，这种情况改用 `thread::scope`。

### sync（同步原语）

用途：线程之间共享数据和传递消息。`Arc` 共享所有权，`Mutex` 互斥访问，`mpsc` 传消息，`OnceLock`、`LazyLock` 做一次性初始化。

| 签名 | 作用 |
|---|---|
| `Arc::new(v: T) -> Arc<T>`、`Arc::clone(&a)` | 线程安全的引用计数指针 |
| `Mutex::lock(&self) -> LockResult<MutexGuard<'_, T>>` | 加锁访问 `T`；守卫离开作用域时自动解锁 |
| `RwLock::read(&self)` / `RwLock::write(&self)` | 多个读者或一个写者 |
| `mpsc::channel<T>() -> (Sender<T>, Receiver<T>)` | 多生产者、单消费者的通道 |
| `Condvar`、`Barrier` | 条件等待、多线程汇合点 |
| `OnceLock<T>`（1.70+）、`LazyLock<T>`（1.80+） | 只初始化一次的全局值 |

```rust
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0));
let handles: Vec<_> = (0..4)
    .map(|_| {
        let c = Arc::clone(&counter);
        thread::spawn(move || {
            *c.lock().unwrap() += 1;
        })
    })
    .collect();
for h in handles {
    h.join().unwrap();
}
assert_eq!(*counter.lock().unwrap(), 4);

let (tx, rx) = mpsc::channel();
thread::spawn(move || tx.send("hi").unwrap());
assert_eq!(rx.recv().unwrap(), "hi");
```

> 🧠 对比：C++ 的 `std::mutex` 和数据是分开的，忘了加锁，编译器不管。Rust 的 `Mutex<T>` 把数据包在锁里面，不加锁就拿不到 `T`，这类错误在编译期就能发现。

> ⚠️ 坑：`Rc<T>` 不是 `Send`，不能跨线程移动。下面的代码会被编译器拒绝，改用 `Arc`。

```rust,compile_fail,E0277
use std::rc::Rc;
use std::thread;

let rc = Rc::new(1);
thread::spawn(move || println!("{rc}")).join().unwrap();
```

```text
error[E0277]: `Rc<i32>` cannot be sent between threads safely
   --> rc.rs:5:19
    |
  5 |     thread::spawn(move || println!("{rc}")).join().unwrap();
    |     ------------- -------^^^^^^^^^^^^^^^^^
    |     |             |
    |     |             `Rc<i32>` cannot be sent between threads safely
    |     |             within this `{closure@rc.rs:5:19: 5:26}`
    |     required by a bound introduced by this call
    |
    = help: within `{closure@rc.rs:5:19: 5:26}`, the trait `Send` is not implemented for `Rc<i32>`
```

（输出节选，后续的 `note:` 行省略。）

### atomic（原子类型）

用途：不加锁地共享计数器和标志位。每个原子操作都要指定内存序（`Ordering`）。

| 签名 | 作用 |
|---|---|
| `AtomicUsize::new(v: usize)` | 原子整数，可放在 `static` 中 |
| `fn fetch_add(&self, val: usize, order: Ordering) -> usize` | 原子加，返回旧值 |
| `fn load(&self, order: Ordering) -> usize` | 读取当前值 |
| `fn store(&self, val: usize, order: Ordering)` | 写入新值 |
| `fn compare_exchange(&self, current: usize, new: usize, success: Ordering, failure: Ordering) -> Result<usize, usize>` | 当前值等于 `current` 时才写入 `new` |
| `enum atomic::Ordering { Relaxed, Acquire, Release, AcqRel, SeqCst }` | 内存序；不确定时用 `SeqCst` |

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

static HITS: AtomicUsize = AtomicUsize::new(0);
HITS.fetch_add(1, Ordering::Relaxed);
HITS.fetch_add(2, Ordering::SeqCst);
assert_eq!(HITS.load(Ordering::Relaxed), 3);
```

> ⚠️ 坑：`atomic::Ordering`（内存序）和 `cmp::Ordering`（比较结果）同名但无关。写代码时注意 `use` 哪一个。

---

## 10. 内存（Memory）

> 演示：`s18_mem_ptr`、`s20_rc_cell_sync`

### mem（内存操作）

用途：交换、替换、取出值而不做 `clone`；查询类型的大小。

| 签名 | 作用 |
|---|---|
| `fn swap<T>(x: &mut T, y: &mut T)` | 交换两个位置的值 |
| `fn replace<T>(dest: &mut T, src: T) -> T` | 放入新值，返回旧值 |
| `fn take<T: Default>(dest: &mut T) -> T` | 取出值，原位置放入 `Default` |
| `fn size_of<T>() -> usize` | 类型在内存中的大小（字节） |
| `fn forget<T>(t: T)` | 不运行 `Drop`；安全，但很少需要 |

```rust
use std::mem;

let mut name = String::from("old");
let prev = mem::replace(&mut name, "new".into());
assert_eq!(prev, "old");
let taken = mem::take(&mut name);
assert_eq!(taken, "new");
assert!(name.is_empty());
assert_eq!(mem::size_of::<u64>(), 8);
```

> 💡 小知识：在 `&mut self` 方法里想把字段"拿出来"再放回新值，用 `mem::take` 或 `mem::replace`，比先 `clone` 再赋值更省。

### ptr（裸指针）

用途：原始指针 `*const T` 和 `*mut T`。解引用必须在 `unsafe` 块里，多见于 FFI 和底层数据结构。

| 签名 | 作用 |
|---|---|
| `fn null<T>() -> *const T` / `fn null_mut<T>() -> *mut T` | 空指针 |
| `fn eq<T: ?Sized>(a: *const T, b: *const T) -> bool` | 比较两个指针是否指向同一地址 |
| `unsafe fn read<T>(src: *const T) -> T` | 按位读取，不检查所有权 |
| `struct NonNull<T>` | 保证非空的指针 |

```rust
use std::ptr;

let x = 7;
let p: *const i32 = &x;
assert_eq!(unsafe { *p }, 7);
assert!(ptr::eq(p, &x));
assert!(ptr::null::<u8>().is_null());
```

> ⚠️ 坑：能用 `&`、`Box` 或 `Rc` 解决的问题，就不要用裸指针。用了之后，别名和生命周期规则全部要自己保证。

### rc（单线程引用计数）

用途：一个值有多个所有者，只能在单线程内共享。跨线程要用 `Arc`。

| 签名 | 作用 |
|---|---|
| `Rc::new(value: T) -> Rc<T>` | 创建 |
| `Rc::clone(this: &Rc<T>) -> Rc<T>` | 增加计数，不复制内部数据 |
| `fn strong_count(this: &Rc<T>) -> usize` | 强引用的数量 |
| `fn downgrade(this: &Rc<T>) -> Weak<T>` | 创建弱引用，不阻止释放 |
| `fn upgrade(&self) -> Option<Rc<T>>`（`Weak`） | 值还在则得到强引用，否则 `None` |
| `fn try_unwrap(this: Rc<T>) -> Result<T, Rc<T>>` | 唯一所有者时取出内部值 |

```rust
use std::rc::Rc;

let a = Rc::new(String::from("shared"));
let b = Rc::clone(&a);
assert_eq!(Rc::strong_count(&a), 2);
drop(b);
assert_eq!(Rc::strong_count(&a), 1);
let w = Rc::downgrade(&a);
assert!(w.upgrade().is_some());
```

> ⚠️ 坑：两个 `Rc` 互相持有强引用会形成环，计数永远降不到零，内存泄漏。父子结构里，子节点指回父节点时用 `Weak`。

### cell（内部可变性）

用途：在 `&T` 之后修改值。`Cell` 只用于 `Copy` 类型或整体替换；`RefCell` 在运行时检查借用规则。

| 签名 | 作用 |
|---|---|
| `Cell::new(v: T) -> Cell<T>` | 创建 |
| `fn get(&self) -> T where T: Copy`（`Cell`） | 读取，要求 `Copy` |
| `fn set(&self, val: T)`（`Cell`） | 整体替换 |
| `fn borrow(&self) -> Ref<'_, T>`（`RefCell`） | 共享借用，运行时检查 |
| `fn borrow_mut(&self) -> RefMut<'_, T>`（`RefCell`） | 可变借用；已有借用时 panic |
| `fn try_borrow_mut(&self) -> Result<RefMut<'_, T>, BorrowMutError>`（`RefCell`） | 冲突时返回 `Err`，不 panic |
| `OnceCell<T>`（1.70+） | 单线程下只初始化一次 |

```rust
use std::cell::{Cell, RefCell};

let c = Cell::new(1);
c.set(c.get() + 1);
assert_eq!(c.get(), 2);

let r = RefCell::new(vec![1]);
r.borrow_mut().push(2);
assert_eq!(r.borrow().len(), 2);
```

> ⚠️ 坑：`RefCell` 的借用冲突在运行时 panic，编译器不会报错。`let a = r.borrow_mut(); let b = r.borrow();` 能编译，运行到第二行会 panic。

### boxed（堆上分配）

用途：把值放到堆上并拥有它。递归类型、`dyn Trait` 和很大的值都要用到。

| 签名 | 作用 |
|---|---|
| `Box::new(x: T) -> Box<T>` | 分配到堆上 |
| `fn leak<'a>(b: Box<T>) -> &'a mut T` | 放弃所有权，换来一个永久引用 |
| `fn into_raw(b: Box<T>) -> *mut T` / `unsafe fn from_raw(raw: *mut T) -> Box<T>` | 与裸指针互转 |
| `Box<dyn Trait>` | 装任意实现了 `Trait` 的值（动态分发） |

```rust
enum List {
    Cons(i32, Box<List>),
    Nil,
}
use List::{Cons, Nil};

let list = Cons(1, Box::new(Cons(2, Box::new(Nil))));
if let Cons(head, _) = list {
    assert_eq!(head, 1);
}
let f: Box<dyn Fn(i32) -> i32> = Box::new(|x| x + 1);
assert_eq!(f(1), 2);
```

> 🧠 对比：Rust 的 `Box<T>` 与 C++ 的 `std::unique_ptr<T>` 最接近，一个值只有一个所有者，离开作用域时自动释放。`Box` 没有引用计数，要共享所有权请用 `Rc` 或 `Arc`。

### ops（运算符与 Drop、Deref）

用途：运算符（`+`、`+=`、`[]`）、自动解引用和析构背后的 trait。自定义类型实现它们之后，就能用运算符语法。

| 签名 | 作用 |
|---|---|
| `trait Add<Rhs = Self> { type Output; fn add(self, rhs: Rhs) -> Self::Output; }` | 实现 `+`。`String + &str` 也是这个 trait |
| `trait AddAssign<Rhs = Self> { fn add_assign(&mut self, rhs: Rhs); }` | 实现 `+=` |
| `trait Index<Idx> { type Output; fn index(&self, index: Idx) -> &Self::Output; }` | 实现 `x[i]` |
| `trait Deref { type Target: ?Sized; fn deref(&self) -> &Self::Target; }` | 自动解引用，方法查找时会用到 |
| `trait Drop { fn drop(&mut self); }` | 值离开作用域时自动运行，不能手动调用 |

```rust
use std::ops::{Add, AddAssign};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Money(i64);

impl Add for Money {
    type Output = Money;
    fn add(self, rhs: Money) -> Money {
        Money(self.0 + rhs.0)
    }
}
impl AddAssign for Money {
    fn add_assign(&mut self, rhs: Money) {
        self.0 += rhs.0;
    }
}

let mut m = Money(100) + Money(50);
m += Money(1);
assert_eq!(m, Money(151));
```

> ⚠️ 坑：类型不能同时实现 `Copy` 和 `Drop`。`Drop` 需要在值离开作用域时做清理，而 `Copy` 类型的赋值是按位复制，二者冲突。

---

## 速查表

按模块排列，每个模块对应的任务组在"组"列。

| 模块 | 组 | 最常用的 API |
|---|---|---|
| `Option` | 1 查找 | `map`、`and_then`、`unwrap_or`、`ok_or` |
| `Result` | 1 查找 | `map_err`、`ok`、`unwrap_or_else`、`?` |
| `str` | 1 查找 | `find`、`split_once`、`strip_prefix`、`trim` |
| `HashMap` | 1 查找 | `entry`、`get`、`contains_key`、`remove` |
| `BTreeMap` | 1 查找 | `range`、`first_key_value`、`last_key_value` |
| `hash` | 1 查找 | `Hash`、`Hasher`、`DefaultHasher` |
| `convert` | 2 转换 | `From`、`Into`、`TryFrom`、`AsRef` |
| `num` | 2 转换 | `parse`、`from_str_radix`、`checked_add`、`NonZero` |
| `char` | 2 转换 | `to_digit`、`from_digit`、`from_u32` |
| `borrow` | 2 转换 | `Cow`、`Borrow`、`ToOwned` |
| `any` | 2 转换 | `Any`、`downcast_ref`、`type_name` |
| `cmp` | 3 排序 | `Ord`、`Ordering`、`Reverse`、`min`、`max` |
| `slice` | 3 排序 | `sort`、`sort_by_key`、`binary_search`、`is_sorted` |
| `BinaryHeap` | 3 排序 | `push`、`pop`、`peek` |
| `HashSet` / `BTreeSet` | 4 去重 | `insert`、`contains`、`intersection`、`first` |
| `Vec` | 4 去重 | `dedup`、`retain`、`retain_mut` |
| `String` | 5 拼接 | `push_str`、`+`、`join`、`repeat` |
| `array` | 5 拼接 | `map`、`from_fn`、`as_slice` |
| `iter` | 5 拼接 | `zip`、`chain`、`collect`、`find`、`position` |
| `VecDeque` | 5 拼接 | `push_back`、`pop_front`、`front` |
| `fmt` | 6 格式化 | `Display`、`Debug`、`Formatter::pad`、`format!`、`write!` |
| `error` | 6 格式化 | `Error`、`source`、`Box<dyn Error>` |
| `io` | 7 读写文件 | `Read`、`Write`、`BufRead`、`Cursor` |
| `fs` | 7 读写文件 | `read_to_string`、`write`、`create_dir_all` |
| `path` | 7 读写文件 | `Path`、`PathBuf`、`join`、`extension` |
| `env` | 7 读写文件 | `args`、`var`、`set_var`、`temp_dir` |
| `process` | 7 读写文件 | `Command`、`output`、`ExitCode`、`exit` |
| `time` | 8 时间 | `Instant`、`Duration`、`SystemTime`、`UNIX_EPOCH` |
| `thread` | 9 并发 | `spawn`、`scope`、`JoinHandle::join`、`sleep` |
| `sync` | 9 并发 | `Arc`、`Mutex`、`RwLock`、`mpsc`、`OnceLock`、`LazyLock` |
| `atomic` | 9 并发 | `AtomicUsize`、`fetch_add`、`load`、`Ordering` |
| `mem` | 10 内存 | `replace`、`take`、`swap`、`size_of` |
| `ptr` | 10 内存 | `null`、`eq`、`read`、`NonNull` |
| `rc` | 10 内存 | `Rc`、`Weak`、`strong_count`、`downgrade` |
| `cell` | 10 内存 | `Cell`、`RefCell`、`borrow_mut`、`try_borrow_mut` |
| `boxed` | 10 内存 | `Box::new`、`Box<dyn Trait>`、`leak` |
| `ops` | 10 内存 | `Add`、`AddAssign`、`Index`、`Deref`、`Drop` |

---

## 关键词索引

按字母顺序排列（不区分大小写）。数字是任务组，模块名写在后面。

- `Add`：10 内存 · ops
- `Any`：2 转换 · any
- `Arc`：9 并发 · sync
- `AtomicUsize`：9 并发 · atomic
- `BinaryHeap`：3 排序 · BinaryHeap
- `Borrow`：2 转换 · borrow
- `Box`：10 内存 · boxed
- `BTreeMap`：1 查找 · BTreeMap
- `BTreeSet`：4 去重 · 集合
- `Cell`：10 内存 · cell
- `char::from_u32`：2 转换 · char
- `cmp`：3 排序 · cmp
- `convert`：2 转换 · convert
- `Cow`：2 转换 · borrow
- `Debug`：6 格式化 · fmt
- `dedup`：4 去重 · Vec
- `DefaultHasher`：1 查找 · hash
- `Deref`：10 内存 · ops
- `Display`：6 格式化 · fmt
- `Drop`：10 内存 · ops
- `Duration`：8 时间 · time
- `entry`：1 查找 · HashMap
- `env`：7 读写文件 · env
- `Error`：6 格式化 · error
- `find`：1 查找 · str、iter
- `fmt`：6 格式化 · fmt
- `format!`：6 格式化 · fmt
- `From`：2 转换 · convert
- `fs`：7 读写文件 · fs
- `Hash`：1 查找 · hash
- `HashMap`：1 查找 · HashMap
- `HashSet`：4 去重 · 集合
- `Instant`：8 时间 · time
- `Iterator`：5 拼接 · iter
- `join`：5 拼接 · String
- `Mutex`：9 并发 · sync
- `mem`：10 内存 · mem
- `num`：2 转换 · num
- `Option`：1 查找 · Option
- `Ordering`：3 排序 · cmp（另见 9 并发 · atomic）
- `parse`：2 转换 · num
- `Path`、`PathBuf`：7 读写文件 · path
- `prelude`：0 预导入
- `ptr`：10 内存 · ptr
- `Rc`、`Weak`：10 内存 · rc
- `Reverse`：3 排序 · cmp
- `Result`：1 查找 · Result
- `retain`：4 去重 · Vec
- `scope`：9 并发 · thread
- `sort`：3 排序 · slice
- `spawn`：9 并发 · thread
- `str`：1 查找 · str
- `String`：5 拼接 · String
- `sync`：9 并发 · sync
- `thread`：9 并发 · thread
- `time`：8 时间 · time
- `TryFrom`：2 转换 · convert
- `UNIX_EPOCH`：8 时间 · time
- `Vec`：4 去重 · Vec
- `VecDeque`：5 拼接 · VecDeque
- `zip`：5 拼接 · iter

## 扩展阅读

- [std 标准库文档](https://doc.rust-lang.org/std/)：每个模块的完整签名、稳定化版本和更多示例。
- [std::prelude](https://doc.rust-lang.org/std/prelude/index.html)：prelude 在各 edition 中的内容。
- [Edition Guide](https://doc.rust-lang.org/edition-guide/)：2021 与 2024 的差异，包括 prelude 的变化。
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)：按主题排列的可运行示例。
- 本仓库：`docs/ch08-collections.md`（集合）、`docs/ch09-error-handling.md`（错误处理）、`docs/ch15-smart-pointers.md`（智能指针）、`docs/ch16-concurrency.md`（并发）、`docs/x01-idioms-and-patterns.md`（惯用法）、`docs/x06-error-museum.md`（编译错误）、`docs/x07-editions-and-new-features.md`（edition 差异）。
- 演示代码：`lab/src/bin/s01_fmt_traits.rs` 到 `s24_error_ffi_panic.rs`，每组开头列出了对应的 bin 名字。
