# 第 20 章（上）：高级特性（Advanced Features）

> 对应官方：<https://doc.rust-lang.org/book/ch20-00-advanced-features.html>、[20.1 Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)、[20.2 高级 trait](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html)、[20.3 高级类型](https://doc.rust-lang.org/book/ch20-03-advanced-types.html)、[20.4 高级函数与闭包](https://doc.rust-lang.org/book/ch20-04-advanced-functions-and-closures.html)；宏（20.5）单独放在 [ch20-macros.md](ch20-macros.md)
>
> 配套演示：
> - `cargo run -p lab --bin c20_unsafe_basics`（五种超能力、`MaybeUninit`、`UnsafeCell`、`NonNull`、指针算术）
> - `cargo run -p lab --bin c20_safe_wrapper`（重写 `split_at_mut`、`ArrayStack`）
> - `cargo run -p lab --bin c20_ffi`（`unsafe extern "C"`、`qsort` 回调、`CString`/`CStr`、`repr(C)`）
> - `cargo run -p lab --bin c20_advanced_traits`（关联类型、全部运算符重载、完全限定语法、supertrait、newtype）
> - `cargo run -p lab --bin c20_advanced_types`（newtype/type、`!`、DST、`?Sized`）
> - `cargo run -p lab --bin c20_fn_and_closures`（fn 指针、构造器当函数、返回闭包、`const fn`）
> - `cargo run -p lab --bin c20_attributes`（常用属性、`static`/`const`/`LazyLock`）
>
> 难度：高级　阅读时间：约 90 分钟

这一章是"工具箱最底层的几个抽屉"。日常业务代码很少打开它们，但**读标准库、读第三方 crate、写 FFI**时每个都会碰到。你是 iOS 开发者，最可能先用到的是 20.1 的 FFI（把 Rust 编成静态库给 Swift 调用）。

## 本章你会学到

- `unsafe` 的真正含义，以及它解锁的五种能力
- 裸指针、`slice::from_raw_parts`、`MaybeUninit`、`UnsafeCell`、`NonNull`、`transmute` 的使用与危险
- 如何把 `unsafe` 封装成**安全抽象**（以 `split_at_mut` 为例）
- 与 C 互操作：`extern "C"`、`#[unsafe(no_mangle)]`、`repr(C)`、`CString`/`CStr`、编成静态库给 Swift 用
- 关联类型、默认泛型参数、运算符重载全表、完全限定语法、supertrait、newtype 模式
- 类型别名 vs newtype、`!`（never 类型）、动态大小类型（DST）与 `?Sized`
- 函数指针 `fn`、`Fn` 系列 trait、返回闭包、`const fn`
- 常用属性速查与 `static` / `const` / 懒初始化的选择

---

## 20.1 不安全 Rust（Unsafe Rust）

### 为什么需要 unsafe

Rust 编译器的静态分析是**保守**的：它宁可拒绝一些其实没问题的代码，也不放过任何可能有问题的代码。有些场景编译器永远证明不了：与操作系统/硬件打交道、与 C 库交互、实现 `Vec`/`Rc`/`Mutex` 这类基础设施。`unsafe` 就是你对编译器说："**这一小块我自己担保正确**"。

**`unsafe` 不会关闭借用检查器。** 它只额外解锁五种能力（"unsafe 超能力"）：

1. 解引用**裸指针**（raw pointer）
2. 调用 **unsafe 函数或方法**
3. 访问或修改**可变静态变量**（`static mut`）
4. 实现 **unsafe trait**
5. 访问 **`union`** 的字段

除此之外一切照旧：所有权、借用、类型检查仍然生效。

> 🧠 对比：Swift 的 `UnsafePointer`/`UnsafeMutablePointer`/`withUnsafeBytes`、ObjC 的"整个语言都是 unsafe"。Rust 的区别是**默认安全、unsafe 显式标出**，所以出了内存问题，你只需要审计 `unsafe` 块和它们依赖的不变量。

> 💡 小知识：未定义行为（Undefined Behavior，UB）包括：解引用悬垂/未对齐/空指针、数据竞争、违反别名规则（同时存在 `&mut` 与其它引用）、创建非法值（`bool` 不是 0/1、悬垂引用、未初始化的整数当已初始化用）、违反类型的有效性不变量（`str` 非 UTF-8）。UB 不是"崩溃"，而是"编译器可以做任何事"，包括看起来正常运行。

### 解引用裸指针（Dereferencing a Raw Pointer）

裸指针有两种：`*const T`（不可变）和 `*mut T`（可变）。这里的星号是类型名的一部分，不是解引用运算符。

与引用的区别：

| | `&T` / `&mut T` | `*const T` / `*mut T` |
|---|---|---|
| 借用规则 | 强制 | 不强制：可同时有多个 `*mut` 指向同一处 |
| 保证指向有效内存 | 是 | 否 |
| 可以为空 | 否 | 可以（`ptr::null()`） |
| 自动清理 | — | 无（不会 drop 指向的东西） |
| 是否 `Send`/`Sync` | 视 `T` | **都不是**（默认） |

**创建**裸指针是安全的；**解引用**才需要 `unsafe`：

```rust
fn main() {
    let mut num = 5;

    let r1 = &raw const num; // 1.82 起的新语法：直接取裸指针，不经过引用
    let r2 = &raw mut num;
    // 老写法：&num as *const i32;  &mut num as *mut i32;

    unsafe {
        *r2 += 1;
        println!("*r1 = {}", *r1); // 输出: *r1 = 6
    }

    // 凭空造一个指针完全合法，但解引用就是 UB
    let bad = 0x1234usize as *const i32;
    println!("{}", bad.is_null()); // 输出: false

    let null: *const i32 = std::ptr::null();
    println!("{} {:?}", null.is_null(), unsafe { null.as_ref() }); // 输出: true None
}
```

忘了 `unsafe` 的错误：

```rust,compile_fail,E0133
fn main() {
    let x = 5;
    let p = &x as *const i32;
    println!("{}", *p);
}
```

```text
error[E0133]: dereference of raw pointer is unsafe and requires unsafe block
 --> e0133.rs:1:65
  |
1 | fn main() { let x = 5; let p = &x as *const i32; println!("{}", *p); }
  |                                                                 ^^ dereference of raw pointer
  = note: raw pointers may be null, dangling or unaligned; they can violate aliasing rules and cause data races: all of these are undefined behavior
```

> 💡 小知识：`&raw const x` / `&raw mut x`（1.82 稳定）是**直接取裸指针**的语法。老写法 `&mut x as *mut T` 会先创建一个 `&mut`（在某些场景，比如指向 packed 结构体字段、未初始化内存、`static mut` 时，创建这个中间引用本身就是 UB）。现代代码优先 `&raw`。

> 🔍 想不起名字时：`ptr::addr_of!` / `ptr::addr_of_mut!` 是 `&raw` 语法出现之前的宏版本，老代码里常见。

#### 指针算术

```rust
fn main() {
    let arr = [10, 20, 30, 40];
    let p = arr.as_ptr();
    unsafe {
        println!("{} {} {}", *p, *p.add(2), *p.add(3).sub(1)); // 输出: 10 30 30
        println!("{}", p.add(3).offset_from(p));               // 输出: 3  （两指针间隔几个元素）
    }

    // 从指针 + 长度造切片
    let s = unsafe { std::slice::from_raw_parts(p.add(1), 2) };
    println!("{s:?}"); // 输出: [20, 30]
}
```

`add`/`sub` 的单位是**元素个数**（不是字节），越过原分配对象的范围（超过末尾一个位置）就是 UB——**不是等你读取时才算**，指针运算本身就越界了。字节单位用 `byte_add`；包装算术（不检查界）用 `wrapping_add`。

`from_raw_parts` 的前置条件很多：指针非空、对齐、指向 `len * size_of::<T>()` 字节的有效已初始化内存、不超过 `isize::MAX` 字节、生命周期由你保证。违反任意一条都是 UB。

### 调用 unsafe 函数或方法（Calling an Unsafe Function or Method）

`unsafe fn` 在签名里声明"调用者必须满足某些前置条件"。调用它需要 `unsafe` 块：

```rust
/// # Safety
/// `idx` 必须小于 `s.len()`。
unsafe fn read_at(s: &[i32], idx: usize) -> i32 {
    // 2024 edition：unsafe fn 的函数体里也要再写 unsafe 块
    unsafe { *s.as_ptr().add(idx) }
}

fn main() {
    let arr = [10, 20, 30, 40];
    // SAFETY: 2 < arr.len()
    let v = unsafe { read_at(&arr, 2) };
    println!("{v}"); // 输出: 30
}
```

不加 `unsafe` 调用：

```rust,compile_fail,E0133
unsafe fn f() {}
fn main() {
    f();
}
```

```text
error[E0133]: call to unsafe function `f` is unsafe and requires unsafe block
 --> e0133unsafefn.rs:2:13
  |
2 | fn main() { f(); }
  |             ^^^ call to unsafe function
  = note: consult the function's documentation for information on how to avoid undefined behavior
```

#### 2024 edition：`unsafe_op_in_unsafe_fn`

2021 及以前，`unsafe fn` 的整个函数体**隐式**是 unsafe 块。2024 起这个 lint 默认为 warn：函数体里的 unsafe 操作必须再包一层显式 `unsafe {}`，让"危险点"一目了然：

```text
warning[E0133]: dereference of raw pointer is unsafe and requires unsafe block
 --> unsafeop.rs:1:40
  |
1 | unsafe fn read(p: *const i32) -> i32 { *p }
  |                                        ^^ dereference of raw pointer
note: an unsafe function restricts its caller, but its body is safe by default
  = note: `#[warn(unsafe_op_in_unsafe_fn)]` (part of `#[warn(rust_2024_compatibility)]`) on by default
```

两个 unsafe 含义不同，这是它们要分开的原因：

- `unsafe fn`：**对调用者的要求**（契约），写在文档 `# Safety` 里；
- `unsafe { }`：**对编译器的担保**（我已满足要求）。

> 🛠️ 社区实践：每个 `unsafe` 块前写一行 `// SAFETY: ...` 注释，说明**为什么**前置条件成立。打开 clippy 的 `undocumented_unsafe_blocks`（restriction 组）强制这一点；每个 `unsafe fn` 在文档里写 `# Safety` 小节（`clippy::missing_safety_doc` 默认开启）。

#### 创建 unsafe 代码的安全抽象（Creating a Safe Abstraction over Unsafe Code）

把 unsafe 包在安全函数里，是 Rust 标准库的日常。官方的例子是 `split_at_mut`：把一个可变切片分成两个**不重叠**的可变切片。纯安全写法过不了借用检查器——它看不出两段不重叠：

```rust,compile_fail,E0499
fn split(s: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    (&mut s[..mid], &mut s[mid..])
}
fn main() {}
```

```text
error[E0499]: cannot borrow `*s` as mutable more than once at a time
 --> e0499.rs:1:88
  |
1 | fn split(s: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) { (&mut s[..mid], &mut s[mid..]) }
  |             -                                                     ---------------------^--------
  |             |                                                     |     |              |
  |             |                                                     |     |              second mutable borrow occurs here
  |             |                                                     |     first mutable borrow occurs here
  |             let's call the lifetime of this reference `'1`        returning this value requires that `*s` is borrowed for `'1`
  = help: use `.split_at_mut(position)` to obtain two mutable non-overlapping sub-slices
```

用 unsafe 实现，**对外 API 是安全的**，不变量在进入 unsafe 之前用 `assert!` 守住：

```rust
use std::slice;

fn my_split_at_mut<T>(s: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = s.len();
    let ptr = s.as_mut_ptr();
    assert!(mid <= len, "mid ({mid}) 越界，len = {len}");
    // SAFETY: [0, mid) 与 [mid, len) 不重叠，且都在原切片内；
    // 返回值的生命周期绑定在 `s` 上，调用者不能同时再用 `s`。
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

fn main() {
    let mut v = vec![1, 2, 3, 4, 5, 6];
    let (a, b) = my_split_at_mut(&mut v, 2);
    a[0] = 100;
    b[0] = 300;
    println!("{a:?} {b:?}"); // 输出: [100, 2] [300, 4, 5, 6]
    println!("{v:?}");       // 输出: [100, 2, 300, 4, 5, 6]
}
```

删掉 `assert!` 再传 `99` 就是 UB。普通运行可能"看起来正常"，这正是 UB 阴险的地方。完整程序（含越界 `catch_unwind` 演示、带 `MaybeUninit` 与 `Drop` 的 `ArrayStack`）见 `c20_safe_wrapper`。

> ⚠️ 坑：**"安全抽象"的健全性（soundness）**意味着：无论调用者怎么用你的**安全** API，都不可能触发 UB。只要有一种安全调用序列能触发 UB，你的 API 就是 *unsound*，哪怕"正常用法"没事。这是 Rust 社区对库的硬标准。

#### 使用 `extern` 函数调用外部代码（Using `extern` Functions to Call External Code）

`extern "C"` 声明外部（这里是 C ABI）的函数。**2024 edition 起外部块必须写成 `unsafe extern`**，并且块里每个条目可以标 `safe` 或 `unsafe`：

```rust
use std::ffi::{CStr, CString, c_char, c_int};

unsafe extern "C" {
    // safe：声明者担保"任何 c_int 入参都不会引发内存安全问题"
    pub safe fn abs(x: c_int) -> c_int;
    // 默认（等同 unsafe）：调用者要保证指针有效、以 \0 结尾
    pub unsafe fn strlen(s: *const c_char) -> usize;
}

fn main() {
    println!("{}", abs(-42)); // 输出: 42   ← safe 声明，不需要 unsafe 块

    let c = CString::new("你好 Rust").unwrap();
    let n = unsafe { strlen(c.as_ptr()) };
    println!("{n}"); // 输出: 11   （UTF-8 字节数；字符数是 7）

    // 回到 Rust 字符串
    let back: &CStr = unsafe { CStr::from_ptr(c.as_ptr()) };
    println!("{:?}", back.to_str()); // 输出: Ok("你好 Rust")
    println!("{:?}", c"literal");    // 输出: "literal"   （C 字符串字面量，1.77+）
}
```

要点：

- 不写 `unsafe` 的旧式 `extern "C" { ... }` 在 2024 是错误：`extern blocks must be unsafe`。
- 去掉 `safe` 关键字再直接 `abs(-3)`：

```rust,compile_fail,E0133
unsafe extern "C" {
    pub fn abs(x: i32) -> i32;
}
fn main() {
    abs(-3);
}
```

```text
error[E0133]: call to unsafe function `abs` is unsafe and requires unsafe block
```

- `CString`（拥有、末尾带 `\0`、内部不能有 `\0`）vs `CStr`（借用视图）≈ `String` vs `str`。`CString::new("a\0b")` 返回 `Err`。
- `c_int`、`c_char`、`c_void` 等在 `std::ffi`（早年在 `std::os::raw`）；用它们而不是 `i32`/`i8`，因为 C 的 `int` 在不同平台宽度不一定相同。

**把 Rust 函数传给 C 当回调**（`qsort` 要一个比较函数）：

```rust
use std::ffi::{c_int, c_void};
use std::mem::size_of;

unsafe extern "C" {
    pub unsafe fn qsort(
        base: *mut c_void,
        n: usize,
        size: usize,
        cmp: extern "C" fn(*const c_void, *const c_void) -> c_int,
    );
}

extern "C" fn cmp_i32(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: qsort 保证传来的是指向数组元素（i32）的有效指针
    let (a, b) = unsafe { (*(a as *const i32), *(b as *const i32)) };
    a.cmp(&b) as c_int
}

fn main() {
    let mut v = [5, 1, 4, 2, 3];
    unsafe { qsort(v.as_mut_ptr().cast(), v.len(), size_of::<i32>(), cmp_i32) };
    println!("{v:?}"); // 输出: [1, 2, 3, 4, 5]
}
```

> ⚠️ 坑：**panic 不能穿过 FFI 边界**。从 `extern "C"` 函数里 panic 展开到 C 一侧是 UB（1.81 起 `extern "C"` 函数 panic 会直接 abort；想让它安全地往外传要用 `extern "C-unwind"`）。回调里用 `std::panic::catch_unwind` 兜住，转成错误码。

#### 从其它语言调用 Rust 函数（Calling Rust Functions from Other Languages）

三要素：`extern "C"`（C 调用约定）、`#[unsafe(no_mangle)]`（符号名不被改写）、参数/返回值用 C 兼容类型。**2024 edition 里 `no_mangle` 必须写成 `#[unsafe(no_mangle)]`**，因为它能让两个符号重名，是 unsafe 的：

```rust,compile_fail
#[no_mangle]
pub extern "C" fn f() {}
fn main() {}
```

```text
error: unsafe attribute used without unsafe
 --> nomangle.rs:1:3
  |
1 | #[no_mangle]
  |   ^^^^^^^^^ usage of unsafe attribute
help: wrap the attribute in `unsafe(...)`
  |
1 | #[unsafe(no_mangle)]
  |   +++++++         +
```

下面是一份我在本机**真的编成静态库并让 C 程序链接**的例子（`rustc --edition 2024 --crate-type staticlib lib.rs`，再 `cc main.c libdemo.a`）：

```rust
use std::ffi::{CStr, c_char};

#[repr(C)] // 保证字段顺序/布局和 C 一致
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_add(a: i32, b: i32) -> i32 {
    a + b
}

#[unsafe(no_mangle)]
pub extern "C" fn point_norm(p: Point) -> f64 {
    (p.x * p.x + p.y * p.y).sqrt()
}

/// # Safety
/// `s` 必须是有效的、以 \0 结尾的 C 字符串（或空指针）。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn count_chars(s: *const c_char) -> usize {
    if s.is_null() {
        return 0;
    }
    let cstr = unsafe { CStr::from_ptr(s) };
    cstr.to_str().map(|s| s.chars().count()).unwrap_or(0)
}

fn main() {} // 真正做静态库时是 lib.rs，没有 main
```

对应的 C 侧（`main.c`）：

```c
#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
typedef struct { double x; double y; } Point;
int32_t rust_add(int32_t a, int32_t b);
double point_norm(Point p);
size_t count_chars(const char *s);
int main(void) {
    printf("rust_add(2,3) = %d\n", rust_add(2, 3));
    Point p = {3.0, 4.0};
    printf("norm = %.1f\n", point_norm(p));
    printf("chars = %zu\n", count_chars("你好 Rust"));
    return 0;
}
```

实际运行输出：

```text
rust_add(2,3) = 5
norm = 5.0
chars = 7
```

**`#[repr(C)]` 与默认布局**：Rust 默认布局不保证字段顺序，编译器可以重排来省空间。`c20_ffi` 里打印了对比：同样三个字段 `u8, u32, u8`，`repr(C)` 是 12 字节（按声明顺序加 padding），默认布局是 8 字节。凡是跨语言共享的结构体，都必须 `#[repr(C)]`；枚举要 `#[repr(C)]` 或 `#[repr(u8)]`/`#[repr(i32)]` 等指定底层整数。

#### iOS 开发者的实践笔记：Rust 给 Swift 用

你多半会遇到这条链路：**Rust 核心逻辑 → 编成静态库/XCFramework → Swift 调用**。

1. **目标三元组**：`aarch64-apple-ios`（真机）、`aarch64-apple-ios-sim`（M 系列 Mac 上的模拟器）、`x86_64-apple-ios`（Intel 模拟器）。本机是 Homebrew 装的 Rust（**没有 rustup**），不能 `rustup target add`；需要交叉编译标准库时，要么换用 rustup 安装，要么用 `-Zbuild-std`（nightly）。`[未验证]` Homebrew 版是否自带 iOS target 的标准库。
2. **`Cargo.toml`**：`[lib] crate-type = ["staticlib"]`（或 `["staticlib", "cdylib"]`）。
3. **生成头文件**：手写 C 头文件，或用 **cbindgen**（扫描你的 `extern "C"` 函数与 `#[repr(C)]` 类型生成 `.h`）。反方向——用 C 头文件生成 Rust 声明——用 **bindgen**。
4. **更高层的绑定生成**：
   - **UniFFI**（Mozilla）：用 Rust 写接口（宏或 UDL），自动生成 Swift/Kotlin/Python 绑定，支持 struct/enum/trait/async。iOS + Android 共享 Rust 核心的首选。
   - **swift-bridge**：Rust ↔ Swift 的绑定生成器，类似 `cxx` 的思路。
   - **cxx**：安全的 Rust ↔ C++ 互操作（桥接声明在 `#[cxx::bridge]` 里），适合 C++ 代码库。
   - **diplomat**、**flutter_rust_bridge**（Dart）等。
5. **打包**：`xcodebuild -create-xcframework -library libfoo.a -headers include/ -output Foo.xcframework`，然后 Swift Package 的 `binaryTarget` 引用。
6. **内存所有权**：谁分配谁释放。Rust 返回的 `CString::into_raw()` 指针必须通过 Rust 导出的 `free_string(ptr)`（内部 `CString::from_raw`）释放，**不能**用 C 的 `free`。

> 🛠️ 社区实践：真实项目极少手写裸 FFI。Mozilla（Firefox iOS 里的 application-services）用 UniFFI；1Password、Signal 的移动端也都是"Rust 核心 + 薄的平台绑定"。

### 访问或修改可变静态变量（Accessing or Modifying a Mutable Static Variable）

全局变量在 Rust 叫 **static**，生命周期是整个程序（`'static`）。不可变 static 是安全的；**可变 static**（`static mut`）任何读写都是 `unsafe`，因为多线程下就是数据竞争：

```rust
static HELLO_WORLD: &str = "Hello, world!";
static mut COUNTER: u32 = 0;

fn bump_counter() -> u32 {
    // SAFETY: 本程序单线程，没有别的线程访问 COUNTER。
    unsafe {
        let p = &raw mut COUNTER; // &raw mut：不创建 &mut 引用
        *p += 1;
        *p
    }
}

fn main() {
    println!("{HELLO_WORLD}"); // 输出: Hello, world!
    bump_counter();
    bump_counter();
    println!("{}", bump_counter()); // 输出: 3
}
```

2024 edition 把 **对 `static mut` 创建引用**（`&COUNTER` / `&mut COUNTER`，包括隐式引用如 `println!("{}", COUNTER)`）升级为 **deny 级 lint** `static_mut_refs`：

```rust,compile_fail
static mut C: u32 = 0;
fn main() {
    unsafe {
        let r = &C;
        println!("{r}");
    }
}
```

```text
error: creating a shared reference to mutable static
 --> staticmut.rs:2:30
  |
2 | fn main() { unsafe { let r = &C; println!("{r}"); } }
  |                              ^^ shared reference to mutable static
  = note: shared references to mutable statics are dangerous; it's undefined behavior if the static is mutated or if a mutable reference is created for it while the shared reference lives
  = note: `#[deny(static_mut_refs)]` (part of `#[deny(rust_2024_compatibility)]`) on by default
help: use `&raw const` instead to create a raw pointer
```

不加 `unsafe` 直接 `C += 1;`：E0133 `use of mutable static is unsafe and requires unsafe block`。

**现实建议：几乎总有比 `static mut` 更好的选择**：

| 需求 | 替代 |
|---|---|
| 全局计数器 | `static COUNT: AtomicUsize` |
| 全局可变状态 | `static STATE: Mutex<T>`（`Mutex::new` 是 `const fn`） |
| 一次性初始化的全局配置 | `static CFG: OnceLock<Config>` |
| 首次访问时才初始化 | `static X: LazyLock<T>`（1.80 稳定；以前 `once_cell` / `lazy_static`） |
| 线程局部 | `thread_local!` |

> 🧠 对比：iOS 的 `static var` 全局可变（Swift 6 才开始用并发检查严格限制），Rust 在语言层面就把"全局可变 = 数据竞争"摆在你面前。

### 实现 unsafe trait（Implementing an Unsafe Trait）

trait 的某些**性质**编译器无法检查（比如"该类型可以安全地跨线程移动"），这种 trait 声明为 `unsafe trait`，**实现它**需要 `unsafe impl`——意思是"实现者保证这些性质成立"。最著名的两个是 `Send` 和 `Sync`：

```rust
use std::ptr::NonNull;

struct MyBox<T> {
    ptr: NonNull<T>, // 含裸指针，所以编译器默认不认为它是 Send/Sync
}

// SAFETY: MyBox 独占其指向的数据，行为和 Box<T> 一样；T: Send 就够了
unsafe impl<T: Send> Send for MyBox<T> {}
unsafe impl<T: Sync> Sync for MyBox<T> {}

/// # Safety
/// 实现者保证：该类型的所有位模式都是合法值（可以被当字节读）。
unsafe trait PlainBytes {}
unsafe impl PlainBytes for u32 {}

fn as_bytes<T: PlainBytes>(t: &T) -> &[u8] {
    // SAFETY: T: PlainBytes 保证没有 padding / 非法位模式
    unsafe { std::slice::from_raw_parts(t as *const T as *const u8, size_of::<T>()) }
}

fn main() {
    println!("{:?}", as_bytes(&0x0102_0304u32)); // 输出: [4, 3, 2, 1]   （小端机器）
    let _ = std::mem::size_of::<MyBox<u8>>();
}
```

> 🛠️ 社区实践：`bytemuck`（`Pod`/`Zeroable` trait）和 `zerocopy` 就是把"可以安全按字节重解释"封装成 `unsafe trait` + `derive` 宏。需要"把结构体当字节"时用它们，别手写 `transmute`。

### 访问联合体的字段（Accessing Fields of a Union）

`union` 的所有字段共享同一块内存，类似 C 的 `union`。读字段是 `unsafe`（编译器不知道当前存的是哪个）。主要用途是与 C 互操作：

```rust
#[repr(C)]
union IntOrFloat {
    i: u32,
    f: f32,
}

fn main() {
    let u = IntOrFloat { f: 1.0 };
    println!("{:#010x}", unsafe { u.i });   // 输出: 0x3f800000
    println!("{:#010x}", 1.0f32.to_bits()); // 输出: 0x3f800000   ← 安全的等价写法
}
```

读错字段：

```rust,compile_fail,E0133
union U {
    i: u32,
    f: f32,
}
fn main() {
    let u = U { i: 1 };
    let x = u.f;
}
```

```text
error[E0133]: access to union field is unsafe and requires unsafe block
```

> 💡 小知识：写 union 字段是安全的（写不会产生非法值，除非字段含 `Drop` 类型，那要 `ManuallyDrop`）。日常 Rust 里"带标签的联合"是 enum，`union` 是给 FFI 用的。

### 其它 unsafe 工具箱

#### `MaybeUninit<T>`：延迟初始化

"我现在没有值，但我保证用之前会写好"。避免先放个默认值（有开销，或者类型根本没有默认值）：

```rust
use std::mem::MaybeUninit;

fn main() {
    let mut slots: [MaybeUninit<String>; 3] = [const { MaybeUninit::uninit() }; 3];
    for (i, slot) in slots.iter_mut().enumerate() {
        slot.write(format!("item{i}"));
    }
    // SAFETY: 三个都已 write
    let strs: [String; 3] = slots.map(|s| unsafe { s.assume_init() });
    println!("{strs:?}"); // 输出: ["item0", "item1", "item2"]
}
```

> ⚠️ 坑：**不要用 `mem::uninitialized()`**（已弃用且几乎总是 UB）；也不要把未初始化的内存当 `&T`。`MaybeUninit` **不会**自动 `drop` 内容：你要负责 `assume_init_drop()` 或把值读走，否则泄漏（`c20_safe_wrapper` 的 `ArrayStack::drop` 就在做这件事）。

#### `UnsafeCell<T>`：内部可变性的根

Rust 的规则是"`&T` 后面的东西不能被改"，而编译器据此做优化。`UnsafeCell<T>` 是**唯一**告诉编译器"这里 `&T` 后面也可能被改"的合法办法。`Cell`、`RefCell`、`Mutex`、`atomic` 全部建立在它之上。

```rust
use std::cell::UnsafeCell;

struct MyCell<T> {
    v: UnsafeCell<T>,
}
impl<T: Copy> MyCell<T> {
    fn new(v: T) -> Self {
        Self { v: UnsafeCell::new(v) }
    }
    fn get(&self) -> T {
        // SAFETY: MyCell 不是 Sync，且从不借出内部引用，所以不会有并发/别名
        unsafe { *self.v.get() }
    }
    fn set(&self, v: T) {
        unsafe { *self.v.get() = v }
    }
}

fn main() {
    let c = MyCell::new(1);
    c.set(c.get() + 41); // 注意：set 只需要 &self
    println!("{}", c.get()); // 输出: 42
}
```

#### `NonNull<T>`：非空且协变的裸指针

构建链表、树、自己的 `Vec` 时的标准选择：保证非空，从而 `Option<NonNull<T>>` 与裸指针**同大小**（空指针优化）。

```rust
use std::ptr::NonNull;

fn main() {
    let mut x = 7;
    let mut nn = NonNull::from(&mut x);
    unsafe { *nn.as_mut() += 1 };
    println!("{x}"); // 输出: 8
    println!("{}", size_of::<Option<NonNull<i32>>>()); // 输出: 8
}
```

#### `transmute`：最危险的类型转换

`mem::transmute::<A, B>(a)` 把 `a` 的**位**当作 `B` 重新解释。大小必须相同，其余一切你负责。**危险清单**：

1. 位模式对 `B` 非法（`bool`=3、`char`=0xD800、枚举判别式越界、引用为空）→ 立即 UB。
2. 改变引用的生命周期（`&'a T` → `&'static T`）：几乎总是错的。
3. `repr(Rust)` 的结构体布局不保证，两个"长得一样"的结构体之间 transmute 是 UB。
4. `Vec<T>` → `Vec<U>`：分配器按 `T` 的布局释放，即使大小相同也不是你想的那样。
5. `f32` ↔ `u32`：用不着，`to_bits`/`from_bits` 就是安全版本；rustc 会警告 `unnecessary_transmutes`。

```rust
#[derive(Debug)]
#[repr(u8)]
#[allow(dead_code)]
enum Color {
    Red = 0,
    Green = 1,
    Blue = 2,
}

fn main() {
    // 唯一"相对合理"的场景：把整数还原成 repr(u8) 枚举（前提：值必须合法！）
    let c: Color = unsafe { std::mem::transmute(1u8) };
    println!("{c:?}"); // 输出: Green    （若传 9u8 就是 UB）
}
```

> 🛠️ 社区实践：转换优先级：`as`（数值）→ `From/TryFrom` → `to_ne_bytes`/`from_bits` → `bytemuck::cast` → `transmute`。枚举 ↔ 整数用 `num_enum`、`strum` 或 `TryFrom`。

#### `Pin<P>` 简述

`Pin<&mut T>` 保证被指向的值**之后不会被移动**（地址稳定）。需要它的原因：自引用结构体（里面有指向自己另一个字段的指针）一旦移动，指针就悬垂。`async fn` 生成的状态机就是这种结构，所以 `Future::poll` 的签名是 `fn poll(self: Pin<&mut Self>, cx: ...)`。日常写 async 业务代码用不到手动 `Pin`；用到时用 `Box::pin(fut)` 或 `std::pin::pin!(fut)` 宏。详见 [第 17 章](ch17-async.md)。

#### Miri：用解释器抓 UB

**Miri** 是 Rust 的 MIR 解释器，在解释执行时检查 UB：越界访问、悬垂指针、未对齐读、未初始化读、违反 Stacked/Tree Borrows 别名规则、数据竞争。测 `unsafe` 代码的**首选**工具：

```text
rustup +nightly component add miri
cargo +nightly miri test
cargo +nightly miri run --bin c20_safe_wrapper
```

> ⚠️ 本机验证结果：这台机器的 Rust 是 Homebrew 安装，**没有 rustup**，`cargo miri` 不可用（`error: no such command: miri`），所以本书里没有 Miri 的真实输出。`[未验证]` 上述命令在你机器上的具体行为；想用的话请安装 rustup 版工具链。Miri 比普通执行慢 10~100 倍，跳过 FFI 与部分系统调用。

#### 其它检查手段

- `#![forbid(unsafe_code)]`：整个 crate 禁止 unsafe（纯安全库的好习惯）。
- `cargo geiger`：统计依赖树里有多少 unsafe。
- `cargo +nightly miri`、AddressSanitizer（`RUSTFLAGS="-Zsanitizer=address"`，nightly）、`loom`（并发模型检查）。
- `cargo careful`：用带额外断言的标准库跑测试。

---

## 20.2 高级 trait（Advanced Traits）

### 用关联类型指定占位类型（Specifying Placeholder Types in Trait Definitions with Associated Types）

关联类型（associated type）是 trait 里的"类型占位"，由实现者填写。标准库的 `Iterator` 就是：

```text
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}
```

**为什么不用泛型 `Iterator<T>`？** 泛型允许对**同一个类型**多次实现（`impl Iterator<u32> for Counter` 和 `impl Iterator<String> for Counter`），每次调用 `next` 都得标注是哪个。关联类型规定：**每个类型只能实现一次**，`Item` 唯一确定，调用方不用写。

| | 泛型参数 `trait Foo<T>` | 关联类型 `trait Foo { type T; }` |
|---|---|---|
| 同一类型可实现几次 | 多次（`From<A>`、`From<B>`） | 一次 |
| 调用方是否要指定 | 常要（`Into::<T>::into`） | 不用 |
| 典型例子 | `From<T>`、`Add<Rhs>`、`PartialEq<Rhs>` | `Iterator::Item`、`Deref::Target`、`Add::Output` |

```rust
use std::fmt::Debug;

trait Container {
    type Item; // 每个实现者只有一个 Item
    fn first(&self) -> Option<&Self::Item>;
}

struct Stack(Vec<i32>);
impl Container for Stack {
    type Item = i32;
    fn first(&self) -> Option<&i32> {
        self.0.first()
    }
}

fn show_first<C: Container>(c: &C) -> String
where
    C::Item: Debug, // 对关联类型加约束
{
    format!("{:?}", c.first())
}

fn main() {
    println!("{}", show_first(&Stack(vec![9, 8]))); // 输出: Some(9)
}
```

在 trait 约束里可以**固定**关联类型：`fn sum_all(it: impl Iterator<Item = i32>)`；`dyn Iterator<Item = i32>` 也必须写，否则 E0191：

```rust,compile_fail,E0191
trait C {
    type Item;
    fn first(&self) -> Option<Self::Item>;
}
fn f(_: &dyn C) {}
fn main() {}
```

```text
error[E0191]: the value of the associated type `Item` in `C` must be specified
 --> e0191.rs:2:14
  |
1 | trait C { type Item; fn first(&self) -> Option<Self::Item>; }
  |           --------- `Item` defined here
2 | fn f(_: &dyn C) {}
  |              ^
help: specify the associated type
  |
2 | fn f(_: &dyn C<Item = /* Type */>) {}
  |               +++++++++++++++++++
```

> 🧠 对比：Swift 的 `associatedtype`，用法几乎一致。Swift 的 `some Collection<Int>`（主要关联类型）对应 Rust 的 `impl Iterator<Item = i32>`。

> 💡 小知识：关联常量也存在：`trait Shape { const SIDES: u32; }`；还有**泛型关联类型**（GAT，1.65 稳定）`type Item<'a> where Self: 'a;`，用来写"借用迭代器"（lending iterator）。

### 默认泛型类型参数和运算符重载（Default Generic Type Parameters and Operator Overloading）

声明泛型参数时可以带默认值：`trait Add<Rhs = Self> { type Output; fn add(self, rhs: Rhs) -> Self::Output; }`。默认值让大多数情况（同类型相加）可以省略 `Rhs`。

#### 重载全表

Rust 不允许发明新运算符，但可以通过实现 `std::ops` / `std::cmp` 里的 trait 重载**已有**运算符：

| 运算符 | trait | 方法 |
|---|---|---|
| `a + b` | `Add<Rhs=Self>` | `add(self, rhs)` |
| `a - b` | `Sub` | `sub` |
| `a * b` | `Mul` | `mul` |
| `a / b` | `Div` | `div` |
| `a % b` | `Rem` | `rem` |
| `-a` | `Neg` | `neg(self)` |
| `!a` | `Not` | `not(self)` |
| `a & b`、`a \| b`、`a ^ b` | `BitAnd`、`BitOr`、`BitXor` | `bitand`、`bitor`、`bitxor` |
| `a << b`、`a >> b` | `Shl`、`Shr` | `shl`、`shr` |
| `a += b`（以及 `-= *= /= %= &= \|= ^= <<= >>=`） | `AddAssign`、`SubAssign` ... | `add_assign(&mut self, rhs)` |
| `a[i]`（读） | `Index<Idx>` | `index(&self, idx) -> &Output` |
| `a[i] = v`（写） | `IndexMut<Idx>` | `index_mut(&mut self, idx) -> &mut Output` |
| `a == b`、`a != b` | `PartialEq<Rhs=Self>` | `eq`（`ne` 有默认实现） |
| `a < b`、`<= > >=` | `PartialOrd<Rhs=Self>` | `partial_cmp` |
| `*a` | `Deref` / `DerefMut` | `deref` / `deref_mut` |
| `a(args)` | `Fn` / `FnMut` / `FnOnce` | 编译器内置，**稳定版不能手写实现** |
| `drop` | `Drop` | `drop(&mut self)` |
| `a..b` 等 | 不可重载，是 `Range` 类型的语法糖 | — |
| `&&`、`\|\|`、`=`、`?` | 不可重载（`?` 通过 `Try` trait，在稳定版里不能自实现） | — |

```rust
use std::cmp::Ordering;
use std::ops::{Add, AddAssign, Index, IndexMut, Mul, Neg, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct V2 {
    x: f64,
    y: f64,
}

impl Add for V2 {
    type Output = V2;
    fn add(self, o: V2) -> V2 {
        V2 { x: self.x + o.x, y: self.y + o.y }
    }
}
impl Sub for V2 {
    type Output = V2;
    fn sub(self, o: V2) -> V2 {
        V2 { x: self.x - o.x, y: self.y - o.y }
    }
}
impl Mul<f64> for V2 {
    // Rhs 不是 Self：向量 * 标量
    type Output = V2;
    fn mul(self, k: f64) -> V2 {
        V2 { x: self.x * k, y: self.y * k }
    }
}
impl Mul<V2> for f64 {
    // 反过来：标量 * 向量。给外部类型 f64 实现，但 V2 是本地类型，不违反孤儿规则
    type Output = V2;
    fn mul(self, v: V2) -> V2 {
        v * self
    }
}
impl Neg for V2 {
    type Output = V2;
    fn neg(self) -> V2 {
        V2 { x: -self.x, y: -self.y }
    }
}
impl AddAssign for V2 {
    fn add_assign(&mut self, o: V2) {
        self.x += o.x;
        self.y += o.y;
    }
}
// 引用版本：避免为了相加而 clone / 移动
impl Add for &V2 {
    type Output = V2;
    fn add(self, o: &V2) -> V2 {
        *self + *o
    }
}

// 默认类型参数 Add<Rhs = Self> 的价值：自定义 Rhs
#[derive(Debug)]
struct Millimeters(u32);
struct Meters(u32);
impl Add<Meters> for Millimeters {
    type Output = Millimeters;
    fn add(self, o: Meters) -> Millimeters {
        Millimeters(self.0 + o.0 * 1000)
    }
}

struct Grid {
    w: usize,
    cells: Vec<char>,
}
impl Index<(usize, usize)> for Grid {
    type Output = char;
    fn index(&self, (r, c): (usize, usize)) -> &char {
        &self.cells[r * self.w + c]
    }
}
impl IndexMut<(usize, usize)> for Grid {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut char {
        &mut self.cells[r * self.w + c]
    }
}

// 手写 PartialEq / PartialOrd：按版本号比较，忽略 build 字段
struct Version {
    major: u32,
    minor: u32,
    #[allow(dead_code)]
    build: u32,
}
impl PartialEq for Version {
    fn eq(&self, o: &Self) -> bool {
        self.major == o.major && self.minor == o.minor
    }
}
impl PartialOrd for Version {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.major.cmp(&o.major).then(self.minor.cmp(&o.minor)))
    }
}

fn main() {
    let a = V2 { x: 1.0, y: 2.0 };
    let b = V2 { x: 3.0, y: 4.0 };
    println!("{:?}", a + b);           // 输出: V2 { x: 4.0, y: 6.0 }
    println!("{:?}", b - a);           // 输出: V2 { x: 2.0, y: 2.0 }
    println!("{:?}", a * 3.0);         // 输出: V2 { x: 3.0, y: 6.0 }
    println!("{:?}", 3.0 * a);         // 输出: V2 { x: 3.0, y: 6.0 }
    println!("{:?}", -a);              // 输出: V2 { x: -1.0, y: -2.0 }
    let sum_ref = &a + &b;
    println!("{sum_ref:?}");           // 输出: V2 { x: 4.0, y: 6.0 }
    let mut c = V2::default();
    c += a;
    c += b;
    println!("{}", c == a + b);        // 输出: true

    println!("{:?}", Millimeters(500) + Meters(2)); // 输出: Millimeters(2500)

    let mut g = Grid { w: 3, cells: vec!['.'; 9] };
    g[(1, 2)] = '#';
    println!("{} {}", g[(1, 2)], g[(0, 0)]); // 输出: # .

    let v1 = Version { major: 1, minor: 2, build: 100 };
    let v2 = Version { major: 1, minor: 2, build: 999 };
    let v3 = Version { major: 1, minor: 10, build: 1 };
    println!("{} {} {}", v1 == v2, v1 < v3, v3 >= v2); // 输出: true true true
}
```

忘了实现时的错误：

```rust,compile_fail,E0369
struct M(u32);
fn main() {
    let _ = M(1) + M(2);
}
```

```text
error[E0369]: cannot add `M` to `M`
 --> e0599ops.rs:2:26
  |
2 | fn main() { let _ = M(1) + M(2); }
  |                     ---- ^ ---- M
  |                     |
  |                     M
note: an implementation of `Add` might be missing for `M`
 --> e0599ops.rs:1:1
  |
1 | struct M(u32);
  | ^^^^^^^^ must implement `Add`
```

> ⚠️ 坑：**运算符会消耗操作数**。`a + b` 对非 `Copy` 类型会移动 `a` 和 `b`；为了让 `&a + &b` 可用，要给引用类型也实现一遍（上面的 `impl Add for &V2`）。标准库的 `String + &str` 就是移动左边、借用右边。
>
> ⚠️ 坑：`PartialEq` 与 `PartialOrd` 要**一致**（`a == b` 当且仅当 `partial_cmp == Some(Equal)`）。上面 `Version` 的例子两者都忽略 `build`，所以一致。

> 🛠️ 社区实践：为数值型 newtype 写 10 个运算符 impl 很枯燥，用 `derive_more`（`#[derive(Add, Sub, Mul, Neg, AddAssign)]`）。数学库 `glam`、`nalgebra`、`cgmath` 已经全部实现好了。

> 🧠 对比：Swift 允许**自定义新运算符**（`infix operator ***`），Rust 不行；Swift 的 `Equatable`/`Comparable`/`Numeric` 等协议对应 Rust 的 `Eq`/`Ord`/`std::ops::*`。

### 完全限定语法消除歧义（Fully Qualified Syntax for Disambiguation: Calling Methods with the Same Name）

当一个类型实现了多个带**同名方法**的 trait，或类型自己也有同名固有方法时，要告诉编译器你想调哪个：

```rust
trait Pilot {
    fn fly(&self) -> String;
}
trait Wizard {
    fn fly(&self) -> String;
}
struct Human;

impl Pilot for Human {
    fn fly(&self) -> String { "机长广播：这里是机长".into() }
}
impl Wizard for Human {
    fn fly(&self) -> String { "上升！".into() }
}
impl Human {
    fn fly(&self) -> String { "*疯狂挥手臂*".into() }
}

fn main() {
    let h = Human;
    println!("{}", h.fly());                    // 输出: *疯狂挥手臂*      ← 固有方法优先
    println!("{}", Pilot::fly(&h));             // 输出: 机长广播：这里是机长
    println!("{}", <Human as Wizard>::fly(&h)); // 输出: 上升！
}
```

没有固有方法时直接 `h.fly()` 就是歧义：

```rust,compile_fail,E0034
trait A { fn fly(&self); }
trait B { fn fly(&self); }
struct H;
impl A for H { fn fly(&self) {} }
impl B for H { fn fly(&self) {} }
fn main() {
    H.fly();
}
```

```text
error[E0034]: multiple applicable items in scope
 --> e0034.rs:3:15
  |
3 | fn main() { H.fly(); }
  |               ^^^ multiple `fly` found
note: candidate #1 is defined in an impl of the trait `A` for the type `H`
note: candidate #2 is defined in an impl of the trait `B` for the type `H`
help: disambiguate the method for candidate #1
  |
3 - fn main() { H.fly(); }
3 + fn main() { A::fly(&H); }
```

**没有 `self` 的关联函数**，只能用完全限定语法，因为编译器没有 `self` 的类型可推：

```rust
trait Animal {
    fn baby_name() -> String;
}
struct Dog;
impl Dog {
    fn baby_name() -> String { "Spot".into() }
}
impl Animal for Dog {
    fn baby_name() -> String { "puppy".into() }
}

fn main() {
    println!("{}", Dog::baby_name());            // 输出: Spot
    // println!("{}", Animal::baby_name());      // ← 编译错误：不知道是哪个类型
    println!("{}", <Dog as Animal>::baby_name()); // 输出: puppy
}
```

通用形式：`<Type as Trait>::function(receiver_if_method, next_arg, ...)`。

> 🔍 想不起名字时：这叫 **UFCS**（Uniform Function Call Syntax，统一函数调用语法）的 Rust 版本；`Trait::method(&x)`、`<T as Trait>::method(&x)`、`Type::method(&x)` 都属于这一族。`<T as Trait>::Assoc` 也用来指定关联类型来自哪个 trait（比如 `<I as Iterator>::Item`）。

### 用 supertrait 要求另一个 trait 的功能（Using Supertraits to Require One Trait's Functionality Within Another Trait）

`trait B: A` 表示"实现 B 的类型必须先实现 A"，于是 B 的默认方法里可以直接用 A 的方法：

```rust
use std::fmt;

trait OutlinePrint: fmt::Display {
    fn outline_print(&self) {
        let s = self.to_string(); // 能用 to_string，是因为 supertrait 有 Display
        let len = s.chars().count();
        println!("{}", "*".repeat(len + 4));
        println!("* {s} *");
        println!("{}", "*".repeat(len + 4));
    }
}

struct P(i32, i32);
impl fmt::Display for P {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.0, self.1)
    }
}
impl OutlinePrint for P {}

fn main() {
    P(1, 3).outline_print();
    // 输出: **********
    // 输出: * (1, 3) *
    // 输出: **********
}
```

删掉 `impl fmt::Display for P`，编译器报 E0277：`P` doesn't implement `std::fmt::Display`。

> 🧠 对比：Swift 的 `protocol B: A`（协议继承）。Rust 的 supertrait 不是"继承实现"，只是"附加约束"；上面 1.86 起还能做 trait 对象向上转型，见 [第 18 章](ch18-oop.md)。

### 用 newtype 模式在外部类型上实现外部 trait（Using the Newtype Pattern to Implement External Traits on External Types）

**孤儿规则（orphan rule）**：只有当 trait 或类型**至少一个是本 crate 的**，才能写 `impl Trait for Type`。想给 `Vec<String>` 实现 `Display`（两者都是外来的）就违反：

```rust,compile_fail,E0117
use std::fmt;
impl fmt::Display for Vec<String> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "x")
    }
}
fn main() {}
```

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
 --> e0117.rs:2:1
  |
2 | impl fmt::Display for Vec<String> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "x") } }
  | ^^^^^^^^^^^^^^^^^^^^^^-----------
  |                       |
  |                       `Vec` is not defined in the current crate
  = note: impl doesn't have any local type before any uncovered type parameters
  = note: for more information see https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules
  = note: define and implement a trait or new type instead
```

解法：包一层**元组结构体**（newtype）。它是本 crate 的新类型，`impl` 随便写；包装是**零成本**的（编译后就是内部类型）：

```rust
use std::fmt;
use std::ops::{Deref, DerefMut};

struct Wrapper(Vec<String>);

impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

// 想让 Wrapper "表现得像" Vec<String>，可实现 Deref：
impl Deref for Wrapper {
    type Target = Vec<String>;
    fn deref(&self) -> &Vec<String> { &self.0 }
}
impl DerefMut for Wrapper {
    fn deref_mut(&mut self) -> &mut Vec<String> { &mut self.0 }
}

fn main() {
    let mut w = Wrapper(vec!["hello".into(), "world".into()]);
    println!("w = {w}");                    // 输出: w = [hello, world]
    w.push("!".into());                     // DerefMut：直接用 Vec 的方法
    println!("{} {w}", w.len());            // 输出: 3 [hello, world, !]
}
```

> ⚠️ 坑：newtype 的缺点是被包类型的方法**不会自动出现**。要么手写转发，要么 `Deref`（只在"这个新类型确实是个智能指针/包装"时用；模仿继承是反模式，见 [第 18 章](ch18-oop.md)），要么 `derive_more` / `delegate`。

---

## 20.3 高级类型（Advanced Types）

### 用 newtype 模式保证类型安全与抽象（Using the Newtype Pattern for Type Safety and Abstraction）

newtype 的五种用途：

1. **区分语义相同、含义不同的值**（`UserId(u64)` vs `OrderId(u64)`，不会传错）；
2. **给单位加类型**（`Meters(f64)` vs `Seconds(f64)`）；
3. **绕孤儿规则**（上节）；
4. **隐藏实现**：公开 API 返回 `Handle`，内部是 `HashMap<u32, Box<..>>`；
5. **约束不变量**：`NonEmptyString`、`Percentage(u8)`（构造时校验）。

```rust
struct UserId(u64);
struct OrderId(u64);

fn lookup_user(id: UserId) -> String {
    format!("user#{}", id.0)
}

fn main() {
    println!("{}", lookup_user(UserId(7))); // 输出: user#7
    // lookup_user(OrderId(7));  // ← E0308：newtype 区分了它们
    let _ = OrderId(1).0;
}
```

> 🧠 对比：Swift 里用 `struct UserID { let raw: Int }` 或 `typealias`（后者只是别名，没类型安全）——同一个取舍。

### 用类型别名创建类型同义词（Creating Type Synonyms with Type Aliases）

`type Name = ExistingType;` 起**别名**，编译器视二者完全同一，**不提供类型安全**：

| | `type Km = f64;` | `struct Km(f64);` |
|---|---|---|
| 与原类型互通 | 完全等同，可互相赋值 | 不同类型，需显式转换 |
| 可单独 `impl Trait` | ❌ 实际是在给 `f64` 实现 | ✅ |
| 目的 | 缩短长类型、提升可读性 | 类型安全、封装 |
| 零成本 | ✅ | ✅ |

```rust
type Km = f64; // 别名：Km 就是 f64
type Thunk = Box<dyn Fn() -> String + Send + 'static>; // 长类型起短名
type Res<T> = std::result::Result<T, std::num::ParseIntError>; // 带泛型的别名；io::Result<T> 就这么来的

fn make_thunk(s: &str) -> Thunk {
    let s = s.to_string();
    Box::new(move || format!("thunk({s})"))
}

fn parse(s: &str) -> Res<i32> {
    s.parse()
}

fn main() {
    let d: Km = 3.5;
    let plain: f64 = d; // 别名没有类型安全可言
    println!("{plain}");                                 // 输出: 3.5
    println!("{}", make_thunk("x")());                   // 输出: thunk(x)
    println!("{:?} {}", parse("12"), parse("zz").is_err()); // 输出: Ok(12) true
}
```

标准库的经典别名：`std::io::Result<T> = Result<T, io::Error>`、`std::fmt::Result = Result<(), fmt::Error>`。

### 永不返回的 never 类型（The Never Type that Never Returns）

`!`（读作 "never"）是**没有值**的类型，表示"这个表达式永远不会产生值"。永不返回的东西类型都是 `!`：`return`、`break`、`continue`、`panic!`、`loop {}`（没有 break）、`std::process::exit`、`unimplemented!`/`todo!`/`unreachable!`。

`!` 可以**强制转换成任何类型**，所以下面这个 `match` 的分支类型才能统一：

```rust
fn parse_or_skip(items: &[&str]) -> Vec<u32> {
    let mut out = vec![];
    for s in items {
        let n: u32 = match s.parse() {
            Ok(n) => n,          // u32
            Err(_) => continue,  // `!`，可强转成 u32
        };
        out.push(n);
    }
    out
}

fn bar() -> ! {
    panic!("永远不返回")
}

fn first_or_die(v: &[i32]) -> i32 {
    match v.first() {
        Some(x) => *x,
        None => bar(), // i32 与 `!` 统一为 i32
    }
}

fn main() {
    println!("{:?}", parse_or_skip(&["1", "x", "3"])); // 输出: [1, 3]
    println!("{}", first_or_die(&[5]));               // 输出: 5
}
```

`Option::unwrap` 的实现里也是这样：`None => panic!(...)`。

> 💡 小知识：稳定版里只能把 `!` 用在**函数返回类型**位置（`fn f() -> !`）。把 `!` 当普通类型（`Result<T, !>`）仍是 nightly 特性。稳定版的替身是 `std::convert::Infallible`（没有变体的空枚举）。基于它，`Result<u8, Infallible>` 的 `Err` 不可能出现，`let Ok(v) = r;` 因此是**不可反驳**的合法写法：
>
> ```rust
> use std::convert::Infallible;
>
> fn never_fails() -> Result<u8, Infallible> {
>     Ok(7)
> }
>
> fn main() {
>     let Ok(v) = never_fails();
>     println!("{v}"); // 输出: 7
> }
> ```

> 🧠 对比：Swift 的 `Never`（`fatalError()` 的返回类型）和 Rust 的 `!` 是同一个概念；Swift 的 `Never` 是个空 enum，Rust 里 `!` 是内建类型、`Infallible` 是"稳定版里的空枚举"。

### 动态大小类型和 `Sized` trait（Dynamically Sized Types and the `Sized` Trait）

**DST**（dynamically sized type，也叫 unsized type）：编译期不知道大小的类型。三个：`str`、`[T]`、`dyn Trait`。因为大小未知，它们**不能**直接放在局部变量、函数参数、返回值里，只能放在**指针后面**——这个指针是**胖指针**（数据地址 + 附加元数据：切片/`str` 是长度，`dyn` 是 vtable）。

```rust,compile_fail,E0277
fn main() {
    let s: str = *"abc";
}
```

```text
error[E0277]: the size for values of type `str` cannot be known at compilation time
 --> e0277sized.rs:1:17
  |
1 | fn main() { let s: str = *"abc"; }
  |                 ^ doesn't have a size known at compile-time
  = help: the trait `Sized` is not implemented for `str`
  = note: all local variables must have a statically known size
help: consider borrowing here
  |
1 | fn main() { let s: &str = *"abc"; }
  |                    +
```

**`Sized` trait**：编译器自动给所有编译期可知大小的类型实现。**每个泛型参数默认带隐式 `T: Sized`**：

```text
fn generic<T>(t: T) {}          // 实际是 fn generic<T: Sized>(t: T)
fn generic<T: ?Sized>(t: &T) {} // 放宽：T 可以是 str / [i32] / dyn Trait
```

`?Sized` 只能这么写（"可能是也可能不是 Sized"），而且因为值本身没有固定大小，参数必须放在指针后面（`&T`、`Box<T>`、`Rc<T>`）：

```rust
use std::fmt::Debug;
use std::rc::Rc;

fn print_it<T: ?Sized + Debug>(t: &T) {
    println!("{t:?}（size_of_val = {}）", size_of_val(t));
}

fn main() {
    print_it("hello");          // T = str       输出: "hello"（size_of_val = 5）
    print_it(&[1, 2, 3][..]);   // T = [i32]     输出: [1, 2, 3]（size_of_val = 12）
    print_it(&42u64);           // T = u64       输出: 42（size_of_val = 8）

    let rc: Rc<str> = Rc::from("shared str");
    println!("{rc} {}", size_of::<Rc<str>>()); // 输出: shared str 16   ← 胖指针
    let bs: Box<[i32]> = vec![1, 2, 3].into_boxed_slice();
    println!("{bs:?} {}", size_of::<Box<[i32]>>()); // 输出: [1, 2, 3] 16
}
```

> 🛠️ 社区实践：`Box<str>`、`Rc<str>`、`Arc<[T]>`、`Box<[T]>` 比 `String`/`Vec<T>` 少存一个 `capacity` 字段（16 字节 vs 24 字节），不需要再增长的**只读**数据用它们更省内存，克隆 `Rc<str>` 也比克隆 `String` 便宜得多。大量重复字符串时，字符串驻留（`string-interner`）更进一步。

> 💡 小知识：`impl<T: ?Sized> Trait for T` 这类"覆盖所有类型包括 DST"的写法在标准库里很常见（如 `impl<T: ?Sized + Display> Display for &T`）。

---

## 20.4 高级函数与闭包（Advanced Functions and Closures）

### 函数指针（Function Pointers）

函数名可以当值传递，类型是 **`fn(参数) -> 返回`**（小写 `fn`，是**类型**）。注意与闭包 trait `Fn`（大写，是 **trait**）区分：

```rust
fn add_one(x: i32) -> i32 {
    x + 1
}

fn apply_twice(f: fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

fn apply_gen<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(x)
}

fn pick(neg: bool) -> fn(i32) -> i32 {
    fn negate(x: i32) -> i32 {
        -x
    }
    if neg { negate } else { add_one }
}

fn main() {
    println!("{}", apply_twice(add_one, 3));      // 输出: 5
    println!("{}", apply_gen(|x| x * 10, 3));     // 输出: 30
    // 不捕获环境的闭包可以自动转成 fn 指针
    println!("{}", apply_twice(|x| x * 2, 3));    // 输出: 12
    println!("{} {}", pick(true)(5), pick(false)(5)); // 输出: -5 6
}
```

**`fn` 指针实现了 `Fn`、`FnMut`、`FnOnce` 三个 trait**，所以任何要求闭包的地方都能传函数指针；反过来只有**不捕获**变量的闭包能转成 `fn`：

```rust,compile_fail,E0308
fn ap(f: fn(i32) -> i32) -> i32 {
    f(1)
}
fn main() {
    let k = 3;
    ap(|x| x + k);
}
```

```text
error[E0308]: mismatched types
```

经验：**参数优先写泛型 `F: Fn(..)`**（能接受闭包和函数）；只有对接 **C 代码**（没有闭包的概念，回调必须是 `extern "C" fn`）或需要存成统一类型且不想装箱时才用 `fn` 指针。

#### 枚举变体构造器、元组结构体构造器也是函数

`Status::Value` 是 `fn(u32) -> Status`，`Meters` 是 `fn(f64) -> Meters`，都可以直接传给 `map`：

```rust
#[derive(Debug)]
#[allow(dead_code)]
enum Status {
    Value(u32),
    Stop,
}
#[derive(Debug)]
#[allow(dead_code)]
struct Meters(f64);

fn main() {
    let v: Vec<Status> = (1..=3).map(Status::Value).collect();
    println!("{v:?}"); // 输出: [Value(1), Value(2), Value(3)]
    let m: Vec<Meters> = [1.5, 2.5].into_iter().map(Meters).collect();
    println!("{m:?}"); // 输出: [Meters(1.5), Meters(2.5)]
    // 方法路径当函数传
    let strs: Vec<String> = [1, 2].iter().map(ToString::to_string).collect();
    println!("{strs:?}"); // 输出: ["1", "2"]
}
```

对比 `.map(|x| Status::Value(x))`，前者更短，clippy 的 `redundant_closure` lint 会提醒你简化。

### 返回闭包（Returning Closures）

闭包是**匿名类型**，没法直接写出它的名字；`fn f() -> Fn(i32) -> i32` 不行（trait 不是类型，E0782 要求 `dyn`/`impl`）。两个办法：

| 写法 | 含义 | 何时选 |
|---|---|---|
| `-> impl Fn(i32) -> i32` | 返回**一种**具体闭包类型，静态分派 | 默认选这个 |
| `-> Box<dyn Fn(i32) -> i32>` | 堆分配，可在运行期返回**不同**闭包 | 分支返回不同闭包、存进集合 |

```rust
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn make_op(name: &str) -> Box<dyn Fn(i32, i32) -> i32> {
    match name {
        "add" => Box::new(|a, b| a + b),
        "mul" => Box::new(|a, b| a * b),
        _ => Box::new(|_, _| 0),
    }
}

// 有状态闭包：FnMut
fn make_counter() -> impl FnMut() -> u32 {
    let mut c = 0;
    move || {
        c += 1;
        c
    }
}

fn main() {
    let add5 = make_adder(5);
    println!("{}", add5(1)); // 输出: 6
    println!("{} {} {}", make_op("add")(3, 4), make_op("mul")(3, 4), make_op("?")(3, 4)); // 输出: 7 12 0
    let mut c = make_counter();
    println!("{} {} {}", c(), c(), c()); // 输出: 1 2 3
}
```

`impl Fn` 分支返回不同闭包会 E0308——因为每个闭包是**独一无二**的类型：

```rust,compile_fail,E0308
fn op(n: i32) -> impl Fn(i32) -> i32 {
    if n == 1 { move |x| x + n } else { move |x| x * n }
}
fn main() {
    op(1);
}
```

```text
error[E0308]: `if` and `else` have incompatible types
 --> e/e0308clos.rs:1:76
  |
1 | fn op(n: i32) -> impl Fn(i32) -> i32 { if n == 1 { move |x| x + n } else { move |x| x * n } }
  |                                                    --------------          ^^^^^^^^^^^^^^ expected closure, found a different closure
  |                                                    |
  |                                                    the expected closure
  |                                                    expected because of this
  |
  = note: no two closures, even if identical, have the same type
  = help: consider boxing your closure and/or using it as a trait object
```

> ⚠️ 坑：如果**两个闭包都不捕获**变量，它们会各自转成 `fn` 指针，if/else 反而**能**编译通过（本机验证）。捕获了环境才暴露问题，这种"有时行有时不行"很让人困惑。

返回的闭包忘了 `move`：

```rust,compile_fail,E0373
fn counter() -> impl FnMut() -> u32 {
    let mut c = 0;
    || { c += 1; c }
}
fn main() {}
```

```text
error[E0373]: closure may outlive the current function, but it borrows `c`, which is owned by the current function
 --> e0373.rs:1:54
  |
1 | fn counter() -> impl FnMut() -> u32 { let mut c = 0; || { c += 1; c } }
  |                                                      ^^   - `c` is borrowed here
  |                                                      |
  |                                                      may outlive borrowed value `c`
help: to force the closure to take ownership of `c` (and any other referenced variables), use the `move` keyword
  |
1 | fn counter() -> impl FnMut() -> u32 { let mut c = 0; move || { c += 1; c } }
  |                                                      ++++
```

#### 把闭包存进集合

```rust
type NamedOp<'a> = (&'a str, Box<dyn Fn(i32) -> i32>);

fn add_one(x: i32) -> i32 {
    x + 1
}
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn main() {
    let ops: Vec<NamedOp> = vec![
        ("加一", Box::new(add_one)),
        ("平方", Box::new(|x| x * x)),
        ("加5", Box::new(make_adder(5))),
    ];
    for (n, f) in &ops {
        println!("{n}(6) = {}", f(6));
    }
    // 输出: 加一(6) = 7
    // 输出: 平方(6) = 36
    // 输出: 加5(6) = 11
}
```

### `const fn`：编译期可求值的函数

`const fn` 可以在常量上下文（`const`、`static` 初始值、数组长度、`const {}` 块）里调用，同时仍是普通函数：

```rust
const fn square(n: u32) -> u32 {
    n * n
}

const SQ: u32 = square(12); // 编译期计算
static TABLE: [u32; 4] = [square(1), square(2), square(3), square(4)];
const _: () = assert!(square(3) == 9); // 编译期断言

fn main() {
    println!("{SQ} {TABLE:?}"); // 输出: 144 [1, 4, 9, 16]
}
```

在 `const` 里调用非 `const fn`：

```rust,compile_fail,E0015
fn f() -> u32 { 3 }
const X: u32 = f();
fn main() {}
```

```text
error[E0015]: cannot call non-const function `f` in constants
 --> e0015.rs:2:16
  |
2 | const X: u32 = f();
  |                ^^^
note: function `f` is not const
  = note: calls in constants are limited to constant functions, tuple structs and tuple variants
```

> 💡 小知识：`const fn` 能做的事一直在扩大——循环、`if`/`match`、可变局部变量、`&mut`（1.83）、trait 方法的 `const` 化在推进（nightly `const_trait_impl`）。`Vec::new()`、`String::new()`、`Mutex::new()`、`AtomicUsize::new()`、`Duration::from_secs` 都是 `const fn`，所以能写 `static M: Mutex<Vec<i32>> = Mutex::new(Vec::new());`。

---

## 20.5 属性与全局状态速查

### 常用属性速查表

| 属性 | 作用 | 例 |
|---|---|---|
| `#[derive(...)]` | 自动实现 trait | `#[derive(Debug, Clone, PartialEq)]` |
| `#[must_use]` | 忽略返回值时警告 | `#[must_use = "忽略结果会丢失计算"] fn f()` |
| `#[deprecated]` | 标记弃用，使用处警告 | `#[deprecated(since = "0.2.0", note = "改用 g")]` |
| `#[inline]` / `#[inline(always)]` / `#[inline(never)]` | 内联提示（跨 crate 内联需要） | `#[inline] fn tiny()` |
| `#[cold]` | 提示这个函数很少被调用 | 错误路径 |
| `#[cfg(...)]` / `cfg!(...)` / `#[cfg_attr(...)]` | 条件编译 | `#[cfg(target_os = "macos")]` |
| `#[allow]` / `#[warn]` / `#[deny]` / `#[forbid]` | 控制 lint 等级 | `#[allow(dead_code)]` |
| `#[expect(lint)]`（1.81） | 期望出现该 lint，没出现反而警告 | `#[expect(unused_variables)]` |
| `#[repr(C)]` / `#[repr(u8)]` / `#[repr(transparent)]` / `#[repr(packed)]` / `#[repr(align(N))]` | 内存布局 | FFI、枚举底层类型 |
| `#[non_exhaustive]` | 将来可能新增变体/字段 | 公共错误枚举 |
| `#[test]` / `#[should_panic]` / `#[ignore]` | 测试 | 第 11 章 |
| `#[macro_export]` / `#[macro_use]` | 宏导出 | [ch20-macros](ch20-macros.md) |
| `#[proc_macro]` / `#[proc_macro_derive]` / `#[proc_macro_attribute]` | 过程宏入口 | [ch20-macros](ch20-macros.md) |
| `#[unsafe(no_mangle)]` / `#[unsafe(export_name = "..")]` / `#[link(name = "..")]` | FFI 符号 | 本章 20.1 |
| `#[track_caller]` | panic 位置报调用者而不是本函数 | `unwrap` 就是 |
| `#[doc(hidden)]` / `#[doc = "..."]` | 文档控制 | |
| `#[global_allocator]` | 指定全局分配器 | `mimalloc`、`jemalloc` |
| `#![no_std]` / `#![no_main]` | 嵌入式 | |
| `#![forbid(unsafe_code)]` | crate 级禁用 unsafe | |

`#[attr]` 修饰**下一个**条目；`#![attr]`（带感叹号）修饰**所在的**条目（通常写在文件顶部，管整个 crate/模块）。

### `static` vs `const` vs 懒初始化

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, OnceLock};

// const：每个使用处都"内联一份"，没有固定地址
const MAX: usize = 3;
// static：整个程序一个地址，'static 生命周期；可变需要原子/锁
static COUNT: AtomicUsize = AtomicUsize::new(0);
// 懒初始化（1.80 起在 std）：第一次访问才执行
static CONFIG: LazyLock<Vec<u32>> = LazyLock::new(|| {
    println!("CONFIG 初始化中，只会打印一次");
    vec![1, 2, 3]
});
// OnceLock：运行时一次性设置
static NAME: OnceLock<String> = OnceLock::new();

fn main() {
    for i in 0..MAX {
        COUNT.fetch_add(i, Ordering::Relaxed);
    }
    println!("{}", COUNT.load(Ordering::Relaxed)); // 输出: 3
    println!("还没访问 CONFIG");                   // 输出: 还没访问 CONFIG
    println!("{:?}", *CONFIG);                    // 输出: CONFIG 初始化中，只会打印一次  然后: [1, 2, 3]
    println!("{}", CONFIG.len());                 // 输出: 3   （不再初始化）
    NAME.set("alice".into()).unwrap();
    println!("{} {}", NAME.get().unwrap(), NAME.set("bob".into()).is_err()); // 输出: alice true
}
```

| | `const` | `static` | `static` + `LazyLock`/`OnceLock` |
|---|---|---|---|
| 有固定内存地址 | 否（内联） | 是 | 是 |
| 初始值 | 编译期常量表达式 | 编译期常量表达式 | 运行期（首次访问/首次 set） |
| 可变 | 否 | 否（`static mut` 不推荐；用原子/锁） | 内部由 `OnceLock` 控制，只写一次 |
| 能用在模式里 | ✅ | ❌（E0530） | ❌ |
| 典型用途 | 魔法数字、数组长度、配置常量 | 全局计数、字符串表、单例 | 正则表达式编译、全局配置、日志器 |

> 🛠️ 社区实践：1.80 之前的惯例是 `lazy_static!` 宏或 `once_cell::sync::Lazy`。现在 `std::sync::LazyLock` / `OnceLock` 够用，新代码不必再引这两个 crate。**不要**用 `static mut` 存全局可变状态。

---

## 速查表

| 想做什么 | 写法/关键字 | 见哪一节 |
|---|---|---|
| 取裸指针 | `&raw const x`、`&raw mut x` | 20.1 裸指针 |
| 解引用裸指针 / 调 unsafe fn | `unsafe { *p }` / `unsafe { f() }` | 20.1 |
| 指针偏移 | `p.add(n)`、`p.sub(n)`、`offset_from` | 20.1 指针算术 |
| 从指针造切片 | `slice::from_raw_parts(_mut)(ptr, len)` | 20.1 |
| 不重叠地拆可变切片 | `split_at_mut`（标准库已有） | 20.1 安全抽象 |
| 调用 C 函数 | `unsafe extern "C" { pub safe fn f(); }` | 20.1 extern |
| 导出给 C 调用 | `#[unsafe(no_mangle)] pub extern "C" fn` | 20.1 |
| C 兼容布局 | `#[repr(C)]` | 20.1 |
| Rust ↔ C 字符串 | `CString::new` / `CStr::from_ptr` / `c"lit"` | 20.1 |
| 全局可变 | `static X: AtomicXxx / Mutex / OnceLock / LazyLock` | 20.5 |
| 不用初始化的槽位 | `MaybeUninit<T>` | 20.1 其它 |
| 内部可变性的底层 | `UnsafeCell<T>` | 20.1 其它 |
| 非空裸指针 | `NonNull<T>` | 20.1 其它 |
| 声明 unsafe 契约 | `unsafe trait` + `unsafe impl` | 20.1 |
| trait 里放类型占位 | `type Item;` | 20.2 |
| 重载 `+` `-` `*` `[]` `==` | `impl Add/Sub/Mul/Index/PartialEq` | 20.2 |
| 同名方法消歧义 | `<T as Trait>::method(&x)` | 20.2 |
| trait 依赖另一个 trait | `trait B: A` | 20.2 |
| 给外部类型实现外部 trait | newtype `struct W(Vec<T>)` | 20.2 |
| 类型同义词 / 新类型 | `type A = B;` / `struct A(B);` | 20.3 |
| 永不返回 | `-> !` | 20.3 |
| 接受 `str`/`[T]` | `T: ?Sized` + `&T` | 20.3 |
| 函数指针 | `fn(i32) -> i32` | 20.4 |
| 返回闭包 | `impl Fn(..)` / `Box<dyn Fn(..)>` | 20.4 |
| 编译期函数 | `const fn` | 20.4 |

## 常见编译错误

| 错误码 | 含义 | 最小触发 | 修复 |
|---|---|---|---|
| E0133 | unsafe 操作缺 `unsafe` | `*p`（裸指针）、`f()`（unsafe fn）、读 `static mut`、读 union 字段 | 包 `unsafe {}` 并写 `// SAFETY:` |
| 无 E 码 | `extern` 块不是 `unsafe`（2024） | `extern "C" { fn abs(x: i32) -> i32; }` | 改 `unsafe extern "C"` |
| 无 E 码 | `no_mangle` 没有 `unsafe(...)`（2024） | `#[no_mangle]` | `#[unsafe(no_mangle)]` |
| 无 E 码（deny lint `static_mut_refs`） | 对 `static mut` 取引用 | `&COUNTER` | `&raw const COUNTER` / 换原子或 Mutex |
| E0499 | 同时两个可变借用 | `(&mut s[..m], &mut s[m..])` | 用 `split_at_mut` |
| E0117 | 孤儿规则 | `impl Display for Vec<String>` | newtype |
| E0034 | 多个同名方法歧义 | `H.fly()` | `A::fly(&h)` / `<H as A>::fly(&h)` |
| E0191 | `dyn Trait` 缺关联类型 | `&dyn Container` | `&dyn Container<Item = T>` |
| E0369 | 没有对应运算符 | `M(1) + M(2)` | `impl Add for M` |
| E0277 | `str`/`[T]`/`dyn` 没有已知大小 | `let s: str = ...` | 用 `&str` / `Box<str>`；泛型加 `?Sized` |
| E0308 | `if/else` 两个闭包类型不同；fn 指针接捕获闭包 | `if c { move \|x\| .. } else { move \|x\| .. }` | `Box<dyn Fn>` / 泛型 |
| E0373 | 返回的闭包借用了局部变量 | 返回 `\|\| { c += 1; c }` | `move \|\| ...` |
| E0015 | const 里调用了非 const fn | `const X: u32 = f();` | 把 `f` 改成 `const fn` |

## 动手实验

1. `cargo run -p lab --bin c20_unsafe_basics`：去掉第一个 `unsafe` 块的 `unsafe` 得 E0133；把 `bump_counter` 里的 `&raw mut COUNTER` 改成 `&mut COUNTER`，看 2024 的 `static_mut_refs`。
2. `cargo run -p lab --bin c20_safe_wrapper`：删掉 `assert!(mid <= len)`，传 `99`，思考为什么"没崩溃"不代表对；有 Miri 的话用它跑。
3. `cargo run -p lab --bin c20_ffi`：把 `pub safe fn abs` 的 `safe` 删掉；把 `#[unsafe(no_mangle)]` 改成旧写法；尝试 `CString::new("a\0b")`。把 `qsort` 的比较函数改成降序。
4. 用上面 20.1 里的 `lib.rs` + `main.c` 在你机器上走一遍静态库链接（`rustc --edition 2024 --crate-type staticlib lib.rs && cc main.c libdemo.a -o demo`）。
5. `cargo run -p lab --bin c20_advanced_traits`：为 `V2` 增加 `Div<f64>`、`SubAssign`、`Not`（对 bool 字段）；删除 `impl Add<Meters> for Millimeters` 看 E0369。
6. `cargo run -p lab --bin c20_advanced_types`：把 `print_it` 的 `?Sized` 去掉。
7. `cargo run -p lab --bin c20_fn_and_closures`：让 `make_op` 返回 `impl Fn` 而分支返回不同捕获闭包，观察 E0308。
8. `cargo run -p lab --bin c20_attributes`、`cargo run -p lab --bin c20_attributes --release`：对比 `debug_assertions`。

## 自测题

<details>
<summary>1. unsafe 的五种超能力是什么？它关闭借用检查器吗？</summary>

解引用裸指针、调用 unsafe 函数/方法、访问或修改可变静态变量、实现 unsafe trait、访问 union 字段。不关闭借用检查器，其它检查照旧。
</details>

<details>
<summary>2. 创建裸指针需要 unsafe 吗？解引用呢？</summary>

创建不需要，解引用需要。
</details>

<details>
<summary>3. 2024 edition 在 unsafe 方面有哪些新规则？</summary>

`unsafe extern` 块（可标 `safe`/`unsafe` 条目）；`#[unsafe(no_mangle)]` 等 unsafe 属性；`unsafe_op_in_unsafe_fn` 默认警告（unsafe fn 体内要再写 unsafe 块）；`static_mut_refs` 默认 deny（不能对 `static mut` 取引用，用 `&raw`）。
</details>

<details>
<summary>4. 什么叫"安全抽象"的 soundness？</summary>

无论调用者怎样使用你的**安全** API，都不会触发 UB。内部 unsafe 的前置条件必须由你的函数自己保证（如 `assert!`）。
</details>

<details>
<summary>5. 关联类型与泛型参数的取舍？</summary>

关联类型：每个实现者只有一种，调用方不需要指定（`Iterator::Item`）。泛型参数：同一类型可以实现多次（`From<A>`、`From<B>`）。
</details>

<details>
<summary>6. 什么是孤儿规则？newtype 为什么能绕过它？</summary>

trait 或类型至少一个是本 crate 的才能写 impl。newtype 是本 crate 的新类型，所以可以为它实现任何 trait。
</details>

<details>
<summary>7. `type` 别名和 newtype 的区别？</summary>

别名只是同义词，没有类型安全，也不能独立 impl；newtype 是全新类型，有类型安全，可 impl，零成本。
</details>

<details>
<summary>8. 为什么 <code>match</code> 的某个分支写 <code>continue</code> 不会引起类型不匹配？</summary>

`continue` 的类型是 `!`（never），可以强转成任何类型。
</details>

<details>
<summary>9. `T: ?Sized` 是什么意思？为什么 `&T` 才能配合它？</summary>

放宽默认的 `T: Sized` 约束，使 `T` 可以是 `str`、`[U]`、`dyn Trait`。这些值没有编译期固定大小，只能经由指针（胖指针）使用。
</details>

<details>
<summary>10. <code>fn</code> 和 <code>Fn</code> 的区别？何时只能用 <code>fn</code>？</summary>

`fn(i32) -> i32` 是函数指针类型；`Fn(i32) -> i32` 是 trait。`fn` 指针实现了 Fn/FnMut/FnOnce。与 C 交互（C 没有闭包）时必须用 `extern "C" fn`。
</details>

<details>
<summary>11. 返回两种不同闭包的函数，返回类型怎么写？</summary>

`Box<dyn Fn(...) -> ...>`。`impl Fn` 只能对应一种具体类型。
</details>

## 关键词索引

- `&raw const` / `&raw mut` → 20.1 裸指针
- `*const T` / `*mut T` → 20.1
- `?Sized`、`Sized`、DST → 20.3
- `Add` / `Sub` / `Mul` / `Neg` / `Index` / `IndexMut` / `AddAssign` / `PartialEq` / `PartialOrd` → 20.2
- `CString` / `CStr` → 20.1 extern
- `const fn` → 20.4
- `Deref` newtype → 20.2
- `extern "C"` / `unsafe extern` / `safe fn` → 20.1
- `Fn` / `FnMut` / `FnOnce`、函数指针 `fn` → 20.4
- `LazyLock` / `OnceLock` → 20.5
- `MaybeUninit` / `UnsafeCell` / `NonNull` / `transmute` / `Pin` → 20.1 其它
- `Miri` → 20.1 其它
- `Never` 类型 `!`、`Infallible` → 20.3
- `repr(C)` → 20.1
- `static mut` / `static_mut_refs` → 20.1
- `supertrait` → 20.2
- `type` 别名 / newtype → 20.3
- `union` → 20.1
- `unsafe fn` / `unsafe impl` / `unsafe trait` / `unsafe_op_in_unsafe_fn` → 20.1
- `#[unsafe(no_mangle)]` → 20.1
- 完全限定语法 `<T as Trait>::f` → 20.2
- 孤儿规则（orphan rule）→ 20.2

## 扩展阅读

- 官方：[ch20-01 Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)、[The Rustonomicon（死灵书）](https://doc.rust-lang.org/nomicon/)、[Unsafe Code Guidelines](https://rust-lang.github.io/unsafe-code-guidelines/)、[Reference: Unsafety](https://doc.rust-lang.org/reference/unsafety.html)、[std::ptr 文档](https://doc.rust-lang.org/std/ptr/index.html)、[Rust 2024 Edition Guide: unsafe 相关章节](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
- 工具：[Miri](https://github.com/rust-lang/miri)、`cargo-geiger`、`bytemuck`、`zerocopy`
- FFI 与绑定：[bindgen](https://github.com/rust-lang/rust-bindgen)、[cbindgen](https://github.com/mozilla/cbindgen)、[cxx](https://cxx.rs/)、[UniFFI](https://mozilla.github.io/uniffi-rs/)、[swift-bridge](https://github.com/chinedufn/swift-bridge)
- 文章：《Learn Rust With Entirely Too Many Linked Lists》（用 `NonNull`/`unsafe` 写链表）；Ralf Jung 的博客（Stacked/Tree Borrows、UB 的含义）
